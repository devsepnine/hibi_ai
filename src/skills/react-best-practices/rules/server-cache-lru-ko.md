---
title: Cross-Request LRU Caching
impact: HIGH
impactDescription: caches across requests
tags: server, cache, lru, cross-request
---

## 요청 간 LRU 캐싱

`React.cache()`는 같은 React Server Component 렌더 안에서 결과를 공유한다. 사용자가 버튼 A를 누르고 다음에 버튼 B를 누르는 경우처럼 순차적인 요청들 사이에서 공유될 데이터에는 LRU 캐시를 사용한다.

**구현:**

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

사용자가 없다는 결과도 같은 TTL 동안 캐시한다. 그 사이 사용자가 생성되면 해당 키를 무효화해 새 레코드를 즉시 조회할 수 있게 한다.

수 초 이내에 여러 엔드포인트가 동일한 데이터를 필요로 하는 순차적 사용자 액션에서 사용한다.

**Vercel [Fluid Compute](https://vercel.com/docs/fluid-compute) 환경:** 여러 동시 요청이 동일 함수 인스턴스와 캐시를 공유할 수 있어 LRU 캐싱 효과가 특히 크다. Redis 같은 외부 저장소 없이도 요청 간에 캐시가 유지된다.

**서버리스 인스턴스 재사용.** 같은 실행 환경이 후속 호출을 처리하면 모듈 수준 캐시를 다시 사용할 수 있다. 콜드 스타트나 다른 인스턴스는 별도 캐시로 시작한다. 인스턴스 간 공유가 필요하면 외부 캐시를 사용한다.

참고: [https://github.com/isaacs/node-lru-cache](https://github.com/isaacs/node-lru-cache)
