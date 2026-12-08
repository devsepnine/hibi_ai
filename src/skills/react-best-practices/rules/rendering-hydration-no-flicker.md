---
title: Apply the Stored Theme Before Hydration
impact: MEDIUM
impactDescription: applies the stored theme during page load
tags: rendering, ssr, hydration, localStorage, flicker
---

## Apply the Stored Theme Before Hydration

Render a default theme on the server. When localStorage holds the user’s theme, use a synchronous script to update the wrapper class before React hydrates it.

**Incorrect, breaks SSR:**

```tsx
function ThemeWrapper({ children }: { children: ReactNode }) {
  // localStorage is not available on server - throws error
  const theme = localStorage.getItem('theme') || 'light'
  
  return (
    <div className={theme}>
      {children}
    </div>
  )
}
```

Server-side rendering will fail because `localStorage` is undefined.

**Incorrect, visual flickering:**

```tsx
function ThemeWrapper({ children }: { children: ReactNode }) {
  const [theme, setTheme] = useState('light')
  
  useEffect(() => {
    // Runs after hydration - causes visible flash
    const stored = localStorage.getItem('theme')
    if (stored) {
      setTheme(stored)
    }
  }, [])
  
  return (
    <div className={theme}>
      {children}
    </div>
  )
}
```

Component first renders with default value `light`, then updates after hydration, causing a visible flash of incorrect content.

**Apply the stored theme before hydration**

```tsx
function ThemeWrapper({ children }: { children: ReactNode }) {
  const inlineScript = `
    (function() {
      try {
        var theme = localStorage.getItem('theme');
        var el = document.getElementById('theme-wrapper');
        if (el && theme) el.className = theme;
      } catch (e) {}
    })();
  `
  return (
    <>
      <div id="theme-wrapper" className="light" suppressHydrationWarning>
        {children}
      </div>
      <script dangerouslySetInnerHTML={{ __html: inlineScript }} />
    </>
  )
}
```

If no theme is stored or storage is unavailable, the server’s light class stays in place. The script can change that class to dark before hydration, so apply `suppressHydrationWarning` only to the wrapper. Its children must still match the server render.
