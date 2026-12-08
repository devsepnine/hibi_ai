---
title: Use contentInset for Dynamic iOS ScrollView Spacing
impact: LOW
impactDescription: adjusts scrollable space on iOS
tags: scrollview, layout, contentInset, performance
---

## iOS ScrollView의 동적 여백

iOS에서 하단 도구 막대가 콘텐츠를 가리면 막대 높이를 스크롤 영역과 인디케이터의 하단 inset에 반영한다. Android에서는 콘텐츠 컨테이너의 하단 패딩으로 마지막 항목까지 스크롤할 공간을 확보한다.

**콘텐츠 패딩만 사용하는 예**

```tsx
import type { ReactNode } from 'react'
import { ScrollView } from 'react-native'

function Feed({ bottomOffset, children }: { bottomOffset: number; children: ReactNode }) {
  return (
    <ScrollView contentContainerStyle={{ paddingBottom: bottomOffset }}>
      {children}
    </ScrollView>
  )
}
```

**플랫폼에 따라 여백을 적용하는 예**

```tsx
import type { ReactNode } from 'react'
import { Platform, ScrollView } from 'react-native'

function Feed({ bottomOffset, children }: { bottomOffset: number; children: ReactNode }) {
  const spacing = Platform.OS === 'ios'
    ? {
        contentInset: { bottom: bottomOffset },
        scrollIndicatorInsets: { bottom: bottomOffset },
      }
    : { contentContainerStyle: { paddingBottom: bottomOffset } }

  return <ScrollView {...spacing}>{children}</ScrollView>
}
```
