---
title: Deduplicate Global Event Listeners
impact: LOW
impactDescription: single listener for N components
tags: client, event-listeners, subscription
---

## Deduplicate Global Event Listeners

Attach one window listener when the first shortcut registers. Remove it when the last registration ends.

**Incorrect, N instances = N listeners:**

```tsx
import { useEffect } from 'react'

function useKeyboardShortcut(key: string, callback: () => void) {
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.metaKey && e.key === key) {
        callback()
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [key, callback])
}
```

When using the `useKeyboardShortcut` hook multiple times, each instance will register a new listener.

**Correct, N instances = 1 listener:**

```tsx
import { useEffect } from 'react'

const keyCallbacks = new Map<string, Set<() => void>>()

function handleKeyDown(event: KeyboardEvent) {
  if (!event.metaKey) return
  const callbacks = keyCallbacks.get(event.key)
  if (!callbacks) return
  for (const callback of Array.from(callbacks)) {
    if (callbacks.has(callback)) callback()
  }
}

function useKeyboardShortcut(key: string, callback: () => void) {
  useEffect(() => {
    if (keyCallbacks.size === 0) {
      window.addEventListener('keydown', handleKeyDown)
    }
    const callbacks = keyCallbacks.get(key) ?? new Set<() => void>()
    const registration = () => callback()
    callbacks.add(registration)
    keyCallbacks.set(key, callbacks)

    return () => {
      callbacks.delete(registration)
      if (callbacks.size === 0) keyCallbacks.delete(key)
      if (keyCallbacks.size === 0) {
        window.removeEventListener('keydown', handleKeyDown)
      }
    }
  }, [key, callback])
}

function Profile() {
  // Multiple shortcuts will share the same listener
  useKeyboardShortcut('p', () => { /* ... */ }) 
  useKeyboardShortcut('k', () => { /* ... */ })
  // ...
}
```
