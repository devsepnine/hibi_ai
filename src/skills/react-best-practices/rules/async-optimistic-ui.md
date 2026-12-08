---
title: Use useOptimistic for Responsive Mutations
impact: MEDIUM
impactDescription: shows pending changes while a save is in progress
tags: react19, actions, useOptimistic, mutations, perceived-performance
---

## Use useOptimistic for Responsive Mutations

React 19’s `useOptimistic` displays a provisional value while an Action is pending. When the Action finishes, the hook uses the committed value from the parent. Handle save failures in the Action to keep the list on screen.

Pair with Actions, meaning `<form action={...}>` or `startTransition`, so the
hook can track pending boundaries and reconcile with the committed
server state.

### Incorrect: manual optimistic-then-rollback

```tsx
const [items, setItems] = useState(initial)

async function addItem(name: string) {
  const temp = { id: Math.random(), name, pending: true }
  setItems((prev) => [...prev, temp])
  try {
    const saved = await createItem(name)
    setItems((prev) => prev.map((it) => (it.id === temp.id ? saved : it)))
  } catch (err) {
    setItems((prev) => prev.filter((it) => it.id !== temp.id))
    showToast(err instanceof Error ? err.message : 'Could not add item')
  }
}
```

Problems: custom rollback logic, easy to leave orphaned "pending" items
on double-submit, state diverges from server if an error is missed.

### Correct: useOptimistic inside an Action

```tsx
import { useOptimistic, useState } from 'react'

function ItemList({ items }: { items: Item[] }) {
  const [draft, setDraft] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [optimisticItems, addOptimistic] = useOptimistic(
    items,
    (state, pending: Item) => [...state, { ...pending, pending: true }],
  )

  async function addAction(formData: FormData) {
    const submitted = formData.get('name')
    if (typeof submitted !== 'string' || !submitted.trim()) {
      setError('Enter an item name.')
      return
    }
    const name = submitted.trim()
    setError(null)
    addOptimistic({ id: crypto.randomUUID(), name })
    try {
      await createItem(name)
      setDraft(current => current === submitted ? '' : current)
    } catch {
      setError('Could not save the item. Try again.')
    }
  }

  return (
    <form action={addAction}>
      <input name="name" value={draft} onChange={event => setDraft(event.target.value)} />
      <button type="submit">Add</button>
      {error && <p role="alert">{error}</p>}
      <ul>
        {optimisticItems.map((it) => (
          <li key={it.id} style={{ opacity: it.pending ? 0.5 : 1 }}>
            {it.name}
          </li>
        ))}
      </ul>
    </form>
  )
}
```

On failure, the Action displays an error and finishes. The provisional item disappears and the original list and draft remain available for retry. On success, the parent must supply the updated `items` so the saved item remains visible.

### Guidelines

- Optimistic updaters must be **pure**, with no I/O and no side effects. They
  re-run on every reconciliation.
- Represent the optimistic distinction visibly, for example dim, spinner, or disabled,
  so users understand the state isn't final.
- For delete/update, stash the prior entry so the optimistic reducer can
  compute the new list; don't rely on hidden local state.
- Don't combine `useOptimistic` with a sibling `useState` that mirrors
  the same data. Pick one source of truth.

Reference: [`useOptimistic`](https://react.dev/reference/react/useOptimistic)
