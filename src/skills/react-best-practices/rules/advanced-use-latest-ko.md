---
title: Read the Latest Callback from an Effect Event
impact: LOW
impactDescription: prevents effect re-runs
tags: advanced, hooks, useEffectEvent, refs, optimization
---

## Effect Event에서 최신 콜백을 읽는다

콜백을 의존성 배열에 추가하지 않고도 콜백 안에서 최신 값에 접근한다. effect 재실행을 막으면서 stale closure도 피한다.

**Incorrect, effect re-runs on every callback change:**

```tsx
import { useEffect, useState } from 'react'

function SearchInput({ onSearch }: { onSearch: (q: string) => void }) {
  const [query, setQuery] = useState('')

  useEffect(() => {
    const timeout = setTimeout(() => onSearch(query), 300)
    return () => clearTimeout(timeout)
  }, [query, onSearch])

  return <input value={query} onChange={event => setQuery(event.target.value)} />
}
```

**Correct, using React's useEffectEvent:**

```tsx
import { useEffect, useEffectEvent, useState } from 'react'

function SearchInput({ onSearch }: { onSearch: (q: string) => void }) {
  const [query, setQuery] = useState('')
  const onSearchEvent = useEffectEvent(onSearch)

  useEffect(() => {
    const timeout = setTimeout(() => onSearchEvent(query), 300)
    return () => clearTimeout(timeout)
  }, [query])

  return <input value={query} onChange={event => setQuery(event.target.value)} />
}
```
