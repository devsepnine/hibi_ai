---
title: Hoist RegExp Creation
impact: LOW-MEDIUM
impactDescription: avoids recreation
tags: javascript, regexp, optimization, memoization
---

## Hoist RegExp Creation

Don't create RegExp inside render. Hoist to module scope or memoize with `useMemo()`.

**Incorrect, new RegExp every render:**

```tsx
function Highlighter({ text, query }: Props) {
  const regex = query ? new RegExp(`(${query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'gi') : null
  const parts = regex ? text.split(regex) : [text]
  return <>{parts.map((part, i) => i % 2 ? <mark key={i}>{part}</mark> : part)}</>
}
```

**Correct, memoize or hoist:**

```tsx
import { useMemo } from 'react'

function Highlighter({ text, query }: Props) {
  const regex = useMemo(
    () => query ? new RegExp(`(${query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'gi') : null,
    [query]
  )
  const parts = regex ? text.split(regex) : [text]
  return <>{parts.map((part, i) => i % 2 ? <mark key={i}>{part}</mark> : part)}</>
}
```

**Warning, global regex has mutable state:**

Global regex `/g` has mutable `lastIndex` state:

```typescript
const regex = /foo/g
regex.test('foo')  // true, lastIndex = 3
regex.test('foo')  // false, lastIndex = 0
```
