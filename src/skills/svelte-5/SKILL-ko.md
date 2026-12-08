---
name: svelte-5
description: Svelte 5 + SvelteKit 2 with runes `$state`/`$derived`/`$effect`, snippets over slots, callback events, load functions, form actions. Use when writing Svelte components. 스벨트 5, SvelteKit 라우팅, 컴포넌트, runes 마이그레이션.
---

# Svelte 5

설치된 Svelte 버전, 컴파일러 옵션, 대상 컴포넌트 문법을 확인한다. Svelte 5에서는 한 프로젝트에 legacy 컴포넌트와 runes 컴포넌트를 함께 둘 수 있다. 작은 수정은 해당 파일의 모드와 외부에 제공하는 prop, slot, 이벤트를 유지한다. 요청이나 프로젝트 지침에 따라 모드를 전환한다. 새 컴포넌트에서 모드 선택이 열려 있으면 runes를 사용한다.

작업 시 해당하는 reference 파일을 읽는다:

- [references/runes.md](references/runes.md): `$state`, `$derived`,
  `$effect`, `$props`, `$bindable`, `$inspect`의 동작 예제와 각 rune이 부적절한 경우
- [references/sveltekit.md](references/sveltekit.md): routing, `load`
  function의 universal/server 구분, form action + `use:enhance`,
  hooks, `$env`, `$app/state`
- [references/migrating-from-svelte-4.md](references/migrating-from-svelte-4.md):
  `export let`, `$:`, slot, `createEventDispatcher`, `on:event`,
  `<svelte:component>`을 v5로 기계적으로 옮기는 방법

## 새 컴포넌트의 기본값

다음 예시는 Svelte 5 runes, TypeScript, snippet, callback prop을 사용한다. 대상 프로젝트의 언어와 관례를 우선한다. SvelteKit 예시는 버전 2의 라우팅과 폼 액션을 사용한다. `$app/state`의 변경을 추적하려면 runes와 SvelteKit 2.12 이상이 필요하다.

## Runes 한눈에 보기

| Rune | Role | When to use |
|------|------|-------------|
| `$state(x)` | 반응형 값. 배열과 일반 객체는 재귀적으로 프록시 처리 | 시간에 따라 변하면서 UI를 구동하는 모든 값 |
| `$state.raw(x)` | 얕음, proxy 미적용 | 깊은 proxy가 낭비인 큰 immutable 구조 |
| `$derived(expr)` | 의존성 변화 시 재실행되는 순수 computed 값 | 다른 reactive state로부터의 expression |
| `$derived.by(() => ...)` | 함수를 받는 `$derived` | 다중 statement body가 필요한 derived 값 |
| `$effect(() => ...)` | 의존성 변화 시 재실행되는 side effect | DOM, subscription, analytics, canvas, **state 업데이트 아님** |
| `$effect.pre(() => ...)` | DOM commit 이전 effect | paint 전 측정/layout read |
| `$props()` | 컴포넌트 props | 입력을 받는 모든 컴포넌트 |
| `$bindable(default?)` | 양방향 바인딩 opt-in 슬롯 | 부모가 `bind:value`를 쓰고 싶은 form 래퍼 |
| `$inspect(...)` | 변경 시 dev 전용 log | 반응성 디버깅 |

자세한 내용, 함정, 예제: [runes.md](references/runes.md).

## 컴포넌트 형태

다음 runes 컴포넌트는 스크립트, 마크업, scoped 스타일로 구성된다.

```svelte
<script lang="ts">
  // 1. Imports
  import type { Snippet } from 'svelte'
  import { slide } from 'svelte/transition'

  // 2. Props (always $props, destructured, typed)
  type Props = {
    title: string
    open?: boolean
    children?: Snippet        // use Snippet from 'svelte', not a function type
  }
  let { title, open = false, children }: Props = $props()

  // 3. Local reactive state + derived + effects
  let expanded = $state(open)
  const caret = $derived(expanded ? '▾' : '▸')

  $effect(() => {
    // DOM / subscription / log side effects only; never assign reactive state here
    console.log('expanded:', expanded)
  })

  function toggle() { expanded = !expanded }
</script>

<button type="button" onclick={toggle} aria-expanded={expanded}>
  {caret} {title}
</button>

{#if expanded}
  <div transition:slide>
    {@render children?.()}
  </div>
{/if}

<style>
  button { font-weight: 600; }
</style>
```

핵심 결정사항:

- **Props는 `$props()`**, `export let` 아님. Destructure하고 typing.
- **자식은 `Snippet`**이며 `{@render children?.()}`로 렌더한다. `<slot>` 아님.
- **이벤트는 attribute**이며 `onclick`, `oninput` 등을 쓴다. `on:click` 아님. `createEventDispatcher` 없음; callback prop으로 발신하며 `onclose`, `onsubmit` 등이 그 예다.
- **Transition은 그대로**. `svelte/transition`과 `svelte/motion`이 여전히 올바른 import.

복사해서 쓸 수 있는 전체 템플릿: [assets/component.svelte](assets/component.svelte).

## `.svelte.ts`로 반응형 state 공유

새 공유 상태는 `.svelte.ts` 또는 `.svelte.js` 모듈에 runes로 작성할 수 있다. 호출자가 store의 구독 계약에 의존하면 이를 유지한다.

[장바구니 팩터리](assets/store.svelte.ts)를 예제 컴포넌트와 같은 디렉터리에 `cart.svelte.ts`로 복사한다. 합계는 수량에 단가를 곱한 금액의 합이다. 같은 ID를 추가하면 기존 행의 수량이 늘어난다.

SvelteKit에서는 레이아웃 인스턴스마다 장바구니를 만들어 context로 전달한다. 각 SSR 요청은 독립된 장바구니로 시작한다.

```svelte
<!-- +layout.svelte -->
<script>
  import { setContext } from 'svelte'
  import { cartKey, createCart } from './cart.svelte'
  let { children } = $props()
  setContext(cartKey, createCart())
</script>
{@render children()}
```

```svelte
<!-- CartSummary.svelte -->
<script lang="ts">
  import { getContext } from 'svelte'
  import { cartKey, type createCart } from './cart.svelte'
  const cart = getContext<ReturnType<typeof createCart>>(cartKey)
  const total = $derived(cart.total)
</script>
<p>{total}</p>
```


## SvelteKit 2: 파일 역할

| File | Runs on | Purpose |
|------|---------|---------|
| `+page.svelte` | SSR 시 서버, 수화 후 브라우저 | 페이지 UI |
| `+page.ts` | Universal, server와 client 모두 | `load`; 어느 환경에서든 안전 |
| `+page.server.ts` | **Server only** | `load`, `actions`, secret/DB 접근 |
| `+layout.svelte` | SSR 시 서버, 수화 후 브라우저 | 공유 wrapping UI, nav와 sidebar 등 |
| `+layout.ts` | 서버와 브라우저 | 공통 레이아웃 load |
| `+layout.server.ts` | 서버 전용 | 서버 레이아웃 load |
| `+error.svelte` | SSR 시 서버, 수화 후 브라우저 | `load`가 throw 했을 때 fallback UI |
| `+server.ts` | Server | REST 스타일 API 엔드포인트. `GET`, `POST`, ... |
| `hooks.server.ts` | Server | `handle`, `handleFetch`, `handleError` |
| `hooks.client.ts` | Client | `handleError`의 클라이언트 측 |

전체 routing + load + action 흐름: [sveltekit.md](references/sveltekit.md).

## Load 함수: universal vs server

```ts
// +page.ts  (universal — runs on server first, then client on nav)
import { error } from '@sveltejs/kit'
import type { PageLoad } from './$types'
export const load: PageLoad = async ({ fetch, params }) => {
  const res = await fetch(`/api/posts/${params.slug}`)   // use the scoped fetch
  if (res.status === 404) error(404, 'Post not found')
  if (!res.ok) error(502, 'Unable to load post')
  return { post: await res.json() }
}
```

```ts
// +page.server.ts  (server-only — access secrets, DB)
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

가이드라인:

- 서버 load의 반환값은 브라우저로 전달된다. 사용자가 읽을 수 있는 필드만 반환한다.
- 엔드포인트가 public이고 클라이언트 측 nav가 server round-trip을 건너뛰길 원하면 `+page.ts`를 쓴다.
- 데이터 소스가 server-only, 예를 들어 DB, secret, filesystem이면 `+page.server.ts`를 쓴다.
- universal 파일에서 `$env/static/private` 또는 `$env/dynamic/private`을 import 하지 않는다. 컴파일러가 정당한 이유로 막는다.

## Form 액션: mutation의 첫 번째 도구

```ts
// +page.server.ts
import type { Actions, PageServerLoad } from './$types'
import { fail, redirect } from '@sveltejs/kit'

export const actions: Actions = {
  default: async ({ request, locals }) => {
    const data = await request.formData()
    const title = String(data.get('title') ?? '').trim()
    if (!title) return fail(400, { title, error: 'Title is required' })
    const post = await locals.db.posts.create({ data: { title } })
    redirect(303, `/posts/${post.slug}`)
  },
}
```

```svelte
<!-- +page.svelte -->
<script lang="ts">
  import { enhance } from '$app/forms'
  import type { ActionData } from './$types'
  let { form }: { form: ActionData } = $props()
</script>

<form method="POST" use:enhance>
  <input name="title" value={form?.title ?? ''} />
  {#if form?.error}<p class="err">{form.error}</p>{/if}
  <button>Create</button>
</form>
```

`use:enhance`는 progressive enhancement, 즉 JS가 비활성화돼도 동작하는 form과 응답에 대한 fine-grained control을 제공한다. 페이지에 속하는 mutation에는 `fetch('/api/...', { method: 'POST' })`보다 form action을 선호한다.

## runes 컴포넌트의 callback prop

```svelte
<!-- Modal.svelte -->
<script lang="ts">
  let { onclose }: { onclose: () => void } = $props()
</script>

<button type="button" onclick={onclose}>Close</button>
```

```svelte
<script>
  import Modal from './Modal.svelte'
  let modalOpen = $state(true)
</script>
{#if modalOpen}<Modal onclose={() => (modalOpen = false)} />{/if}
```

`createEventDispatcher` 없음. 부모가 함수를 넘기고 자식이 호출한다. 런타임에서 더 저렴하고, 완전 typed이며, 단일 인자, 다중 인자, promise 반환 등 어떤 callback shape에도 동작한다.

## Snippets: slot의 대체

```svelte
<!-- List.svelte -->
<script lang="ts">
  import type { Snippet } from 'svelte'
  type Props = {
    items: string[]
    row: Snippet<[item: string, index: number]>
  }
  let { items, row }: Props = $props()
</script>

<ul>
  {#each items as item, i}
    <li>{@render row(item, i)}</li>
  {/each}
</ul>
```

```svelte
<script>
  import List from './List.svelte'
</script>
<List items={['a', 'b']}>
  {#snippet row(item, i)}
    <span>{i}: {item}</span>
  {/snippet}
</List>
```

Snippet은 slot과 달리 위치 인자를 받고, `Snippet<[Args]>`로 typing되며, 어디든 prop으로 전달 가능하다. props를 받는 slot이었던 모든 것에 사용한다.

## Svelte 4에서의 마이그레이션

컴포넌트의 runes 전환이 작업 범위에 포함될 때 적용한다.

export한 prop마다 호출자가 `bind:`를 쓰는지 확인한다. 단방향 입력은 일반 prop으로 받는다. 기존 `bind:count`를 유지하려면 props 구조 분해 시 `count = $bindable(0)`으로 선언한다. 이 기본값을 유지할 때는 부모의 바인딩 값도 초기화한다.

| v4 | v5 |
|----|----|
| `export let name`, 단방향 | `let { name } = $props()` |
| `export let count = 0`, `bind:count` | `let { count = $bindable(0) } = $props()` |
| `let count = 0`<br>`$: doubled = count * 2` | `let count = $state(0)`<br>`const doubled = $derived(count * 2)` |
| `$: if (x > 10) warn()` | 브라우저 전용 경고에는 `$effect`를 사용한다. SSR에서도 필요한 경고는 서버 실행 경로에 유지한다. |
| `on:click={handler}` | `onclick={handler}` |
| `<slot />` | `{@render children?.()}` + props에 `children?: Snippet` |
| `<slot name="foo" />` | named-prop snippet: `foo?: Snippet` + `{@render foo?.()}` |
| `createEventDispatcher()` + `dispatch('save')` | `onsave` callback prop |
| `<svelte:component this={Comp} />` | `<Comp />`, v5에서 컴포넌트는 값이기 때문 |
| `.ts`의 `writable(x)` | `.svelte.ts`의 `let v = $state(x)` |

자세한 전환 함정으로 reactive loop, effect timing, legacy mode가 있다: [migrating-from-svelte-4.md](references/migrating-from-svelte-4.md).

## 안티패턴

- **효과의 의존성.** 실행할 때마다 추적하는 값을 다시 바꾸면 효과가 반복된다. 조건이 거짓이 되면 반복은 멈춘다. 사용자 입력으로 바뀌는 상태는 이벤트 핸들러에서 갱신한다.
- legacy 컴포넌트는 기존 `$app/stores` 구독을 유지한다. 마이그레이션할 때는 경로 정보 읽기를 `$app/state`로 바꾸고 변경을 추적하는 runes도 함께 적용한다.
- `$props()`를 사용하는 컴포넌트에 `export let`으로 prop을 선언하면 컴파일 오류가 발생한다.
- **조건부 클래스.** Svelte 5.16 이상은 `class={{ active }}`로 상태에 따라 클래스를 갱신한다. 이전 Svelte 5 버전은 `class:active={active}`를 쓴다.

## 통합 노트

- 테스트: snippet을 지원하는 `vitest` + `@testing-library/svelte` v5+ 사용. SvelteKit은 `playwright`로 e2e 커버.
- 스타일링: 기본은 scoped `<style>`; escape는 `:global(...)`. Tailwind CSS는 `sv add tailwindcss`로 추가한다.
- 타입 생성: SvelteKit은 라우트별로 `./$types`를 자동 생성하며 `PageLoad`, `PageServerLoad`, `Actions`, `PageData`가 그 예다.
