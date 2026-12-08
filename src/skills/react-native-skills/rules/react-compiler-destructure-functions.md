---
title: Preserve the Receiver When Passing a Method
impact: HIGH
impactDescription: correct method calls and precise callback dependencies
tags: rerender, hooks, performance, react-compiler
---

## Preserve the Receiver When Passing a Method

Destructure receiver-independent callbacks such as function props to narrow the dependencies React Compiler tracks. Call methods that use `this` through their owning object. Reading an ordinary method property returns the existing function reference.

**Incorrect**

```tsx
import { Button } from 'react-native'

type Counter = { count: number; increment(this: Counter): void }

function IncrementButton({ counter }: { counter: Counter }) {
  const { increment } = counter
  return <Button title="Increment" onPress={() => increment()} />
}
```

**Preserve the method receiver and extract the independent callback**

```tsx
import { Button } from 'react-native'

type Counter = { count: number; increment(this: Counter): void }

function IncrementButton({ counter, onSave }: { counter: Counter; onSave: () => void }) {
  const handlePress = () => {
    counter.increment()
    onSave()
  }
  return <Button title="Increment" onPress={handlePress} />
}
```
