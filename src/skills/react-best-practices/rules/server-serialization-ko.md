---
title: Minimize Serialization at RSC Boundaries
impact: HIGH
impactDescription: reduces data transfer size
tags: server, rsc, serialization, props
---

## RSC 경계에서 직렬화를 최소화한다

React는 최초 로드와 이후 탐색에서 Client Component에 전달한 props를 RSC 응답에 포함한다. 이렇게 직렬화된 데이터는 페이지 무게와 로드 시간에 직접 영향을 미치므로 **크기가 매우 중요하다**. 클라이언트가 실제로 사용하는 필드만 전달한다.

**잘못된 예, 50개 필드 모두 직렬화:**

```tsx
import { Profile } from './Profile'

export default async function Page() {
  const user = await fetchUser()  // 50 fields
  return <Profile user={user} />
}
```

```tsx
'use client'

export function Profile({ user }: { user: User }) {
  return <div>{user.name}</div>  // uses 1 field
}
```

**올바른 예, 1개 필드만 직렬화:**

```tsx
import { Profile } from './Profile'

export default async function Page() {
  const user = await fetchUser()
  return <Profile name={user.name} />
}
```

```tsx
'use client'

export function Profile({ name }: { name: string }) {
  return <div>{name}</div>
}
```
