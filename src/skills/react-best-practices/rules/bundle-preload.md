---
title: Preload Based on User Intent
impact: MEDIUM
impactDescription: reduces perceived latency
tags: bundle, preload, user-intent, hover
---

## Preload Based on User Intent

Preload heavy bundles before they're needed to reduce perceived latency.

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

React Effects and browser event handlers run on the client. The bundler determines whether a lazy module is present in server output. If it must be excluded, configure the framework’s client boundary or build settings and inspect the generated server chunks.
