---
title: Conditional Module Loading
impact: HIGH
impactDescription: loads large data only when needed
tags: bundle, conditional-loading, lazy-loading
---

## Conditional Module Loading

큰 데이터나 모듈은 해당 기능이 활성화된 경우에만 로드한다.

**Example, lazy-load animation frames:**

```tsx
import { useEffect, useState } from 'react'

function AnimationPlayer({ enabled, setEnabled }: { enabled: boolean; setEnabled: React.Dispatch<React.SetStateAction<boolean>> }) {
  const [frames, setFrames] = useState<Frame[] | null>(null)

  useEffect(() => {
    if (!enabled || frames) return
    let active = true
    import('./animation-frames.js').then(
      mod => { if (active) setFrames(mod.frames) },
      () => { if (active) setEnabled(false) },
    )
    return () => { active = false }
  }, [enabled, frames, setEnabled])

  if (!enabled) return null
  if (!frames) return <Skeleton />
  return <Canvas frames={frames} />
}
```

React Effect와 브라우저 이벤트 핸들러는 클라이언트에서 실행된다. 서버 번들에 지연 모듈이 포함되는지는 번들러가 결정한다. 제외가 필요하면 프레임워크의 클라이언트 경계나 빌드 설정을 적용한 뒤 서버 청크를 확인한다.
