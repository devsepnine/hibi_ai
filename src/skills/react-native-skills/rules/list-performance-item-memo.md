---
title: Pass Primitives to List Items for Memoization
impact: HIGH
impactDescription: enables effective memo() comparison
tags: lists, performance, memo, primitives
---

## Pass Primitives to List Items for Memoization

When possible, pass only primitive values such as strings, numbers, and booleans as props
to list item components. Primitives enable shallow comparison in `memo()` to
work correctly, skipping re-renders when values haven't changed.

**A new object reference triggers a row render:**

```tsx
type User = { id: string; name: string; email: string; avatar: string }

const UserRow = memo(function UserRow({ user }: { user: User }) {
  // memo() compares user by reference, not value
  // If parent creates new user object, this re-renders even if data is same
  return <Text>{user.name}</Text>
})

const renderItem = ({ item }: { item: User }) => <UserRow user={item} />
```

Keeping the same object for an unchanged row also lets memo skip its render.

**Correct, primitive props enable shallow comparison:**

```tsx
const UserRow = memo(function UserRow({ name }: { name: string }) {
  return <Text>{name}</Text>
})

const renderItem = ({ item }: { item: User }) => <UserRow name={item.name} />
```

**Pass only what you need:**

```tsx
const objectProp = <UserRowWithObject user={item} />
const nameProp = <UserRowWithName name={item.name} />
```

**For callbacks, hoist or use item ID:**

```tsx
type RowProps = { id: string; name: string; onSelect: (id: string) => void }

const UserRow = memo(function UserRow({ id, name, onSelect }: RowProps) {
  return <Pressable onPress={() => onSelect(id)}><Text>{name}</Text></Pressable>
})

const renderItem = ({ item }: { item: User }) => (
  <UserRow id={item.id} name={item.name} onSelect={handlePress} />
)
```

Primitive props make memoization predictable and effective.

**Note:** If you have the React Compiler enabled, you do not need to use
`memo()` or `useCallback()`, but the object references still apply.
