---
name: zustand
description: "Zustand v5: state/action split, useShallow selectors, subscribeWithSelector, devtools/persist, slices, v4 migration, infinite-loop fixes. Use when managing React state. 주스탄드, 전역 상태 관리, useShallow."
---

# Zustand Store, v5

TypeScript 타입, 적절한 미들웨어, 흔한 함정인 infinite re-render, zombie children, stale closure를 피하는 selector 패턴과 함께 v5 베스트 프랙티스를 따라 Zustand store를 작성한다.

**Zustand v5+**를 가정한다. v4 마이그레이션 포인터는 [references/acceptance-criteria.md](references/acceptance-criteria.md) 참고.

## Quick Start

[assets/template.md](assets/template.md)에서 템플릿을 복사하고 다음을 치환:
- `{{StoreName}}` → PascalCase store 이름, 예: `Project`
- `{{description}}` → 한 줄 JSDoc description

템플릿의 `fetchItems`를 프로젝트 API에 연결한다. `parseItem`은 호출자의 입력에서 스토어가 소유하는 값을 만든다. 도메인 필드가 늘면 타입과 파서를 함께 갱신하고, 스토어 밖에서 변경할 수 있는 중첩 값도 파싱한다.

## State / Actions 분리

store 타입을 **state**인 데이터와 **actions**인 mutator로 분리한다. 이렇게 하면 의도가 명확해지고, selector를 위한 `Pick<>`이 쉬워지며, 절대 re-render하지 않는 action-only selector가 드러난다.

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

## 선택: 객체/배열에는 `useShallow`

상태가 그대로면 selector를 여러 번 읽어도 같은 스냅샷을 반환해야 한다. 최상위 값들이 얕은 비교에서 같을 때는 `useShallow`를 쓴다. 매번 새 배열이나 객체를 만드는 멤버가 있다면 안정적인 원본을 선택하고 컴포넌트에서 결과를 계산한다.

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

기존 equality 함수 API를 유지하려면 `createWithEqualityFn`을 사용한다. `zustand/traditional`을 사용하는 경우 선택적 피어 의존성 `use-sync-external-store`가 필요하다.

## `subscribeWithSelector`: outside-React 전용

`subscribeWithSelector` 미들웨어는 `.subscribe()`에 selector + equality 인자를 추가한다. 이벤트 브릿지, 로깅, URL 동기화처럼 React 바깥에서 store를 subscribe해야 할 때 **만** 포함시킨다. 렌더링할 때는 store hook에 selector를 전달한다.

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

store가 React 안에서만 소비된다면 표면적을 줄이기 위해 미들웨어를 빼라.

## Devtools + Persist

`create<T>()(...)` 안에서 미들웨어를 합성한다. 순서가 중요하다: 바깥 wrapper가 최종 state를 본다. 흔한 체인: `devtools(persist(...))`.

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

가이드라인:
- devtools 트레이싱을 위해 모든 `set()`에 이름을 붙여라: `set(partial, false, 'action/name')`
- loading, error 같은 transient state를 storage에서 제외하려면 `partialize`를 사용한다
- 사용자 prefs는 `localStorage`, tab 범위 state는 `sessionStorage`를 선호한다

## 초기 state + reset

`reset()`과 `store.getInitialState()`가 동기화 상태로 유지되도록 `initialState`를 한 번만 추출한다.

```typescript
const initialState: MyState = {
  items: [], selectedId: null, load: { status: 'idle' },
};

// inside the store:
reset: () => set(initialState),

// Restore the initial snapshot, including actions.
useMyStore.setState(useMyStore.getInitialState(), true);
```

## Slices 패턴, 큰 store

store가 ~5개 action을 넘거나 여러 도메인에 걸치면, typed slice로 분할해 합성한다. 각 slice는 cross-slice `get()`이 동작하도록 최종 store shape으로 파라미터화된 `StateCreator`다.

짧은 버전:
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

전체 가이드 + devtools 통합 + cross-slice 패턴: [references/slices-pattern.md](references/slices-pattern.md).

## 테스트

- 테스트 사이에 store reset: `useMyStore.setState(useMyStore.getInitialState(), true)`
- async action은 `await` 후 `store.getState()`로 assert
- fetch/IO는 boundary에서 mock; store에서 mock하지 않는다
- 다중 store 테스트 스위트는 global-reset wrapper를 도입한다. slices 가이드 참고

## 통합 단계

1. 요청에 스토어 경로가 있으면 그 위치를 사용한다. 경로가 없으면 스토어를 사용할 앱의 소스 루트를 확인하고 기존 스토어 옆이나 해당 기능 디렉터리에 둔다.
2. 이웃 스토어의 import 방식을 따른다. 공용 index를 사용하면 그 파일에서 새 스토어를 export한다.
3. 앱의 테스트 러너가 찾는 위치와 이름으로 스토어 테스트를 추가한다.
4. store에 devtools가 필요하면 Redux DevTools 익스텐션이 설치돼 있는지 확인
