---
title: Read the Latest Callback from an Effect Event
impact: LOW
impactDescription: prevents effect re-runs
tags: advanced, hooks, useEffectEvent, refs, optimization
---

## Read the Latest Callback from an Effect Event

Access latest values in callbacks without adding them to dependency arrays. Prevents effect re-runs while avoiding stale closures.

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
