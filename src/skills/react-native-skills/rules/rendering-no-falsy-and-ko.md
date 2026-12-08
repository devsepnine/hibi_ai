---
title: Use Boolean Conditions for Numeric JSX Children
impact: CRITICAL
impactDescription: keeps numeric text inside Text
tags: rendering, conditional, jsx, crash
---

## Use Boolean Conditions for Numeric JSX Children

숫자를 `&&`의 조건으로 사용하면 값이 0일 때 결과도 0이다. 이를 View의 자식으로 전달하면 Text 밖에 텍스트 노드가 생길 수 있다. React Native 0.82의 Fabric은 빈 문자열 자식을 건너뛴다. 아래 프로필은 이름이 있으면 이름을, 수량이 양수이면 수량을 각각 표시한다.

**잘못된 예. count가 0이면 View에 숫자를 전달한다.**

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

**별도 자식에서 조기 반환하는 예**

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

**Lint rule:**
[eslint-plugin-react](https://github.com/jsx-eslint/eslint-plugin-react/blob/master/docs/rules/jsx-no-leaked-render.md)의
`react/jsx-no-leaked-render`를 활성화하면 자동으로 잡아낸다.
