---
title: Use useOptimistic for Responsive Mutations
impact: MEDIUM
impactDescription: shows pending changes while a save is in progress
tags: react19, actions, useOptimistic, mutations, perceived-performance
---

## Use useOptimistic for Responsive Mutations

React 19의 `useOptimistic`은 Action이 진행되는 동안 잠정 값을 표시하고, 완료되면 부모가 넘긴 확정 값으로 돌아간다. 저장 실패 후에도 목록을 표시하려면 Action에서 오류를 처리한다.

`<form action={...}>` 또는 `startTransition` 같은 Action과 함께 사용하면, hook이 pending 경계를 추적하고 커밋된 서버 상태와 자동으로 화해, 즉 reconcile한다.

### Incorrect: manual optimistic-then-rollback

```tsx
const [items, setItems] = useState(initial)

async function addItem(name: string) {
  const temp = { id: Math.random(), name, pending: true }
  setItems((prev) => [...prev, temp])
  try {
    const saved = await createItem(name)
    setItems((prev) => prev.map((it) => (it.id === temp.id ? saved : it)))
  } catch (err) {
    setItems((prev) => prev.filter((it) => it.id !== temp.id))
    showToast(err instanceof Error ? err.message : 'Could not add item')
  }
}
```

문제점: 커스텀 롤백 로직, 더블 서밋 시 고아 "pending" 항목이 남기 쉬움, 에러를 놓치면 상태가 서버와 어긋남.

### Correct: useOptimistic inside an Action

```tsx
import { useOptimistic, useState } from 'react'

function ItemList({ items }: { items: Item[] }) {
  const [draft, setDraft] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [optimisticItems, addOptimistic] = useOptimistic(
    items,
    (state, pending: Item) => [...state, { ...pending, pending: true }],
  )

  async function addAction(formData: FormData) {
    const submitted = formData.get('name')
    if (typeof submitted !== 'string' || !submitted.trim()) {
      setError('Enter an item name.')
      return
    }
    const name = submitted.trim()
    setError(null)
    addOptimistic({ id: crypto.randomUUID(), name })
    try {
      await createItem(name)
      setDraft(current => current === submitted ? '' : current)
    } catch {
      setError('Could not save the item. Try again.')
    }
  }

  return (
    <form action={addAction}>
      <input name="name" value={draft} onChange={event => setDraft(event.target.value)} />
      <button type="submit">Add</button>
      {error && <p role="alert">{error}</p>}
      <ul>
        {optimisticItems.map((it) => (
          <li key={it.id} style={{ opacity: it.pending ? 0.5 : 1 }}>
            {it.name}
          </li>
        ))}
      </ul>
    </form>
  )
}
```

저장에 실패하면 Action이 오류를 표시하고 완료된다. 잠정 항목은 사라지고 기존 목록과 입력값은 유지되어 같은 이름으로 재시도할 수 있다. 저장에 성공하면 부모가 갱신한 `items`를 넘겨야 추가 항목이 계속 보인다.

### Guidelines

- 낙관적 업데이트 함수는 반드시 **순수 함수**여야 한다. I/O와 부수효과가 없어야 한다. 화해 시마다 재실행된다.
- 낙관적인 상태는 시각적으로 구분해 보여준다. 예를 들어 흐림, 스피너, disabled를 쓴다. 사용자가 아직 확정되지 않은 상태임을 알 수 있도록.
- 삭제/수정의 경우 이전 항목을 어딘가에 보관해 두어 낙관적 reducer가 새 리스트를 계산할 수 있게 한다. 숨겨진 local state에 의존하지 않는다.
- 같은 데이터를 미러링하는 형제 `useState`와 `useOptimistic`을 함께 쓰지 않는다. 단일 진실 공급원을 선택한다.

Reference: [`useOptimistic`](https://react.dev/reference/react/useOptimistic)
