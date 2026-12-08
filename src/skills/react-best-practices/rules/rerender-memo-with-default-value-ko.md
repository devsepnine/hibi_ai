---

title: Pass a Stable Default Callback to a Memoized Child
impact: MEDIUM
impactDescription: preserves child prop identity across parent renders
tags: rerender, memo, optimization

---

## 메모이제이션된 자식에 안정적인 기본 콜백 전달

부모가 다시 렌더될 때마다 생성한 기본 함수는 자식의 prop을 바꾼다. 자식이 memo를 사용하면 기본 콜백을 모듈 상수로 두어 같은 prop을 재사용할 수 있다. memo로 감싼 컴포넌트 자체의 생략된 prop은 기본 매개변수를 평가하기 전에 비교된다.

```tsx
import { memo } from 'react'

const AvatarButton = memo(function AvatarButton({ onClick }: { onClick: () => void }) {
  return <button onClick={onClick}>Avatar</button>
})

const NOOP = () => {}

function UserAvatar({ onClick = NOOP }: { onClick?: () => void }) {
  return <AvatarButton onClick={onClick} />
}
```
