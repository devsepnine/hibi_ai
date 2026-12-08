---
title: Use `.get()` and `.set()` for Reanimated Shared Values (not .value)
impact: LOW
impactDescription: required for React Compiler compatibility
tags: reanimated, react-compiler, shared-values
---

## Use `.get()` and `.set()` for Shared Values with React Compiler

이벤트 핸들러에서 공유 값을 바꾸고 animated style에서 읽는다. React Compiler를 사용할 때는 `.get()`과 `.set()`을 쓴다.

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

자세한 내용은
[Reanimated 문서](https://docs.swmansion.com/react-native-reanimated/docs/core/useSharedValue/#react-compiler-support)를
참고한다.
