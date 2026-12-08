---
title: Wrap Strings in Text Components
impact: CRITICAL
impactDescription: keeps raw text inside text components
tags: rendering, text, core
---

## Wrap Strings in Text Components

표시할 문자열은 `<Text>` 안에 둔다. 비어 있지 않은 문자열을 `<View>` 바로 아래에 두면 텍스트 컴포넌트 밖에 텍스트 노드가 생긴다.

**잘못된 예. 문자열을 View에 직접 전달한다.**

```tsx
import { View } from 'react-native'

function Greeting({ name }: { name: string }) {
  return <View>Hello, {name}!</View>
}
```

**Correct:**

```tsx
import { View, Text } from 'react-native'

function Greeting({ name }: { name: string }) {
  return (
    <View>
      <Text>Hello, {name}!</Text>
    </View>
  )
}
```
