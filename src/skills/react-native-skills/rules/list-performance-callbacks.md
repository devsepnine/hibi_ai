---
title: Hoist callbacks to the root of lists
impact: MEDIUM
impactDescription: Fewer re-renders and faster lists
tags: list-performance, callbacks
---

## List performance callbacks

**Impact: MEDIUM, Fewer re-renders and faster lists**

Pass the same selection handler to each row. When the parent supplies a stable handler, forward it directly. Each row passes its own identifier when pressed.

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
