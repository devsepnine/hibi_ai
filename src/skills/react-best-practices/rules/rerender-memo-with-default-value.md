---

title: Pass a Stable Default Callback to a Memoized Child
impact: MEDIUM
impactDescription: preserves child prop identity across parent renders
tags: rerender, memo, optimization

---

## Pass a stable default callback to a memoized child

A default function created each time the parent renders changes the callback prop of its child. A module-level default lets a memoized child receive the same callback. For the memoized component itself, React compares the incoming props before evaluating default parameters.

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
