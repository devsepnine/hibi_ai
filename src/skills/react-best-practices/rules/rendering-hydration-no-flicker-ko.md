---
title: Apply the Stored Theme Before Hydration
impact: MEDIUM
impactDescription: applies the stored theme during page load
tags: rendering, ssr, hydration, localStorage, flicker
---

## Hydration 전에 저장된 테마를 적용한다

서버는 기본 테마로 렌더링한다. 사용자가 선택한 테마가 localStorage에 있으면 React가 hydrate하기 전에 동기 스크립트로 래퍼의 클래스를 갱신한다.

**잘못된 예, SSR이 깨짐:**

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

`localStorage`가 정의되지 않아 서버 측 렌더링에서 실패한다.

**잘못된 예, 시각적 깜빡임 발생:**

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

컴포넌트가 먼저 기본값 `light`로 렌더되고, hydration 이후 갱신되어 잘못된 콘텐츠가 잠깐 보이는 깜빡임이 발생한다.

**저장된 테마를 hydration 전에 적용하는 예**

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

저장된 테마가 없거나 저장소를 읽을 수 없으면 서버가 지정한 light가 유지된다. 스크립트가 클래스를 dark로 바꾸면 DOM의 클래스가 React가 기대하는 값과 달라지므로, 래퍼에만 `suppressHydrationWarning`을 지정한다. 자식의 첫 렌더 결과는 서버와 일치해야 한다.
