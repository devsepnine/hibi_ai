---
title: Hoist Static I/O to Module Level
impact: HIGH
impactDescription: avoids repeated file/network I/O per request
tags: server, io, performance, next.js, route-handlers, og-image
---

## 정적 I/O를 모듈 레벨로 호이스트한다

**Impact: HIGH, 요청마다 반복되는 파일/네트워크 I/O를 회피**

첫 요청에서 정적 자산을 읽고 진행 중인 Promise를 모듈에 보관한다. 동시 요청은 같은 읽기를 기다린다. 읽기가 실패하면 요청에 오류를 전달하고 캐시를 비워 다음 요청이 다시 시도할 수 있게 한다. 아래 fetch 예제는 Node.js 런타임과 폰트·로고를 제공하는 HTTPS 주소인 `ASSET_ORIGIN`을 사용한다.

**잘못된 예, 매 요청마다 폰트 파일을 읽음:**

```tsx
import { Buffer } from 'node:buffer'
import { ImageResponse } from 'next/og'

export const runtime = 'nodejs'

async function loadBytes(path: string) {
  const response = await fetch(new URL(path, process.env.ASSET_ORIGIN))
  if (!response.ok) throw new Error(`Could not load ${path}: HTTP ${response.status}`)
  return response.arrayBuffer()
}

async function loadAssets() {
  const [font, logo] = await Promise.all([
    loadBytes('/fonts/Inter.ttf'),
    loadBytes('/images/logo.png'),
  ])
  return { font, logoSrc: `data:image/png;base64,${Buffer.from(logo).toString('base64')}` }
}

export async function GET() {
  const { font, logoSrc } = await loadAssets()
  return new ImageResponse(
    <div style={{ display: 'flex', fontFamily: 'Inter' }}>
      <img src={logoSrc} width={48} height={48} />
      Hello World
    </div>,
    { fonts: [{ name: 'Inter', data: font }] }
  )
}
```

**올바른 예, 첫 요청에서 시작한 로드를 공유:**

```tsx
import { Buffer } from 'node:buffer'
import { ImageResponse } from 'next/og'

export const runtime = 'nodejs'

async function loadBytes(path: string) {
  const response = await fetch(new URL(path, process.env.ASSET_ORIGIN))
  if (!response.ok) throw new Error(`Could not load ${path}: HTTP ${response.status}`)
  return response.arrayBuffer()
}

async function loadAssets() {
  const [font, logo] = await Promise.all([
    loadBytes('/fonts/Inter.ttf'),
    loadBytes('/images/logo.png'),
  ])
  return { font, logoSrc: `data:image/png;base64,${Buffer.from(logo).toString('base64')}` }
}

let assets: ReturnType<typeof loadAssets> | undefined

export async function GET() {
  assets ??= loadAssets().catch(error => {
    assets = undefined
    throw error
  })
  const { font, logoSrc } = await assets
  return new ImageResponse(
    <div style={{ display: 'flex', fontFamily: 'Inter' }}>
      <img src={logoSrc} width={48} height={48} />
      Hello World
    </div>,
    { fonts: [{ name: 'Inter', data: font }] }
  )
}
```

**올바른 예, 모듈 레벨에서 동기 fs:**

```tsx
import { ImageResponse } from 'next/og'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

export const runtime = 'nodejs'

const font = readFileSync(join(process.cwd(), 'public/fonts/Inter.ttf'))
const logo = readFileSync(join(process.cwd(), 'public/images/logo.png'))
const logoSrc = `data:image/png;base64,${logo.toString('base64')}`

export async function GET() {
  return new ImageResponse(
    <div style={{ display: 'flex', fontFamily: 'Inter' }}>
      <img src={logoSrc} width={48} height={48} />
      Hello World
    </div>,
    { fonts: [{ name: 'Inter', data: font }] }
  )
}
```

**잘못된 예, 호출마다 config 읽기:**

```typescript
import fs from 'node:fs/promises'

export async function processRequest(data: Data) {
  const config = JSON.parse(
    await fs.readFile('./config.json', 'utf-8')
  )
  const template = await fs.readFile('./template.html', 'utf-8')

  return render(template, data, config)
}
```

**올바른 예, config와 template을 모듈 레벨로 호이스트:**

```typescript
import fs from 'node:fs/promises'

async function loadStaticFiles() {
  const [text, template] = await Promise.all([
    fs.readFile('./config.json', 'utf-8'),
    fs.readFile('./template.html', 'utf-8'),
  ])
  return { config: JSON.parse(text), template }
}

let files: ReturnType<typeof loadStaticFiles> | undefined

export async function processRequest(data: Data) {
  files ??= loadStaticFiles().catch(error => {
    files = undefined
    throw error
  })
  const { config, template } = await files
  return render(template, data, config)
}
```

이 패턴을 사용하는 시점:

- OG image 생성을 위한 폰트 로딩
- 정적 로고, 아이콘, 워터마크 로딩
- 런타임에 변하지 않는 설정 파일 읽기
- 이메일 템플릿 등 정적 템플릿 로딩
- 모든 요청에서 동일한 정적 자산

이 패턴을 사용하지 않는 시점:

- 요청 또는 사용자별로 달라지는 자산
- 런타임 도중 변경 가능한 파일. 대신 TTL이 있는 캐싱을 사용한다
- 유지하면 메모리를 과도하게 소비할 큰 파일
- 메모리에 남아 있어서는 안 되는 민감 정보

모듈 캐시는 같은 서버 인스턴스에서 재사용된다. 새 인스턴스는 자체 자산을 읽는다. 동기식 예제는 배포물에 두 파일이 포함되어 있고, 파일을 읽지 못하면 모듈 초기화를 실패시켜야 할 때 사용한다.
