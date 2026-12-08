---
title: Hoist callbacks to the root of lists
impact: MEDIUM
impactDescription: Fewer re-renders and faster lists
tags: list-performance, callbacks
---

## List performance callbacks

**Impact: MEDIUM, Fewer re-renders and faster lists**

각 행에 같은 선택 콜백을 전달한다. 부모가 참조가 안정적인 콜백을 제공하면 그대로 전달한다. 행을 누를 때 해당 행이 자신의 식별자를 넘긴다.

**Incorrect, creates a new callback on each render:**

```tsx
function ItemList({ items, handlePress }: { items: RowData[]; handlePress: (id: string) => void }) {
  return (
    <LegendList
      data={items}
      keyExtractor={item => item.id}
      renderItem={({ item }) => (
        <Item item={item} onPress={() => handlePress(item.id)} />
      )}
    />
  )
}
```

**Correct, a single function instance passed to each item:**

```tsx
type RowData = { id: string; label: string }
type RowProps = { item: RowData; onSelect: (id: string) => void }

const Item = memo(function Item({ item, onSelect }: RowProps) {
  return <Button title={item.label} onPress={() => onSelect(item.id)} />
})

function ItemList({ items, onSelect }: { items: RowData[]; onSelect: RowProps['onSelect'] }) {
  return (
    <LegendList
      data={items}
      keyExtractor={item => item.id}
      renderItem={({ item }) => <Item item={item} onSelect={onSelect} />}
    />
  )
}
```
