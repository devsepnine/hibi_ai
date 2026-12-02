---
title: Subtract Before You Add
impact: MEDIUM
impactDescription: building on dead code and pass-through layers ties new code to dependencies nobody needs, and every later change must carry them
tags: dependency, dead-code, refactor
---

## Subtract Before You Add

Before adding a module, parameter or layer, remove what the change makes dead or redundant, such as unused exports, redundant wrappers, checks that repeat a type guarantee, and orphan references. New code built on top of them inherits dependencies that later changes must carry.

The order matters. Subtracting first shrinks the graph you are about to change, so the addition lands on the real dependencies only. A subtraction is also easy to review on its own, and it keeps the addition small.

When a dependency goes away, check what its facade still does for current callers. If it only forwards calls and the project permits direct access, move internal callers to the replacement's public API and remove the facade, unused imports and unused configuration. Keep facades that still translate a live contract or isolate a dependency that callers cannot access directly. For external compatibility, follow [Migrate Every Caller, Then Delete the Old API](dependency-migrate-then-delete.md).

**Incorrect:**

```ts
// The old adapter has one caller left, and the new feature is wired through it.
export function legacyFetchUser(id: string) {
  return userClient.get(id) // pass-through, adds nothing
}

export async function loadProfile(id: string) {
  const user = await legacyFetchUser(id) // new code now depends on the dead layer
  return { ...user, badges: await badgeClient.list(id) }
}
```

**Correct:**

```ts
// Step 1, its own change: delete the pass-through and point its caller at the client.
// Step 2: add the feature against the real dependency.
export async function loadProfile(id: string) {
  const [user, badges] = await Promise.all([userClient.get(id), badgeClient.list(id)])
  return { ...user, badges }
}
```

Reference: [AI-friendly ownership](../references/ai-ownership.md)
