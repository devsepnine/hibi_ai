---
title: Pass Primitives to List Items for Memoization
impact: HIGH
impactDescription: enables effective memo() comparison
tags: lists, performance, memo, primitives
---

## Pass Primitives to List Items for Memoization

가능하면 리스트 아이템 컴포넌트에 primitive 값, 즉 string, number, boolean만
prop으로 넘긴다. primitive를 쓰면 `memo()`의 shallow comparison이 제대로
작동해서 값이 바뀌지 않은 경우 re-render를 건너뛸 수 있다.

**새 객체 참조를 전달하면 행이 다시 렌더된다.**

```tsx
type User = { id: string; name: string; email: string; avatar: string }

const UserRow = memo(function UserRow({ user }: { user: User }) {
  // memo() compares user by reference, not value
  // If parent creates new user object, this re-renders even if data is same
  return <Text>{user.name}</Text>
})

const renderItem = ({ item }: { item: User }) => <UserRow user={item} />
```

행 데이터가 바뀌지 않았을 때 기존 객체를 재사용하면 memo가 렌더를 건너뛸 수 있다.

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

primitive prop은 메모이제이션을 예측 가능하고 효과적으로 만든다.

**Note:** React Compiler를 활성화했다면 `memo()`나 `useCallback()`을 사용할
필요가 없다. 다만 객체 참조에 대한 원칙은 여전히 적용된다.
