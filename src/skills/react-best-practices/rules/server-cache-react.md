---
title: Per-Request Deduplication with React.cache()
impact: MEDIUM
impactDescription: deduplicates reads during a Server Component render
tags: server, cache, react-cache, deduplication
---

## Per-Request Deduplication with `React.cache()`

Wrap the lookup with `cache` once at module scope and call that shared function from React Server Components in the same render. Calling it directly outside the React render context executes the lookup again.

**Usage:**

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

Components calling `getCurrentUser()` during the same server render share the authentication and user lookup. A new request starts with a fresh cache.

**Read two fields with the same ID**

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

The two children call the same function with the same ID, so the database is queried once. For an object argument, the object reference also has to match.

**Share an object argument**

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

Passing a separate `params={{ id: 1 }}` to each child creates two distinct references and runs the lookup twice in that render.

**Next.js fetch deduplication**

Eligible GET reads with the same URL and options can be memoized during a server render. Repeated POST calls can each execute. Other reads and computations can use `React.cache()`.

- Database queries, e.g. Prisma, Drizzle, etc.
- Heavy computations
- Authentication checks
- File system operations
- Any non-fetch async work

Use `React.cache()` to deduplicate these operations across your component tree.

Reference: [React.cache documentation](https://react.dev/reference/react/cache)
