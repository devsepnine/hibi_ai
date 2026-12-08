---
title: Measuring View Dimensions
impact: MEDIUM
impactDescription: synchronous measurement, avoid unnecessary re-renders
tags: layout, measurement, onLayout, useLayoutEffect
---

## Measuring View Dimensions

변환이 없는 View의 크기는 `onLayout`으로 최초 배치와 이후 변경에서 받는다. 마운트 시점에 크기가 필요하고 호스트에 `getBoundingClientRect()`가 있으면 `useLayoutEffect`에서도 읽을 수 있다. 이 메서드가 없으면 최초 `onLayout`이 크기를 제공한다. 변환이 적용된 시각적 경계와 레이아웃 치수는 다를 수 있다.

**Height only:**

```tsx
import { useLayoutEffect, useRef, useState } from 'react'
import { View, LayoutChangeEvent } from 'react-native'

function MeasuredBox({ children }: { children: React.ReactNode }) {
  const ref = useRef<View>(null)
  const [height, setHeight] = useState<number | undefined>(undefined)

  useLayoutEffect(() => {
    const node = ref.current
    if (!node || !('getBoundingClientRect' in node) || typeof node.getBoundingClientRect !== 'function') return
    const rect = node.getBoundingClientRect()
    setHeight(rect.height)
  }, [])

  const onLayout = (e: LayoutChangeEvent) => {
    setHeight(e.nativeEvent.layout.height)
  }

  return (
    <View ref={ref} onLayout={onLayout}>
      {children}
    </View>
  )
}
```

**Both dimensions:**

```tsx
import { useLayoutEffect, useRef, useState } from 'react'
import { View, LayoutChangeEvent } from 'react-native'

type Size = { width: number; height: number }

function MeasuredBox({ children }: { children: React.ReactNode }) {
  const ref = useRef<View>(null)
  const [size, setSize] = useState<Size | undefined>(undefined)

  useLayoutEffect(() => {
    const node = ref.current
    if (!node || !('getBoundingClientRect' in node) || typeof node.getBoundingClientRect !== 'function') return
    const rect = node.getBoundingClientRect()
    setSize({ width: rect.width, height: rect.height })
  }, [])

  const onLayout = (e: LayoutChangeEvent) => {
    const { width, height } = e.nativeEvent.layout
    setSize((prev) => {
      // for non-primitive states, compare values before firing a re-render
      if (prev?.width === width && prev?.height === height) return prev
      return { width, height }
    })
  }

  return (
    <View ref={ref} onLayout={onLayout}>
      {children}
    </View>
  )
}
```

함수형 setState를 사용해 비교하며, 콜백 안에서 state를 직접 읽지 않는다.
