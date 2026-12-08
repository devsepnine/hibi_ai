---
title: Use Boolean Conditions for Numeric JSX Children
impact: CRITICAL
impactDescription: keeps numeric text inside Text
tags: rendering, conditional, jsx, crash
---

## Use Boolean Conditions for Numeric JSX Children

A numeric left operand of `&&` returns the number itself when it is zero. As a child of View, that can create a text node outside Text. React Native 0.82 Fabric skips empty string children. This profile shows the name when present and the count when positive, independently.

**Incorrect, a zero count becomes a child of View:**

```tsx
function Profile({ name, count }: { name: string; count: number }) {
  return (
    <View>
      {name && <Text>{name}</Text>}
      {count && <Text>{count} items</Text>}
    </View>
  )
}
```

**Correct, ternary with null:**

```tsx
function Profile({ name, count }: { name: string; count: number }) {
  return (
    <View>
      {name ? <Text>{name}</Text> : null}
      {count > 0 ? <Text>{count} items</Text> : null}
    </View>
  )
}
```

**Correct, explicit boolean coercion:**

```tsx
function Profile({ name, count }: { name: string; count: number }) {
  return (
    <View>
      {!!name && <Text>{name}</Text>}
      {count > 0 && <Text>{count} items</Text>}
    </View>
  )
}
```

**Early return inside the count component:**

```tsx
function ItemCount({ count }: { count: number }) {
  if (!(count > 0)) return null
  return <Text>{count} items</Text>
}

function Profile({ name, count }: { name: string; count: number }) {
  return (
    <View>
      {name ? <Text>{name}</Text> : null}
      <ItemCount count={count} />
    </View>
  )
}
```

**Lint rule:** Enable `react/jsx-no-leaked-render` from
[eslint-plugin-react](https://github.com/jsx-eslint/eslint-plugin-react/blob/master/docs/rules/jsx-no-leaked-render.md)
to catch this automatically.
