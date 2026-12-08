---
title: Hoist RegExp Creation
impact: LOW-MEDIUM
impactDescription: avoids recreation
tags: javascript, regexp, optimization, memoization
---

## Hoist RegExp Creation

render 안에서 RegExp를 생성하지 않는다. 모듈 스코프로 끌어올리거나 `useMemo()`로 메모이제이션한다.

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

global regex `/g`는 변경 가능한 `lastIndex` 상태를 가진다.

```typescript
const regex = /foo/g
regex.test('foo')  // true, lastIndex = 3
regex.test('foo')  // false, lastIndex = 0
```
