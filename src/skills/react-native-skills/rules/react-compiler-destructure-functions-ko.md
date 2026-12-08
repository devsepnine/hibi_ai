---
title: Preserve the Receiver When Passing a Method
impact: HIGH
impactDescription: correct method calls and precise callback dependencies
tags: rerender, hooks, performance, react-compiler
---

## 메서드를 콜백으로 전달할 때 수신 객체를 유지한다

함수 prop처럼 수신 객체가 필요 없는 콜백은 구조 분해해 의존성을 좁힐 수 있다. 메서드가 `this`를 사용하면 소유 객체를 통해 호출한다. 일반 메서드의 프로퍼티를 읽을 때는 기존 함수 참조가 반환된다.

**잘못된 예**

```tsx
import { Button } from 'react-native'

type Counter = { count: number; increment(this: Counter): void }

function IncrementButton({ counter }: { counter: Counter }) {
  const { increment } = counter
  return <Button title="Increment" onPress={() => increment()} />
}
```

**수신 객체와 독립적인 콜백을 구분한 예**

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
