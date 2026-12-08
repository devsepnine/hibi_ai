---
title: Use Native Modals Over JS-Based Bottom Sheets
impact: HIGH
impactDescription: native performance, gestures, accessibility
tags: modals, bottom-sheet, native, react-navigation
---

## Use Native Modals Over JS-Based Bottom Sheets

JS 기반 bottom sheet 라이브러리 대신 `presentationStyle="formSheet"`을 사용한
native `<Modal>`이나 React Navigation v7의 native form sheet를 사용한다.
native modal은 제스처와 접근성, 더 나은 성능을 기본 제공한다. 저수준
프리미티브에는 native UI에 의존한다.

**Incorrect, JS-based bottom sheet:**

```tsx
import { useRef } from 'react'
import { Button, Text, View } from 'react-native'
import BottomSheet from 'custom-js-bottom-sheet'

function MyScreen() {
  const sheetRef = useRef<BottomSheet>(null)

  return (
    <View style={{ flex: 1 }}>
      <Button onPress={() => sheetRef.current?.expand()} title='Open' />
      <BottomSheet ref={sheetRef} snapPoints={['50%', '90%']}>
        <View>
          <Text>Sheet content</Text>
        </View>
      </BottomSheet>
    </View>
  )
}
```

**Correct, native Modal with formSheet:**

```tsx
import { useState } from 'react'
import { Modal, View, Text, Button } from 'react-native'

function MyScreen() {
  const [visible, setVisible] = useState(false)

  return (
    <View style={{ flex: 1 }}>
      <Button onPress={() => setVisible(true)} title='Open' />
      <Modal
        visible={visible}
        presentationStyle='formSheet'
        animationType='slide'
        allowSwipeDismissal
        onRequestClose={() => setVisible(false)}
      >
        <View>
          <Text>Sheet content</Text>
          <Button title="Close" onPress={() => setVisible(false)} />
        </View>
      </Modal>
    </View>
  )
}
```

**Correct, React Navigation v7 native form sheet:**

```tsx
// In your navigator
<Stack.Screen
  name='Details'
  component={DetailsScreen}
  options={{
    presentation: 'formSheet',
    sheetAllowedDetents: 'fitToContents',
  }}
/>
```

iOS에서 해당 prop을 지원하는 React Native 버전은 `allowSwipeDismissal`로 시트를 쓸어내려 닫을 수 있다. 닫기 버튼과 시스템 닫기 요청도 같은 상태를 갱신한다.
