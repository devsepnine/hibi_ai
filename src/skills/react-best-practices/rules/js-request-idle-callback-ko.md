---
title: Defer Non-Critical Work with requestIdleCallback
impact: MEDIUM
impactDescription: keeps UI responsive during background tasks
tags: javascript, performance, idle, scheduling, analytics
---

## Defer Non-Critical Work with requestIdleCallback

**Impact: MEDIUM, keeps UI responsive during background tasks**

`requestIdleCallback()`을 사용해 비핵심 작업을 브라우저 idle 시간에 스케줄링한다. 메인 스레드를 사용자 상호작용과 애니메이션에 양보해 jank를 줄이고 체감 성능을 개선한다.

**Incorrect, blocks main thread during user interaction:**

```typescript
function handleSearch(query: string) {
  const results = searchItems(query)
  setResults(results)

  // These block the main thread immediately
  analytics.track('search', { query })
  saveToRecentSearches(query)
  prefetchTopResults(results.slice(0, 3))
}
```

**Correct, defers non-critical work to idle time:**

```typescript
function handleSearch(query: string) {
  const results = searchItems(query)
  setResults(results)

  // Defer non-critical work to idle periods
  requestIdleCallback(() => {
    analytics.track('search', { query })
  })

  requestIdleCallback(() => {
    saveToRecentSearches(query)
  })

  requestIdleCallback(() => {
    prefetchTopResults(results.slice(0, 3))
  })
}
```

**With timeout for required work:**

```typescript
// After 2 seconds the callback is eligible even without idle time.
// A busy main thread can delay execution beyond the timeout.
requestIdleCallback(
  () => analytics.track('page_view', { path: location.pathname }),
  { timeout: 2000 }
)
```

**Chunking large tasks:**

```typescript
function processLargeDataset(items: Item[]) {
  let index = 0

  function processChunk(deadline: IdleDeadline) {
    // Process items while we have idle time (aim for <50ms chunks)
    while (index < items.length && deadline.timeRemaining() > 0) {
      processItem(items[index])
      index++
    }

    // Schedule next chunk if more items remain
    if (index < items.length) {
      requestIdleCallback(processChunk)
    }
  }

  requestIdleCallback(processChunk)
}
```

**With fallback for unsupported browsers:**

```typescript
const scheduleIdleWork = window.requestIdleCallback ?? ((cb: () => void) => setTimeout(cb, 1))

scheduleIdleWork(() => {
  // Non-critical work
})
```

**When to use:**

- 분석·텔레메트리
- localStorage/IndexedDB에 상태 저장
- 다음 행동에 대비한 리소스 prefetch
- 급하지 않은 데이터 변환
- 비핵심 기능의 lazy 초기화

**When NOT to use:**

- 즉각적인 피드백이 필요한 사용자 동작
- 사용자가 기다리는 렌더링 업데이트
- 시간에 민감한 연산
