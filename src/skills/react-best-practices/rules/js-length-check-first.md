---
title: Early Length Check for Array Comparisons
impact: MEDIUM-HIGH
impactDescription: avoids expensive operations when lengths differ
tags: javascript, arrays, performance, optimization, comparison
---

## Early Length Check for Array Comparisons

When comparing arrays with expensive operations such as sorting, deep equality, or serialization, check lengths first. If lengths differ, the arrays cannot be equal.

In real-world applications, this optimization is especially valuable when the comparison runs in hot paths such as event handlers and render loops.

**Incorrect, always runs expensive comparison:**

```typescript
function hasChanges(current: string[], original: string[]) {
  // Always sorts and serializes, even when lengths differ
  return JSON.stringify(current.toSorted()) !== JSON.stringify(original.toSorted())
}
```

Two `O(n log n)` sorts run even when `current.length` is 5 and `original.length` is 100. There is also overhead of serializing both arrays and comparing the resulting strings.

**Correct, `O(1)` length check first:**

```typescript
function hasChanges(current: string[], original: string[]) {
  // Early return if lengths differ
  if (current.length !== original.length) {
    return true
  }
  // Only sort when lengths match
  const currentSorted = current.toSorted()
  const originalSorted = original.toSorted()
  for (let i = 0; i < currentSorted.length; i++) {
    if (currentSorted[i] !== originalSorted[i]) {
      return true
    }
  }
  return false
}
```

This new approach is more efficient because:
- It avoids the overhead of sorting and serializing the arrays when lengths differ
- It avoids consuming memory for the serialized strings, which is especially important for large arrays
- It returns early when a difference is found
