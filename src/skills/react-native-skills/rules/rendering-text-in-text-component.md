---
title: Wrap Strings in Text Components
impact: CRITICAL
impactDescription: keeps raw text inside text components
tags: rendering, text, core
---

## Wrap Strings in Text Components

Render visible text inside `<Text>`. A non-empty string directly inside `<View>` creates a raw text child outside a text component.

**Incorrect, raw text directly inside View:**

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
