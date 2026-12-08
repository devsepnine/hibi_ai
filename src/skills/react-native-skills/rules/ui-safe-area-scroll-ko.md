---
title: Use contentInsetAdjustmentBehavior for Safe Areas
impact: MEDIUM
impactDescription: native safe area handling, no layout shifts
tags: safe-area, scrollview, layout
---

## Use contentInsetAdjustmentBehavior for Safe Areas

iOS 화면의 루트 ScrollView에서 `contentInsetAdjustmentBehavior="automatic"`을 사용하면 시스템이 스크롤 콘텐츠에 safe area를 반영한다.

**Incorrect, SafeAreaView wrapper:**

```tsx
import { SafeAreaView, ScrollView, View, Text } from 'react-native'

function MyScreen() {
  return (
    <SafeAreaView style={{ flex: 1 }}>
      <ScrollView>
        <View>
          <Text>Content</Text>
        </View>
      </ScrollView>
    </SafeAreaView>
  )
}
```

**Incorrect, manual safe area padding:**

```tsx
import { ScrollView, View, Text } from 'react-native'
import { useSafeAreaInsets } from 'react-native-safe-area-context'

function MyScreen() {
  const insets = useSafeAreaInsets()

  return (
    <ScrollView contentContainerStyle={{ paddingTop: insets.top }}>
      <View>
        <Text>Content</Text>
      </View>
    </ScrollView>
  )
}
```

**Correct, native content inset adjustment:**

```tsx
import { ScrollView, View, Text } from 'react-native'

function MyScreen() {
  return (
    <ScrollView contentInsetAdjustmentBehavior='automatic'>
      <View>
        <Text>Content</Text>
      </View>
    </ScrollView>
  )
}
```

iOS는 상태 표시줄이나 내비게이션 바가 차지하는 safe area에 맞춰 스크롤 여백을 조정한다. 키보드 높이 변화까지 자동 반영하려면 `automaticallyAdjustKeyboardInsets`를 별도로 켠다.
