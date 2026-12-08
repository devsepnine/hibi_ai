---
title: Use contentInset for Dynamic iOS ScrollView Spacing
impact: LOW
impactDescription: adjusts scrollable space on iOS
tags: scrollview, layout, contentInset, performance
---

## Dynamic Insets for iOS ScrollViews

When a bottom toolbar covers content on iOS, apply its height to the bottom insets of the scroll area and indicator. On Android, add bottom padding to the content container so the final item can scroll above the toolbar.

**Content padding on both platforms**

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

**Platform-specific spacing**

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
