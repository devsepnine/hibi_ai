---
title: Per-Request Deduplication with React.cache()
impact: MEDIUM
impactDescription: deduplicates reads during a Server Component render
tags: server, cache, react-cache, deduplication
---

## `React.cache()`로 요청 단위 중복 제거

모듈 범위에서 `cache`로 조회 함수를 한 번 감싸고, 같은 React Server Component 렌더에 참여하는 컴포넌트에서 그 함수를 호출한다. React 렌더 밖에서 직접 호출하면 같은 인수도 다시 조회한다.

**사용 예:**

```typescript
import { cache } from 'react'
import { db } from './db'
import { auth } from './auth'

export const getCurrentUser = cache(async () => {
  const session = await auth()
  if (!session?.user?.id) return null
  return await db.user.findUnique({
    where: { id: session.user.id }
  })
})
```

같은 서버 렌더에서 여러 컴포넌트가 `getCurrentUser()`를 호출하면 인증 조회와 사용자 조회 결과를 공유한다. 다음 요청은 새로운 캐시로 시작한다.

**같은 ID를 사용하는 읽기**

```tsx
import { cache } from 'react'
import { db } from './db'

const getUser = cache((id: number) => db.user.findUnique({ where: { id } }))

async function UserField({ id, field }: { id: number; field: 'name' | 'bio' }) {
  const user = await getUser(id)
  return <span>{user?.[field]}</span>
}

export function Profile() {
  return <><UserField id={1} field="name" /><UserField id={1} field="bio" /></>
}
```

두 자식은 같은 함수를 같은 ID로 호출하므로 DB를 한 번 조회한다. 객체 인수를 받는 함수는 객체 참조도 같아야 한다.

**객체 인수를 공유하는 경우**

```tsx
import { cache } from 'react'
import { db } from './db'

type Params = { id: number }
const getUser = cache((params: Params) => db.user.findUnique({ where: { id: params.id } }))

async function UserField({ params, field }: { params: Params; field: 'name' | 'bio' }) {
  const user = await getUser(params)
  return <span>{user?.[field]}</span>
}

export function Profile() {
  const params = { id: 1 }
  return <><UserField params={params} field="name" /><UserField params={params} field="bio" /></>
}
```

각 자식에 별도의 `params={{ id: 1 }}`을 전달하면 객체 참조가 달라져 같은 렌더에서도 조회가 두 번 실행된다.

**Next.js의 fetch 중복 제거**

같은 서버 렌더에서 URL과 옵션이 일치하는 GET 읽기는 요청 메모이제이션 대상이 될 수 있다. POST는 호출할 때마다 실행될 수 있다. 다음과 같은 읽기나 계산에는 `React.cache()`를 적용할 수 있다.

- 데이터베이스 쿼리, 예: Prisma, Drizzle 등
- 무거운 계산
- 인증 체크
- 파일 시스템 연산
- 그 밖의 fetch가 아닌 비동기 작업

이런 연산들을 컴포넌트 트리 전체에서 중복 제거하려면 `React.cache()`를 사용한다.

참고: [React.cache documentation](https://react.dev/reference/react/cache)
