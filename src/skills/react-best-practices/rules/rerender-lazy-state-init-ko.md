---
title: Use Lazy State Initialization
impact: MEDIUM
impactDescription: wasted computation on every render
tags: react, hooks, useState, performance, initialization
---

## Lazy State Initialization을 사용한다

비싼 초기값에는 함수를 `useState`에 전달한다. 함수 형태가 아니면 값이 단 한 번만 사용됨에도 매 렌더마다 initializer가 실행된다.

**매 렌더에서 초기 설정을 파싱하는 예**

```tsx
function UserProfile({ initialSettingsJson }: { initialSettingsJson: string }) {
  const [settings, setSettings] = useState(JSON.parse(initialSettingsJson))
  return <SettingsForm settings={settings} onChange={setSettings} />
}
```

**지연 초기화**

```tsx
import { useState } from 'react'

function UserProfile({ initialSettingsJson }: { initialSettingsJson: string }) {
  const [settings, setSettings] = useState(() => JSON.parse(initialSettingsJson))
  return <SettingsForm settings={settings} onChange={setSettings} />
}
```

서버와 클라이언트에 동일한 유효 JSON 문자열을 전달한다. 이 prop은 최초 상태의 스냅샷이다. 이후 변경되는 입력으로부터 값을 계산할 때는 해당 입력을 의존성으로 계산한다. 개발 Strict Mode에서는 초기화 함수를 두 번 호출할 수 있으므로 순수하게 유지한다. 브라우저 저장소를 읽을 때는 마운트 이후에 읽거나 서버에서도 사용할 수 있는 초기값을 제공한다.
