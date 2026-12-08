---
title: Use `.get()` and `.set()` for Reanimated Shared Values (not .value)
impact: LOW
impactDescription: required for React Compiler compatibility
tags: reanimated, react-compiler, shared-values
---

## Use `.get()` and `.set()` for Shared Values with React Compiler

Update the shared value in the event handler and read it inside an animated style. With React Compiler, use the supported `.get()` and `.set()` accessors.

**Incorrect, breaks with React Compiler:**

```tsx
import { Button } from 'react-native'
import Animated, { useAnimatedStyle, useSharedValue } from 'react-native-reanimated'

function ExpandBar() {
  const width = useSharedValue(40)
  const style = useAnimatedStyle(() => ({ width: width.value }))

  return (
    <>
      <Button title="Expand" onPress={() => { width.value += 10 }} />
      <Animated.View style={[{ height: 16, backgroundColor: 'blue' }, style]} />
    </>
  )
}
```

**Correct, React Compiler compatible:**

```tsx
import { Button } from 'react-native'
import Animated, { useAnimatedStyle, useSharedValue } from 'react-native-reanimated'

function ExpandBar() {
  const width = useSharedValue(40)
  const style = useAnimatedStyle(() => ({ width: width.get() }))

  return (
    <>
      <Button title="Expand" onPress={() => { width.set(value => value + 10) }} />
      <Animated.View style={[{ height: 16, backgroundColor: 'blue' }, style]} />
    </>
  )
}
```

See the
[Reanimated docs](https://docs.swmansion.com/react-native-reanimated/docs/core/useSharedValue/#react-compiler-support)
for more.
