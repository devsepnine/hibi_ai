# Zustand Store Acceptance Criteria, TypeScript, v5

**Library**: Zustand v5+
**Purpose**: 생성된 Zustand 코드를 현재 v5 모범 사례와 대조하여 검증한다. v4에서의 변경 사항에 대한 Migration 섹션을 포함한다.

---

## 1. Import Patterns

### 1.1 ✅ CORRECT

Zustand v5는 `zustand/shallow`와 `zustand/react/shallow`에서 같은 `useShallow` 훅을 내보낸다.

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

`subscribeWithSelector`는 **필수가 아니다**. store가 React 외부에서 subscribe될 때만 추가한다. §5 참조.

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

`create<T>()(middleware(...))`의 **double parentheses**에 주의한다. 빈 쌍이 middleware를 통한 type inference를 가능하게 한다.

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

개별 selector가 가장 안전한 형태이므로 wrapper가 필요 없다.

```typescript
const count = useMyStore((s) => s.count);
const increment = useMyStore((s) => s.increment);
```

### 4.2 ✅ CORRECT: `useShallow` for arrays, tuples, objects

상태가 그대로면 selector를 여러 번 읽어도 같은 스냅샷을 반환해야 한다. 최상위 값들이 얕은 비교에서 같을 때는 `useShallow`를 쓴다. 매번 새 배열이나 객체를 만드는 멤버가 있다면 안정적인 원본을 선택하고 컴포넌트에서 결과를 계산한다.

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

`zustand/traditional`을 사용하는 경우 선택적 피어 의존성 `use-sync-external-store`가 필요하다.

```typescript
import { createWithEqualityFn } from 'zustand/traditional';
import { shallow } from 'zustand/shallow';

const useStore = createWithEqualityFn(() => ({ count: 0, text: '' }));

// v4-style selector still works
function useSummary() {
  return useStore((s) => ({ count: s.count, text: s.text }), shallow);
}
```

새 코드는 `useShallow`를 선호해야 한다.

---

## 5. Subscribe Outside React, `subscribeWithSelector`

React 외부에서 subscribe할 때만 `subscribeWithSelector`를 포함한다. 대상은 event bridge, 로깅, URL sync, 분석이다. 그렇지 않으면 건너뛴다.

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

모든 `set()` 호출에 이름을 준다. 세 번째 인자가 Redux DevTools에 표시된다.

### 7.2 Compose order, common chain

```typescript
// devtools wraps persist wraps the state creator
create<MyStore>()(devtools(persist((set) => ({ /* ... */ }), { name: '...' })));
```

---

## 8. Immer Middleware

`zustand/middleware/immer`를 선택한 경우 선택적 피어 의존성 `immer`를 설치한다.

### 8.1 ✅ CORRECT

스토어가 소유할 스칼라 필드로 새 todo를 만들어 저장한다. 모델에 변경 가능한 중첩 데이터가 생기면 해당 필드도 복사한 뒤 Immer draft에 넣는다.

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

실패 상태에만 오류 메시지를 둔다. 재시도할 때는 상태 전체를 `loading`으로 교체한다.

---

## 10. Slices Pattern

모듈식 store에 `StateCreator<Full, Mutators, UnusedMutators, Slice>`를 사용한다. 전체 가이드는 [slices-pattern.md](./slices-pattern.md) 참조.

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
| `useStore(selector, shallow)` | `useShallow((s) => ...)` hook | 권장 |
| `useStore(selector, shallow)` | `createWithEqualityFn` + `shallow` | `use-sync-external-store` 필요 |
| 수동 `initialState` 캡처 | `store.getInitialState()` | v4.5.7에서도 제공 |
| 새 컨테이너에 안정적인 멤버가 담긴 경우 | `useShallow` | 멤버까지 새로 만든다면 안정적인 입력을 먼저 선택 |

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
