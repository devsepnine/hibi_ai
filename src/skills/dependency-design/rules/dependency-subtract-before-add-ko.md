---
title: Subtract Before You Add
impact: MEDIUM
impactDescription: building on dead code and pass-through layers ties new code to dependencies nobody needs, and every later change must carry them
tags: dependency, dead-code, refactor
---

## Subtract Before You Add

모듈, 파라미터, 레이어를 더하기 전에 이번 변경으로 불필요해진 export, 역할이 없어진 래퍼, 타입이 보장하는 내용을 반복하는 검사, 쓰이지 않는 참조를 지운다. 그 위에 새 코드를 쌓으면 이후 변경도 그 의존성을 떠안게 된다.

순서가 중요하다. 먼저 빼면 바꾸려는 그래프가 작아지므로, 추가가 실제 의존성에만 얹힌다. 빼기는 그 자체로 리뷰하기도 쉽고, 추가를 작게 유지해 준다.

의존성이 사라지면 기존 파사드가 현재 호출자에게 어떤 역할을 하는지 확인한다. 파사드가 호출만 전달하고 프로젝트가 직접 접근을 허용한다면 내부 호출자를 대체 모듈의 공개 API로 옮기고 파사드와 사용하지 않는 import 및 설정을 제거한다. 여전히 사용 중인 계약을 변환하거나 호출자가 직접 접근할 수 없는 의존성을 격리하는 파사드는 유지한다. 외부 호환이 필요하면 [Migrate Every Caller, Then Delete the Old API](dependency-migrate-then-delete.md) 기준을 따른다.

**Incorrect:**

```ts
// The old adapter has one caller left, and the new feature is wired through it.
export function legacyFetchUser(id: string) {
  return userClient.get(id) // pass-through, adds nothing
}

export async function loadProfile(id: string) {
  const user = await legacyFetchUser(id) // new code now depends on the dead layer
  return { ...user, badges: await badgeClient.list(id) }
}
```

**Correct:**

```ts
// Step 1, its own change: delete the pass-through and point its caller at the client.
// Step 2: add the feature against the real dependency.
export async function loadProfile(id: string) {
  const [user, badges] = await Promise.all([userClient.get(id), badgeClient.list(id)])
  return { ...user, badges }
}
```

Reference: [AI-friendly ownership](../references/ai-ownership.md)
