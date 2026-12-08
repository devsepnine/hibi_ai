---
title: Defer Non-Critical Third-Party Libraries
impact: MEDIUM
impactDescription: loads after hydration
tags: bundle, third-party, analytics, defer
---

## Defer Non-Critical Third-Party Libraries

Analytics, logging, error tracking는 사용자 상호작용을 막지 않는다. hydration 이후에 로드한다.

**Incorrect, blocks initial bundle:**

```tsx
import { Analytics } from '@vercel/analytics/react'

export default function RootLayout({ children }) {
  return (
    <html>
      <body>
        {children}
        <Analytics />
      </body>
    </html>
  )
}
```

**Correct, loads after hydration:**

```tsx
'use client'

import dynamic from 'next/dynamic'

export const DeferredAnalytics = dynamic(
  () => import('@vercel/analytics/react').then(m => m.Analytics),
  { ssr: false }
)


```

서버 루트 레이아웃에서 위 클라이언트 모듈을 렌더한다.

```tsx
import { DeferredAnalytics } from './DeferredAnalytics'
import type { ReactNode } from 'react'

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html>
      <body>
        {children}
        <DeferredAnalytics />
      </body>
    </html>
  )
}
```
