---
title: Conditional Module Loading
impact: HIGH
impactDescription: loads large data only when needed
tags: bundle, conditional-loading, lazy-loading
---

## Conditional Module Loading

Load large data or modules only when a feature is activated.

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

React Effects and browser event handlers run on the client. The bundler determines whether a lazy module is present in server output. If it must be excluded, configure the framework’s client boundary or build settings and inspect the generated server chunks.
