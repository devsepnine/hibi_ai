---
title: Use Lazy State Initialization
impact: MEDIUM
impactDescription: wasted computation on every render
tags: react, hooks, useState, performance, initialization
---

## Use Lazy State Initialization

Pass a function to `useState` for expensive initial values. Without the function form, the initializer runs on every render even though the value is only used once.

**Parsing initial settings on every render**

```tsx
function UserProfile({ initialSettingsJson }: { initialSettingsJson: string }) {
  const [settings, setSettings] = useState(JSON.parse(initialSettingsJson))
  return <SettingsForm settings={settings} onChange={setSettings} />
}
```

**Lazy initialization**

```tsx
import { useState } from 'react'

function UserProfile({ initialSettingsJson }: { initialSettingsJson: string }) {
  const [settings, setSettings] = useState(() => JSON.parse(initialSettingsJson))
  return <SettingsForm settings={settings} onChange={setSettings} />
}
```

Supply the same valid JSON string on the server and client. This prop is an initial snapshot. For a derived value that must track later prop changes, compute it from the current inputs. Keep the initializer pure because development Strict Mode may call it twice. Read browser storage after mount or provide a server-readable initial value.
