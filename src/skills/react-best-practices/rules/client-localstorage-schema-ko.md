---
title: Version and Minimize localStorage Data
impact: MEDIUM
impactDescription: prevents schema conflicts, reduces storage size
tags: client, localStorage, storage, versioning, data-minimization
---

## Version and Minimize localStorage Data

키에 버전 prefix를 붙이고 필요한 필드만 저장한다. 스키마 충돌과 민감 정보의 우발적 저장을 방지한다.

**Incorrect:**

```typescript
// No version, stores everything, no error handling
localStorage.setItem('userConfig', JSON.stringify(fullUserObject))
const data = localStorage.getItem('userConfig')
```

**Correct:**

```typescript
const VERSION = 'v2'

function saveConfig(config: { theme: string; language: string }) {
  try {
    localStorage.setItem(`userConfig:${VERSION}`, JSON.stringify({
      theme: config.theme,
      language: config.language,
    }))
    return true
  } catch {
    return false
  }
}

function loadConfig() {
  try {
    const data = localStorage.getItem(`userConfig:${VERSION}`)
    return data ? JSON.parse(data) : null
  } catch {
    return null
  }
}

// Migration from v1 to v2
function migrate() {
  try {
    const v1 = localStorage.getItem('userConfig:v1')
    if (!v1) return
    const current = localStorage.getItem(`userConfig:${VERSION}`)
    if (current !== null) {
      const config = JSON.parse(current)
      if (typeof config?.theme === 'string' && typeof config.language === 'string') {
        localStorage.removeItem('userConfig:v1')
      }
      return
    }
    const old = JSON.parse(v1)
    if (typeof old?.darkMode !== 'boolean' || typeof old.lang !== 'string') return
    if (saveConfig({ theme: old.darkMode ? 'dark' : 'light', language: old.lang })) {
      localStorage.removeItem('userConfig:v1')
    }
  } catch {}
}
```

**Store minimal fields from server responses:**

```typescript
// User object has 20+ fields, only store what UI needs
function cachePrefs(user: FullUser) {
  try {
    localStorage.setItem('prefs:v1', JSON.stringify({
      theme: user.preferences.theme,
      notifications: user.preferences.notifications
    }))
  } catch {}
}
```

**Always wrap in try-catch:** `getItem()`, `setItem()`은 incognito/private 모드인 Safari와 Firefox, 할당량 초과, 비활성화 상태에서 throw를 던진다.

**Benefits:** versioning을 통한 스키마 진화, 저장 크기 감소, 토큰/PII/내부 플래그의 저장 방지.
