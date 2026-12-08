---
title: Use Activity Component for Show/Hide
impact: MEDIUM
impactDescription: preserves state/DOM
tags: rendering, activity, visibility, state-preservation
---

## 표시/숨김에는 Activity 컴포넌트를 사용한다

자주 표시 여부가 토글되는 비싼 컴포넌트의 상태와 DOM을 보존하려면 React의 `<Activity>`를 사용한다.

**사용 예:**

```tsx
import { Activity } from 'react'

function Dropdown({ isOpen }: Props) {
  return (
    <Activity mode={isOpen ? 'visible' : 'hidden'}>
      <ExpensiveMenu />
    </Activity>
  )
}
```

숨긴 메뉴는 상태와 DOM을 보존한다. 숨긴 동안에도 props나 context가 바뀌면 React가 낮은 우선순위로 메뉴를 다시 렌더할 수 있다.
