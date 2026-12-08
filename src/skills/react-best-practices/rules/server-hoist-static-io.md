---
title: Hoist Static I/O to Module Level
impact: HIGH
impactDescription: avoids repeated file/network I/O per request
tags: server, io, performance, next.js, route-handlers, og-image
---

## Hoist Static I/O to Module Level

**Impact: HIGH, avoids repeated file/network I/O per request**

Read static assets on the first request and keep the pending promise in module scope. Concurrent requests share the read. On failure, propagate the error and clear the cache so the next request can retry. The fetch examples use the Node.js runtime and an `ASSET_ORIGIN` configured with the HTTPS origin serving the font and logo.

**Incorrect, reads font file on every request:**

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

**Correct, shares the first request’s load:**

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

**Correct, synchronous fs at module level:**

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

**Incorrect, reads config on every call:**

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

**Correct, hoists config and template to module level:**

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

When to use this pattern:

- Loading fonts for OG image generation
- Loading static logos, icons, or watermarks
- Reading configuration files that don't change at runtime
- Loading email templates or other static templates
- Any static asset that's the same across all requests

When not to use this pattern:

- Assets that vary per request or user
- Files that may change during runtime. Use caching with TTL instead
- Large files that would consume too much memory if kept loaded
- Sensitive data that shouldn't persist in memory

A server instance reuses its module cache. A new instance loads its own assets. Use the synchronous example when both files ship with the deployment and a missing asset should fail module initialization.
