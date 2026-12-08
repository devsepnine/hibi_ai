---
title: Avoid Duplicate Serialization in RSC Props
impact: LOW
impactDescription: reduces network payload by avoiding duplicate serialization
tags: server, rsc, serialization, props, client-components
---

## Avoid Duplicate Serialization in RSC Props

**Impact: LOW, reduces network payload by avoiding duplicate serialization**

RSC→client serialization deduplicates by object reference, not value. Same reference = serialized once; new reference = serialized again. Do transformations such as `.toSorted()`, `.filter()`, and `.map()` in client, not server.

**Incorrect, duplicates array:**

```tsx
// RSC: sends 6 strings (2 arrays × 3 items)
<ClientList usernames={usernames} usernamesOrdered={usernames.toSorted()} />
```

**Correct, sends 3 strings:**

```tsx
<ClientList usernames={usernames} />
```

```tsx
'use client'

import { useMemo } from 'react'

export function ClientList({ usernames }: { usernames: string[] }) {
  const sorted = useMemo(() => usernames.toSorted(), [usernames])
  return <ul>{sorted.map((name, i) => <li key={i}>{name}</li>)}</ul>
}
```

**Nested deduplication behavior:**

Deduplication works recursively. Impact varies by data type:

- `string[]`, `number[]`, `boolean[]`: **HIGH impact**: array + all primitives fully duplicated
- `object[]`: **LOW impact**: array duplicated, but nested objects deduplicated by reference

```tsx
const usernames = ['a', 'b']
const users = [{ id: 1 }, { id: 2 }]
const namesExample = <Names original={usernames} sorted={usernames.toSorted()} />
const objectsExample = <Users original={users} sorted={users.toSorted((a, b) => a.id - b.id)} />
```

**Operations that create new references and break deduplication:**

- Arrays: `.toSorted()`, `.filter()`, `.map()`, `.slice()`, `[...arr]`
- Objects: `{...obj}`, `Object.assign()`, `structuredClone()`, `JSON.parse(JSON.stringify())`

**More examples:**

```tsx
// ❌ Bad
const withDerived = <C users={users} active={users.filter(u => u.active)} />
const withName = <C product={product} productName={product.name} />

// ✅ Good
const fromUsers = <C users={users} />
const fromProduct = <C product={product} />
// Do filtering/destructuring in client
```

**Exception:** Pass derived data when transformation is expensive or client doesn't need original.
