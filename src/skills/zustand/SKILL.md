---
name: zustand
description: "Zustand v5: state/action split, useShallow selectors, subscribeWithSelector, devtools/persist, slices, v4 migration, infinite-loop fixes. Use when managing React state. 주스탄드, 전역 상태 관리, useShallow."
---

# Zustand Store, v5

Create Zustand stores following v5 best practices with TypeScript types,
appropriate middleware, and selector patterns that avoid common pitfalls
such as infinite re-renders, zombie children, and stale closures.

Assumes **Zustand v5+**. For v4 migration pointers, see
[references/acceptance-criteria.md](references/acceptance-criteria.md).

## Quick Start

Copy the template from [assets/template.md](assets/template.md) and replace:
- `{{StoreName}}` → PascalCase store name, e.g., `Project`
- `{{description}}` → one-line JSDoc description

Connect the template’s `fetchItems` to the project API. The store takes its own snapshot of each input through `parseItem`. When the item gains fields, extend the type and parser together, including any nested values that callers can mutate.

## State / Actions Separation

Split the store type into **state**, the data, and **actions**, the mutators. This
keeps intent obvious, makes `Pick<>` for selectors trivial, and surfaces
action-only selectors, which never re-render.

```typescript
interface Item { id: string }

export interface MyState {
  items: Item[];
  selectedId: string | null;
  load: { status: 'idle' } | { status: 'loading' } | { status: 'failed'; error: string };
}

export interface MyActions {
  addItem: (item: Item) => void;
  removeItem: (id: string) => void;
  loadItems: () => Promise<void>;
  reset: () => void;
}

export type MyStore = MyState & MyActions;
```

## Selecting: `useShallow` for objects/arrays

For unchanged state, repeated selector reads must return a stable snapshot. Use `useShallow` when the selected top-level values compare equal. If a member is a newly mapped array or object on every read, select its stable inputs and derive it in the component.

```typescript
import { useShallow } from 'zustand/shallow';

function useItemActions() {
  return useMyStore(useShallow((s) => [s.items, s.addItem] as const));
}
```

```typescript
import { useMemo } from 'react';

function useRows() {
  const items = useMyStore((s) => s.items);
  return useMemo(() => items.map((item) => ({ item })), [items]);
}
```

To keep an existing equality-function API, use `createWithEqualityFn`. The `zustand/traditional` entry point requires the optional peer `use-sync-external-store`. Add that dependency when choosing this API.

## `subscribeWithSelector`: outside-React only

The `subscribeWithSelector` middleware adds a selector+equality argument to
`.subscribe()`. Include it **only** when the store needs to be subscribed to
outside React, such as event bridges, logging, and URL sync. For rendering, pass the selector to the bound store hook.

```typescript
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';

export const useMyStore = create<MyStore>()(
  subscribeWithSelector((set, get) => ({
    /* state + actions */
  })),
);

// Subscribe to a single slice outside React
const unsub = useMyStore.subscribe(
  (s) => s.selectedId,
  (id) => console.log('selected changed:', id),
);
```

If the store is only consumed inside React, drop the middleware for less
surface area.

## Devtools + Persist

Compose middleware inside `create<T>()(...)`. Order matters: outer wrapper
sees final state. Common chain: `devtools(persist(...))`.

```typescript
import { create } from 'zustand';
import { devtools, persist, createJSONStorage } from 'zustand/middleware';

export const useMyStore = create<MyStore>()(
  devtools(
    persist(
      (set, get) => ({ /* state + actions */ }),
      {
        name: 'my-store',
        storage: createJSONStorage(() => localStorage),
        partialize: (s) => ({ selectedId: s.selectedId }), // only persist picks
      },
    ),
    { name: 'MyStore' }, // devtools instance name
  ),
);
```

Guidelines:
- Name every `set()` for devtools tracing: `set(partial, false, 'action/name')`
- Use `partialize` to exclude transient state such as loading and error from storage
- Prefer `localStorage` for user prefs, `sessionStorage` for tab-scoped state

## Initial state + reset

Extract `initialState` once so `reset()` and `store.getInitialState()`
stay in sync.

```typescript
const initialState: MyState = {
  items: [], selectedId: null, load: { status: 'idle' },
};

// inside the store:
reset: () => set(initialState),

// Restore the initial snapshot, including actions.
useMyStore.setState(useMyStore.getInitialState(), true);
```

## Slices pattern, larger stores

When a store grows past ~5 actions or spans multiple domains, split into
typed slices and compose. Each slice is a `StateCreator` parameterized by
the final store shape so cross-slice `get()` works.

Short version:
```typescript
import { create, type StateCreator } from 'zustand';

type Bear = { bears: number; addBear: () => void };
type Fish = { fishes: number; addFish: () => void };

const createBearSlice: StateCreator<Bear & Fish, [], [], Bear> = (set) => ({
  bears: 0,
  addBear: () => set((s) => ({ bears: s.bears + 1 })),
});
const createFishSlice: StateCreator<Bear & Fish, [], [], Fish> = (set) => ({
  fishes: 0,
  addFish: () => set((s) => ({ fishes: s.fishes + 1 })),
});

export const useJungleStore = create<Bear & Fish>()((...a) => ({
  ...createBearSlice(...a),
  ...createFishSlice(...a),
}));
```

Full guide + devtools integration + cross-slice patterns:
[references/slices-pattern.md](references/slices-pattern.md).

## Testing

- Reset the store between tests: `useMyStore.setState(useMyStore.getInitialState(), true)`
- For async actions, assert on `store.getState()` after `await`
- Mock fetch/IO at the boundary, not the store
- For multi-store test suites, adopt the global-reset wrapper, see the slices guide

## Integration Steps

1. Use the requested store path. When none is specified, locate the consuming app’s source root and place the store alongside its existing stores or in the feature that owns it.
2. Follow neighboring stores’ import convention. If they use a shared index, export the new store there.
3. Place store tests where the consuming app discovers tests, following its naming convention.
4. If the store needs devtools, confirm Redux DevTools extension is installed
