# Zustand Store Acceptance Criteria, TypeScript, v5

**Library**: Zustand v5+
**Purpose**: Validate generated Zustand code against current v5 best
practices. Includes a Migration section for changes from v4.

---

## 1. Import Patterns

### 1.1 ✅ CORRECT

Zustand v5 exports the same `useShallow` hook from `zustand/shallow` and `zustand/react/shallow`.

```typescript
import { create } from 'zustand';
import { useShallow } from 'zustand/shallow';
import {
  devtools,
  persist,
  createJSONStorage,
  subscribeWithSelector,
} from 'zustand/middleware';
```

### 1.2 ❌ INCORRECT

```typescript
// Default import removed in v5
import create from 'zustand';

// `shallow` as selector equality arg removed from v5 `create`
// See the equality-function alternative below.
import { shallow } from 'zustand/shallow';
const pair = useStore((state) => [state.a, state.b], shallow);
```

---

## 2. Store Creation

### 2.1 ✅ CORRECT: Plain store, no middleware needed

```typescript
import { create } from 'zustand';

interface MyStore {
  count: number;
  increment: () => void;
}

export const useMyStore = create<MyStore>()((set) => ({
  count: 0,
  increment: () => set((s) => ({ count: s.count + 1 })),
}));
```

`subscribeWithSelector` is **not required**. Add it only when the store is
subscribed to from outside React, see §5.

### 2.2 ✅ CORRECT: With `get()`

```typescript
import { create } from 'zustand';

interface CounterWithDouble {
  count: number;
  increment: () => void;
  double: () => void;
}

export const useMyStore = create<CounterWithDouble>()((set, get) => ({
  count: 0,
  increment: () => set((s) => ({ count: s.count + 1 })),
  double: () => set({ count: get().count * 2 }),
}));
```

### 2.3 ✅ CORRECT: Generic syntax with middleware

Note the **double parentheses** in `create<T>()(middleware(...))`. The empty
pair enables type inference through middleware.

```typescript
export const useMyStore = create<MyStore>()(
  devtools((set) => ({
    count: 0,
    increment: () => set((s) => ({ count: s.count + 1 }), false, 'counter/increment'),
  })),
);
```

### 2.4 ❌ INCORRECT: Missing `()` on generic with middleware

```typescript
// Generic inference breaks — always use create<T>()(...) shape
export const useMyStore = create<MyStore>(
  devtools((set) => ({ /* ... */ })),
);
```

---

## 3. State and Actions Separation

### 3.1 ✅ CORRECT

```typescript
interface Project { id: string; name: string }

export interface ProjectState {
  projects: Project[];
  selectedId: string | null;
}

export interface ProjectActions {
  addProject: (project: Project) => void;
  selectProject: (id: string) => void;
  reset: () => void;
}

export type ProjectStore = ProjectState & ProjectActions;

const initialState: ProjectState = {
  projects: [],
  selectedId: null,
};

export const useProjectStore = create<ProjectStore>()((set) => ({
  ...initialState,
  addProject: (project) =>
    set((s) => ({ projects: [...s.projects, { id: project.id, name: project.name }] })),
  selectProject: (selectedId) => set({ selectedId }),
  reset: () => set(initialState),
}));
```

---

## 4. Selector Patterns

### 4.1 ✅ CORRECT: Single-field selectors

Individual selectors are the safest form, so no wrapper is needed.

```typescript
const count = useMyStore((s) => s.count);
const increment = useMyStore((s) => s.increment);
```

### 4.2 ✅ CORRECT: `useShallow` for arrays, tuples, objects

For unchanged state, repeated selector reads must return a stable snapshot. Use `useShallow` when the selected top-level values compare equal. If a member is a newly mapped array or object on every read, select its stable inputs and derive it in the component.

```typescript
import { useShallow } from 'zustand/shallow';

function useLoadStatus() {
  return useMyStore(useShallow((s) => ({ count: s.count, isLoading: s.isLoading })));
}

function useCounter() {
  return useMyStore(useShallow((s) => [s.count, s.increment] as const));
}
```

### 4.3 ❌ INCORRECT: Unwrapped multi-field selector

```typescript
// Causes infinite re-render in v5
const { count, isLoading } = useMyStore((s) => ({
  count: s.count,
  isLoading: s.isLoading,
}));
```

### 4.4 ❌ INCORRECT: Destructuring the whole store

```typescript
// Re-renders on any state change
const { count, isLoading } = useMyStore();
```

### 4.5 Alternative: `createWithEqualityFn`

The `zustand/traditional` entry point requires the optional peer `use-sync-external-store`. Add that dependency when choosing this API.

```typescript
import { createWithEqualityFn } from 'zustand/traditional';
import { shallow } from 'zustand/shallow';

const useStore = createWithEqualityFn(() => ({ count: 0, text: '' }));

// v4-style selector still works
function useSummary() {
  return useStore((s) => ({ count: s.count, text: s.text }), shallow);
}
```

New code should prefer `useShallow`.

---

## 5. Subscribe Outside React, `subscribeWithSelector`

Include `subscribeWithSelector` only when subscribing outside React
for event bridges, logging, URL sync, or analytics. Skip it otherwise.

### 5.1 ✅ CORRECT

```typescript
import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';

export const useMyStore = create<MyStore>()(
  subscribeWithSelector((set) => ({ /* ... */ })),
);

const unsubscribe = useMyStore.subscribe(
  (s) => s.selectedId,
  (selectedId, prev) => console.log('selected:', prev, '->', selectedId),
  { fireImmediately: true, equalityFn: Object.is },
);
```

---

## 6. Persist Middleware

### 6.1 ✅ CORRECT: With partialize

```typescript
import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';

export const useSettingsStore = create<SettingsStore>()(
  persist(
    (set) => ({
      theme: 'dark',
      tempToken: null, // transient, don't persist
      setTheme: (theme) => set({ theme }),
    }),
    {
      name: 'settings-storage',
      storage: createJSONStorage(() => localStorage),
      partialize: (s) => ({ theme: s.theme }), // persist only `theme`
    },
  ),
);
```

### 6.2 Versioning & migration

```typescript
persist(
  (set) => ({ /* ... */ }),
  {
    name: 'settings-storage',
    version: 2,
    migrate: (persisted: any, fromVersion) => {
      if (fromVersion < 2 && persisted?.theme == null && typeof persisted?.color === 'string') {
        const { color, ...settings } = persisted;
        return { ...settings, theme: color };
      }
      return persisted;
    },
  },
);
```

---

## 7. Devtools Middleware

### 7.1 ✅ CORRECT

```typescript
import { create } from 'zustand';
import { devtools } from 'zustand/middleware';

export const useMyStore = create<MyStore>()(
  devtools(
    (set) => ({
      count: 0,
      increment: () =>
        set((s) => ({ count: s.count + 1 }), false, 'MyStore/increment'),
    }),
    { name: 'MyStore' },
  ),
);
```

Name every `set()` call. The third argument shows up in Redux DevTools.

### 7.2 Compose order, common chain

```typescript
// devtools wraps persist wraps the state creator
create<MyStore>()(devtools(persist((set) => ({ /* ... */ }), { name: '...' })));
```

---

## 8. Immer Middleware

Install the optional peer `immer` when using `zustand/middleware/immer`.

### 8.1 ✅ CORRECT

Store a new todo containing the scalar fields the store owns. If the model gains mutable nested data, snapshot those fields as well before inserting them into an Immer draft.

```typescript
import { create } from 'zustand';
import { immer } from 'zustand/middleware/immer';

type Todo = { id: string; text: string; completed: boolean };
type TodoStore = {
  todos: Todo[];
  addTodo: (todo: Todo) => void;
  toggleTodo: (id: string) => void;
};

export const useTodoStore = create<TodoStore>()(
  immer((set) => ({
    todos: [],
    addTodo: (todo) =>
      set((s) => {
        s.todos.push({ id: todo.id, text: todo.text, completed: todo.completed });
      }),
    toggleTodo: (id) =>
      set((s) => {
        const todo = s.todos.find((t) => t.id === id);
        if (todo) todo.completed = !todo.completed;
      }),
  })),
);
```

---

## 9. Async Actions

### 9.1 ✅ CORRECT

```typescript
export const useDataStore = create<DataStore>()((set, get) => ({
  data: null,
  load: { status: 'idle' },

  fetchData: async (id: string) => {
    const request = { status: 'loading' } as const;
    set({ load: request });
    try {
      const data = await api.getData(id);
      if (get().load !== request) return;
      set({ data, load: { status: 'idle' } });
    } catch (err) {
      if (get().load !== request) return;
      set({
        load: { status: 'failed', error: err instanceof Error ? err.message : 'Request failed' },
      });
    }
  },
}));
```

Keep the error message on the failed variant. Replace the whole request state with the loading variant on retry.

---

## 10. Slices Pattern

Use `StateCreator<Full, Mutators, UnusedMutators, Slice>` for modular stores.
See [slices-pattern.md](./slices-pattern.md) for the full guide.

### 10.1 ✅ CORRECT

```typescript
import { create, type StateCreator } from 'zustand';

interface UISlice {
  isSidebarOpen: boolean;
  toggleSidebar: () => void;
}

interface Item { id: string }

interface DataSlice {
  items: Item[];
  addItem: (item: Item) => void;
}

type AppStore = UISlice & DataSlice;

const createUISlice: StateCreator<AppStore, [], [], UISlice> = (set) => ({
  isSidebarOpen: true,
  toggleSidebar: () => set((s) => ({ isSidebarOpen: !s.isSidebarOpen })),
});

const createDataSlice: StateCreator<AppStore, [], [], DataSlice> = (set) => ({
  items: [],
  addItem: (item) => set((s) => ({ items: [...s.items, { id: item.id }] })),
});

export const useAppStore = create<AppStore>()((...a) => ({
  ...createUISlice(...a),
  ...createDataSlice(...a),
}));
```

### 10.2 ❌ INCORRECT: Old `SetState<T>` signature

```typescript
// Outdated — use StateCreator<Full, [], [], Slice> instead
const createUISlice = (set: SetState<AppStore>): UISlice => ({ /* ... */ });
```

---

## 11. Testing Patterns

### 11.1 ✅ CORRECT: Reset between tests via `getInitialState()`

```typescript
beforeEach(() => {
  // Restore the snapshot captured by this store.
  useMyStore.setState(useMyStore.getInitialState(), true);
});

test('increment advances count', () => {
  useMyStore.getState().increment();
  expect(useMyStore.getState().count).toBe(1);
});
```

### 11.2 ✅ CORRECT: Global reset registry, e.g., on logout

```typescript
import { create, type StoreApi } from 'zustand';

const storeResetFns = new Set<() => void>();

function registerForReset<T>(store: StoreApi<T>) {
  storeResetFns.add(() => store.setState(store.getInitialState(), true));
}

export function resetAllStores() {
  storeResetFns.forEach((reset) => reset());
}

export const useCount = create(() => ({ count: 0 }));
export const useSettings = create<{ enabled: boolean }>()(() => ({ enabled: true }));
registerForReset(useCount);
registerForReset(useSettings);
```

---

## 12. Migration: v4 → v5

| v4 | v5 | Notes |
|----|----|-------|
| `useStore(selector, shallow)` | `useShallow((s) => ...)` hook | Preferred |
| `useStore(selector, shallow)` | `createWithEqualityFn` + `shallow` | Requires `use-sync-external-store` |
| Manual `initialState` capture | `store.getInitialState()` | Also available in v4.5.7 |
| Fresh container with stable members | `useShallow` | Select stable inputs first when members are newly allocated |

```typescript
import { useMemo } from 'react';

function useRows() {
  const items = useMyStore((s) => s.items);
  return useMemo(() => items.map((item) => ({ item })), [items]);
}
```

---

## 13. Anti-Patterns Summary

```typescript
// ❌ Default import (removed in v5)
import create from 'zustand';

// ❌ Whole-store destructure — re-renders on every state change
const { count, items } = useStore();

// ❌ Unwrapped multi-field selector — infinite loop in v5
const data = useStore((s) => ({ count: s.count }));

// ❌ Unwrapped tuple selector — infinite loop in v5
const [a, b] = useStore((s) => [s.a, s.b]);

// ❌ Mutating without immer
set((s) => { s.items.push(item); return s; });

// ❌ Old SetState<T> slice signature
const createSlice = (set: SetState<Store>): Slice => ({ /* ... */ });

// ❌ Missing double parentheses with middleware
create<Store>(devtools(/* ... */)); // should be create<Store>()(devtools(/* ... */))
```
