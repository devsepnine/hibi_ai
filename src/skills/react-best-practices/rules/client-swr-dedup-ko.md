---
title: Use SWR for Automatic Deduplication
impact: MEDIUM-HIGH
impactDescription: automatic deduplication
tags: client, swr, deduplication, data-fetching
---

## Use SWR for Automatic Deduplication

SWR은 컴포넌트 인스턴스 간에 요청 중복 제거, 캐싱, 재검증을 가능하게 한다.

**Incorrect, no deduplication, each instance fetches:**

```tsx
function UserList() {
  const [users, setUsers] = useState([])
  useEffect(() => {
    fetch('/api/users')
      .then(r => r.json())
      .then(setUsers)
  }, [])
}
```

**Correct, multiple instances share one request:**

```tsx
import useSWR from 'swr'

function UserList() {
  const { data: users } = useSWR('/api/users', fetcher)
}
```

**For immutable data:**

```tsx
import useSWRImmutable from 'swr/immutable'

function StaticContent() {
  const { data } = useSWRImmutable('/api/config', fetcher)
}
```

**For mutations:**

```tsx
import useSWRMutation from 'swr/mutation'

function UpdateButton() {
  const { trigger, error, isMutating } = useSWRMutation('/api/user', updateUser)
  return (
    <>
      <button disabled={isMutating} onClick={() => trigger(undefined, { throwOnError: false })}>Update</button>
      {error && <span role="alert">Update failed.</span>}
    </>
  )
}
```

Reference: [https://swr.vercel.app](https://swr.vercel.app)
