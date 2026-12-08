# SvelteKit 2

SvelteKit은 Svelte의 공식 풀스택 프레임워크이다. 이 레퍼런스는 실제 앱에 필요한 것을 다룬다: 라우팅, load 함수, form action, hook, 환경 변수, v2에서 store를 대체한 `$app/state` API.

## File-system routing

라우트는 `src/routes/` 아래에 산다. 각 폴더는 URL 세그먼트이다. 특수 파일명이 동작을 제어한다:

```
src/routes/
├── +page.svelte                       # GET / (renders page UI)
├── +page.ts                           # universal load for /
├── +layout.svelte                     # shared UI around children
├── +layout.ts                         # shared universal load
├── +error.svelte                      # shown when a load throws
├── blog/
│   ├── +page.svelte                   # GET /blog
│   ├── +page.server.ts                # server-only load / actions
│   └── [slug]/
│       └── +page.svelte               # GET /blog/:slug
├── api/
│   └── posts/
│       └── +server.ts                 # GET/POST /api/posts (JSON)
└── (marketing)/                       # route group — no URL segment
    ├── +layout.svelte
    └── about/+page.svelte             # GET /about (inherits marketing layout)
```

### Dynamic and optional segments

- `[slug]`: required, `/blog/hello`
- `[[optional]]`: optional, `/blog` 또는 `/blog/hello`
- `[...rest]`: catch-all, `/docs/a/b/c`
- `[id=integer]` 라우트는 `src/params/integer.ts`의 matcher를 사용한다.

```ts
// src/params/integer.ts
export const match = (value: string) => /^\d+$/.test(value)
```

### Route groups `(name)`

괄호로 감싼 폴더는 URL 세그먼트가 되지 않는다. URL을 변경하지 않고 라우트의 부분집합에 자체 layout을 주기 위해 사용한다.

## Load functions: universal vs server

### Universal: `+page.ts`, `+layout.ts`

초기 렌더링에서는 서버에서 실행되고, 클라이언트 사이드 nav에서는 브라우저에서 실행된다. 데이터 소스가 공개 endpoint일 때 사용한다.

```ts
// src/routes/blog/[slug]/+page.ts
import { error } from '@sveltejs/kit'
import type { PageLoad } from './$types'

export const load: PageLoad = async ({ fetch, params }) => {
  const res = await fetch(`/api/posts/${params.slug}`)   // scoped fetch
  if (res.status === 404) error(404, 'Post not found')
  if (!res.ok) error(502, 'Unable to load post')
  return { post: await res.json() }
}
```

핵심 포인트:

- 글로벌이 **아닌** `fetch` 인자를 사용한다. 쿠키를 보존하고, 상대 URL을 해석하며, 서버에서 내부 라우트의 네트워크 hop을 피한다.
- `error(...)`를 throw하면 가장 가까운 `+error.svelte`를 트리거한다.

### Server: `+page.server.ts`, `+layout.server.ts`

서버에서만 실행된다. DB 액세스, private env var, 파일시스템 read, auth 체크에 필요하다.

```ts
// +page.server.ts
import { error } from '@sveltejs/kit'
import type { PageServerLoad } from './$types'

export const load: PageServerLoad = async ({ locals, params }) => {
  const post = await locals.db.posts.findUnique({
    where: { slug: params.slug },
    select: { slug: true, title: true }
  })
  if (!post) error(404, 'Post not found')
  return { post: { slug: post.slug, title: post.title } }
}
```

규칙:

- universal 파일, 즉 `.ts`이고 `.server.ts`가 아닌 파일에서 `$env/static/private` 또는 `$env/dynamic/private`을 절대 import하지 마라. 컴파일러가 막는다.
- 서버 `load`에서는 일반 객체, Date, Map처럼 devalue로 직렬화할 수 있는 값을 반환한다. 사용자 정의 클래스는 데이터를 일반 객체로 바꿔 반환한다. SvelteKit 2.11 이상에서는 해당 타입을 인코딩하고 디코딩하는 transport hook을 정의할 수 있다.
- DB connection 같은 request-scoped 서비스는 `locals`를 사용하며, handle hook에서 채운다.

### Consuming load data

모든 `+page.svelte` / `+layout.svelte`는 병합된 load 출력을 `data`로 받는다:

```svelte
<script lang="ts">
  import type { PageData } from './$types'
  let { data }: { data: PageData } = $props()
</script>

<h1>{data.post.title}</h1>
```

`PageData`는 `load` 반환 타입에서 생성되므로 수동 타이핑이 필요 없다.

### Invalidation

내비게이션 없이 데이터를 새로고침해야 할 때:

```ts
import { invalidate, invalidateAll } from '$app/navigation'
await invalidate('app:posts')        // rerun loads that opted in via `depends('app:posts')`
await invalidateAll()                 // rerun every load on the current route
```

load 내부에서:

```ts
export const load: PageLoad = async ({ depends, fetch }) => {
  depends('app:posts')
  return { posts: await (await fetch('/api/posts')).json() }
}
```

## Form actions: the default mutation path

사용자 주도 변경, 즉 create, update, delete는 form action으로 시작한다. JS 없이 작동하고, progressive enhancement를 위해 `use:enhance`와 통합되며, 타이핑을 빈틈없이 유지한다.

```ts
// +page.server.ts
import type { Actions, PageServerLoad } from './$types'
import { fail, redirect } from '@sveltejs/kit'

export const load: PageServerLoad = async ({ locals }) => ({
  posts: await locals.db.posts.findMany(),
})

export const actions: Actions = {
  // <form method="POST" action="?/create">
  create: async ({ request, locals }) => {
    const data = await request.formData()
    const title = String(data.get('title') ?? '').trim()
    if (!title) return fail(400, { title, error: 'Title is required' })

    const post = await locals.db.posts.create({ data: { title } })
    redirect(303, `/posts/${post.slug}`)
  },

  // named action: <form method="POST" action="?/delete">
  delete: async ({ request, locals }) => {
    const data = await request.formData()
    await locals.db.posts.delete({ where: { id: String(data.get('id')) } })
    return { deleted: true }
  },
}
```

```svelte
<!-- +page.svelte -->
<script lang="ts">
  import { enhance } from '$app/forms'
  import type { ActionData, PageData } from './$types'
  let { data, form }: { data: PageData; form: ActionData } = $props()
</script>

<form method="POST" action="?/create" use:enhance>
  <input name="title" value={form?.title ?? ''} />
  {#if form?.error}<p class="err">{form.error}</p>{/if}
  <button>Create</button>
</form>

<ul>
  {#each data.posts as p (p.id)}
    <li>
      {p.title}
      <form method="POST" action="?/delete" use:enhance>
        <input type="hidden" name="id" value={p.id} />
        <button>Delete</button>
      </form>
    </li>
  {/each}
</ul>
```

### `fail` vs `error` vs `redirect`

- `fail(status, data)`: validation 실패; 데이터를 form으로 다시 반환하여 UI가 에러와 함께 다시 렌더링한다. 같은 페이지에 머무른다.
- `error(status, message)`: 복구 불가능; `+error.svelte`를 렌더링한다.
- `redirect(303, path)`: 성공한 mutation; 새 URL로 보낸다. 종종 생성/업데이트된 리소스로 보낸다.

### Custom enhance behavior

위의 게시글 목록에서 삭제 폼을 다음처럼 바꾸면 성공한 삭제에만 효과를 추가할 수 있다.

```svelte
<form method="POST" action="?/delete" use:enhance={() => async ({ update, result }) => {
  // Run before SvelteKit applies the result
  if (result.type === 'success') confetti()
  await update()          // apply the result (this is what default enhance does)
}}>
  <input type="hidden" name="id" value={p.id} />
  <button>Delete</button>
</form>
```

성공/실패에 사이드 이펙트가 필요할 때, 예를 들어 toast, confetti, optimistic UI에는 커스텀 enhance를 사용한다. 대부분의 폼에는 default enhance가 괜찮다.

## Hooks: request middleware

### `hooks.server.ts`

```ts
import type { Handle, HandleServerError } from '@sveltejs/kit'
import { sequence } from '@sveltejs/kit/hooks'
import { db } from '$lib/server/db'

const authHandle: Handle = async ({ event, resolve }) => {
  const token = event.cookies.get('session')
  event.locals.user = token ? await db.session.getUser(token) : null
  return resolve(event)
}

const injectDb: Handle = async ({ event, resolve }) => {
  event.locals.db = db
  return resolve(event)
}

export const handle: Handle = sequence(injectDb, authHandle)

export const handleError: HandleServerError = ({ error, event }) => {
  // log, report to Sentry, etc. Return a shape the client can read.
  return { message: 'Internal error', code: 'INTERNAL' }
}
```

- `event.locals`는 request-scoped 데이터를 attach하는 단일 장소이다. `load`와 `+server.ts` 모두가 read할 수 있도록 `handle`에서 채운다.
- `sequence(...)`는 여러 핸들러를 조합한다.
- `handleError`는 서버 사이드 에러 트랩이다. 객체를 반환한다; 그것이 `$app/state`의 `page.error`가 된다.

### `hooks.client.ts`

표면이 작으며 대부분 클라이언트 사이드 에러를 위한 `handleError`.

```ts
import type { HandleClientError } from '@sveltejs/kit'

export const handleError: HandleClientError = ({ error }) => {
  console.error(error)
  return { message: 'Something went wrong' }
}
```

## Environment variables

static/dynamic × public/private에 따라 선택되는 네 가지:

| Module | Safe in client? | Reads change at runtime? |
|--------|:---:|:---:|
| `$env/static/public`  | ✅ | ❌, build time에 baked |
| `$env/static/private` | ❌ | ❌ |
| `$env/dynamic/public`  | ✅ | ✅ |
| `$env/dynamic/private` | ❌ | ✅ |

```ts
import { PUBLIC_API_URL }    from '$env/static/public'   // e.g. PUBLIC_API_URL in .env
import { env as priv }       from '$env/dynamic/private' // process.env at runtime
```

규칙:

- `*/public`의 모든 것에 `PUBLIC_*` prefix가 필요하다.
- 브라우저로 ship되는 파일에서 `*/private`을 import하면 컴파일 에러이다.
- `static/*`을 선호한다. 더 나은 tree-shaking과 런타임 lookup 비용 없음. 값이 실제로 deploy/요청별로 변경될 때만 `dynamic/*`을 사용한다.

## `$app/state` in SvelteKit 2.12+

```svelte
<script>
  import { page, navigating } from '$app/state'
  const destination = $derived(navigating.to)
</script>

<p>{page.url.pathname}</p>
{#if destination}
  <p>Going to {destination.url.pathname}</p>
{/if}
```

legacy 컴포넌트에서 라우트 변경을 추적할 때는 기존 `$app/stores` 구독을 유지한다. SvelteKit 2.12 이상에서 runes로 전환할 때는 마크업이나 파생 식에서 `$app/state`를 읽는다.

## API endpoints: `+server.ts`

JSON-ish REST endpoint, 즉 모바일 클라이언트, webhook, 페이지를 렌더링하지 않는 것:

```ts
// src/routes/api/posts/+server.ts
import { json } from '@sveltejs/kit'
import type { RequestHandler } from './$types'

export const GET: RequestHandler = async ({ locals }) => {
  const posts = await locals.db.posts.findMany()
  return json(posts)
}

export const POST: RequestHandler = async ({ request, locals }) => {
  const { title } = await request.json()
  const post = await locals.db.posts.create({ data: { title } })
  return json(post, { status: 201 })
}
```

페이지 소유 mutation에는 form action을 선호한다; cross-client API에는 `+server.ts`를 사용한다.

## Page options

정적 문서는 서버 렌더링을 켜 둔 채 해당 경로의 `+page.ts`에 다음 옵션을 선언한다. 빌드 결과 HTML에 본문이 포함된다.

```ts
export const prerender = true
```

브라우저에서만 렌더링할 경로는 해당 `+page.ts`에 다음 옵션을 선언한다. 브라우저가 JavaScript를 실행할 때 본문을 그린다.

```ts
export const ssr = false
```

`trailingSlash`는 호스트의 URL 정책에 맞춰 별도로 설정한다.

## Adapters: quick map

`svelte.config.js`로 target별 설정:

- `@sveltejs/adapter-auto`: deploy 중 Vercel/Netlify/etc 자동 선택
- `@sveltejs/adapter-node`: Node 서버; reverse proxy / Docker
- `@sveltejs/adapter-static`: 순수 정적 사이트, SSG
- `@sveltejs/adapter-vercel`: Vercel 특화 기능, 예를 들어 ISR, edge
- `@sveltejs/adapter-cloudflare`: Cloudflare Pages / Workers
- `@sveltejs/adapter-netlify`: Netlify Functions / Edge

대부분의 앱은 `auto`로 시작한다. target의 기능, 예를 들어 edge runtime, ISR, image opt가 중요할 때만 명시적 adapter로 전환한다.

## Common mistakes

- **load에서 `fetch` destructure 없이 fetch**: 글로벌 `fetch`가 쿠키를 운반하지 않고 상대 URL을 해석할 수 없으므로 SSR이 깨진다.
- **load 데이터 재사용.** 자식 경로 사이를 이동해도 공통 레이아웃은 이전 데이터를 재사용할 수 있다. 추적하는 입력이 바뀌거나 해당 의존성을 무효화하면 load가 다시 실행된다. 외부 데이터 변경 후 갱신하려면 `depends`와 `invalidate`를 사용한다.
- **`load` 내부에서 `locals` mutate**: `locals`는 `handle`에서 요청당 한 번 설정된다; `load`/`action`에서는 read-only로 취급한다.
- SvelteKit 2.12 이상의 새 runes 컴포넌트에서 반응형 라우트 값을 읽을 때는 `$app/state`를 사용한다.
- **form 제출에 `+server.ts` 사용**: progressive enhancement를 잃는다. form action을 사용한다.
- **서버 `load`에서 직렬화 불가능한 데이터 반환**: 직렬화 가능한 데이터를 반환한다. 경계를 넘겨야 하는 사용자 정의 타입은 SvelteKit 2.11 이상에서 transport hook을 사용할 수 있다. 이전 버전은 일반 데이터로 변환해 반환한다.
