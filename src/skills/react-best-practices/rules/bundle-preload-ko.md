---
title: Preload Based on User Intent
impact: MEDIUM
impactDescription: reduces perceived latency
tags: bundle, preload, user-intent, hover
---

## Preload Based on User Intent

사용자가 사용할 가능성이 높은 시점에 무거운 번들을 미리 로드해 체감 지연을 줄인다.

**Example, preload on hover/focus:**

```tsx
import { useState } from 'react'

function EditorButton({ onClick }: { onClick: () => void }) {
  const [error, setError] = useState(false)
  const [opening, setOpening] = useState(false)

  function preload() {
    // The open action retries the import and reports any failure.
    void import('./monaco-editor').catch(() => {})
  }

  async function openEditor() {
    setError(false)
    setOpening(true)
    try {
      const editor = await import('./monaco-editor')
      await editor.init()
      await onClick()
    } catch {
      setError(true)
    } finally {
      setOpening(false)
    }
  }

  return (
    <>
      <button disabled={opening} onMouseEnter={preload} onFocus={preload} onClick={openEditor}>
        Open Editor
      </button>
      {error && <span role="alert">Could not open the editor. Try again.</span>}
    </>
  )
}
```

**Example, preload when feature flag is enabled:**

```tsx
import { useEffect } from 'react'

function FlagsProvider({ children, flags }: Props) {
  useEffect(() => {
    if (flags.editorEnabled) {
      // Opening the editor owns initialization and error reporting.
      void import('./monaco-editor').catch(() => {})
    }
  }, [flags.editorEnabled])

  return <FlagsContext.Provider value={flags}>
    {children}
  </FlagsContext.Provider>
}
```

React Effect와 브라우저 이벤트 핸들러는 클라이언트에서 실행된다. 서버 번들에 지연 모듈이 포함되는지는 번들러가 결정한다. 제외가 필요하면 프레임워크의 클라이언트 경계나 빌드 설정을 적용한 뒤 서버 청크를 확인한다.
