---
title: Cross-Request LRU Caching
impact: HIGH
impactDescription: caches across requests
tags: server, cache, lru, cross-request
---

## Cross-Request LRU Caching

`React.cache()` shares results within one React Server Component render. For data shared across sequential requests, such as a user clicking button A then button B, use an LRU cache.

**Implementation:**

```typescript
import { LRUCache } from 'lru-cache'
import { db, type User } from './db'

const cache = new LRUCache<string, { user: User | null }>({
  max: 1000,
  ttl: 5 * 60 * 1000  // 5 minutes
})

export async function getUser(id: string) {
  const cached = cache.get(id)
  if (cached !== undefined) return cached.user

  const user = await db.user.findUnique({ where: { id } })
  cache.set(id, { user })
  return user
}

// Request 1: DB query, result cached
// Request 2: cache hit, no DB query
```

A missing user is cached for the same TTL. If the user is created during that interval, invalidate the key to make the new record visible immediately.

Use when sequential user actions hit multiple endpoints needing the same data within seconds.

**With Vercel's [Fluid Compute](https://vercel.com/docs/fluid-compute):** LRU caching is especially effective because multiple concurrent requests can share the same function instance and cache. This means the cache persists across requests without needing external storage like Redis.

**Serverless instance reuse.** A warm execution environment can reuse the module-level cache on later invocations. A cold start or a different instance has a separate cache. Use an external cache when instances must share entries.

Reference: [https://github.com/isaacs/node-lru-cache](https://github.com/isaacs/node-lru-cache)
