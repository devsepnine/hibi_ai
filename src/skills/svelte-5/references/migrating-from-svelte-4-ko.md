# Migrating from Svelte 4 to Svelte 5

이 지침은 컴포넌트를 마이그레이션할 때 사용한다. Svelte 5는 legacy와 runes 컴포넌트를 함께 지원한다. 일반 유지보수에서는 대상 컴포넌트의 기존 모드를 유지한다.

## Quick reference

export한 prop마다 호출자가 `bind:`를 쓰는지 확인한다. 단방향 입력은 일반 prop으로 받는다. 기존 `bind:count`를 유지하려면 props 구조 분해 시 `count = $bindable(0)`으로 선언한다. 이 기본값을 유지할 때는 부모의 바인딩 값도 초기화한다.

| v4 | v5 |
|----|----|
| `export let name`, 단방향 | `let { name } = $props()` |
| `export let count = 0`, `bind:count` | `let { count = $bindable(0) } = $props()` |
| `export let count = 0`, 단방향 | `let { count = 0 } = $props()` |
| `let x = 0`<br>`$: y = x * 2` | `let x = $state(0)`<br>`const y = $derived(x * 2)` |
| `$: if (x > 10) warn()` | 브라우저 전용 경고에는 `$effect`를 사용한다. SSR에서도 필요한 경고는 서버 실행 경로에 유지한다. |
| `$: { /* multi-line */ }` | 계산에는 `$derived.by`를 쓴다. 부수 효과는 필요한 실행 환경을 먼저 확인한다. |
| `on:click={fn}` | `onclick={fn}` |
| `on:click\|preventDefault={fn}` | `onclick={(e) => { e.preventDefault(); fn(e) }}` |
| `createEventDispatcher(); dispatch('save', x)` | `onsave: (x) => void` callback prop |
| `<slot />` | `{@render children?.()}` + `children?: Snippet` prop |
| `<slot name="header" />` | `{@render header?.()}` + `header?: Snippet` prop |
| `<slot {item} />` inside `{#each}` | argumented snippet 전달: `row: Snippet<[Item]>` |
| `<svelte:component this={Comp} />` | `<Comp />`, component는 값 |
| `writable(0)` in `.ts` | `let v = $state(0)` in `.svelte.ts` |
| `$store` auto-subscribe | `store.value`, runed store 사용 시 |
| `bind:this={el}` | 동일, 변경 없음 |
| `<svelte:self />` | 동일, 변경 없음 |

## Props

### v4

```svelte
<script>
  export let title
  export let count = 0
</script>
```

### v5

이 예제에서 호출자는 `count`를 양방향으로 바인딩하고 `title`을 단방향으로 전달한다.

```svelte
<script lang="ts">
  type Props = { title: string; count?: number }
  let { title, count = $bindable(0) }: Props = $props()
</script>
```

주의 사항:

- TypeScript 타입은 JSDoc이 아닌 destructure annotation에 들어간다.
- 기본값은 일반 JS destructure 기본값이다.
- props는 **기본적으로 reactive**이다. read는 track되며 `$:`가 필요 없다.

### Forwarding props

v4:
```svelte
<input {...$$restProps} />
```

v5:
```svelte
<script lang="ts">
  let { onclick, ...rest } = $props()
</script>
<input {...rest} onclick={onclick} />
```

## Reactive declarations: `$:`

v4의 `$:`는 두 가지를 했고 runes는 이를 분리한다:

- **계산된 값** → `$derived`
- **브라우저 부수 효과** → `$effect`

### v4, mixed

```svelte
<script>
  let count = 0
  $: doubled = count * 2                           // computation
  $: if (typeof window !== 'undefined') console.log('count changed:', count)          // side effect
  $: if (count > 10) count = 0                     // side effect that writes
</script>
```

### v5, explicit

```svelte
<script>
  let count = $state(0)
  const doubled = $derived(count * 2)
  $effect(() => { console.log('count changed:', count) })

  function increment() {
    count = count >= 10 ? 0 : count + 1
  }
</script>
```

리셋으로 count가 0이 되면 조건은 거짓이 된다. 반면 실행할 때마다 로그 배열을 읽어 새 배열로 교체하는 효과는 계속 자신을 예약한다. 리셋과 로그 추가는 증가 핸들러에서 처리한다.

## Events

v4는 `on:click` 같은 event directive를 modifier 단축형과 함께 사용했다. v5는 일반 attribute를 사용한다.

### v4

```svelte
<button on:click={handle} on:click|preventDefault={handle2}>Run</button>
```

### v5

```svelte
<button onclick={(e) => { handle(e); e.preventDefault(); handle2(e) }}>Run</button>
```

Modifier인 `|preventDefault`, `|stopPropagation`, `|once`, `|capture`, `|self`, `|trusted`, `|nonpassive`, `|passive`는 `onclick` 같은 이벤트 속성에 붙일 수 없다. 핸들러에서 동작을 유지한다.

| v4 modifier | v5 equivalent |
|-------------|---------------|
| `preventDefault` | 대상 핸들러 직전에 `e.preventDefault()` 호출 |
| `stopPropagation` | `e.stopPropagation()` 호출 |
| `once` | 첫 호출 후 unsubscribe하도록 핸들러 wrap |
| `capture` | `onclickcapture` 같은 capture 이벤트 속성을 사용한다 |
| `self` | `e.target === e.currentTarget` 확인 |
| `trusted` | `e.isTrusted` 확인 |
| `passive` / `nonpassive` | 아래 버전별 방식으로 리스너를 등록하고 `passive` 옵션을 명시한다 |

Svelte 5.29 이상에서는 `{@attach listen}`이 요소를 attachment에 전달한다. 리스너를 해제하는 함수를 반환한다. 이전 Svelte 5 버전에서는 `use:listen` 액션을 쓰고 리스너를 해제하는 `destroy` 메서드를 가진 객체를 반환한다. 등록과 해제에는 같은 핸들러와 capture 설정을 쓴다.

## Event dispatchers → callback props

v4:
```svelte
<!-- Counter.svelte -->
<script lang="ts">
  import { createEventDispatcher } from 'svelte'
  const dispatch = createEventDispatcher<{ change: number }>()
  let n = 0
  function inc() { n++; dispatch('change', n) }
</script>
<button type="button" on:click={inc}>{n}</button>
```

```svelte
<script>
  import Counter from './Counter.svelte'
</script>
<Counter on:change={(e) => console.log(e.detail)} />
```

v5:
```svelte
<!-- Counter.svelte -->
<script lang="ts">
  let { onchange }: { onchange?: (n: number) => void } = $props()
  let n = $state(0)
  function inc() { n++; onchange?.(n) }
</script>
<button type="button" onclick={inc}>{n}</button>
```

```svelte
<script>
  import Counter from './Counter.svelte'
</script>
<Counter onchange={(n) => console.log(n)} />
```

자식이 callback을 직접 호출하며 `.detail`도 `CustomEvent`도 없다. 타입이 prop을 통해 자연스럽게 흐른다.

## Slots → snippets

### Default slot

v4:
```svelte
<!-- Card.svelte -->
<div class="card"><slot /></div>
```

```svelte
<script>
  import Card from './Card.svelte'
</script>
<Card>Hello</Card>
```

v5:
```svelte
<!-- Card.svelte -->
<script lang="ts">
  import type { Snippet } from 'svelte'
  let { children }: { children?: Snippet } = $props()
</script>
<div class="card">{@render children?.()}</div>
```

```svelte
<script>
  import Card from './Card.svelte'
</script>
<Card>Hello</Card>
```

### Slots with props

v4:
```svelte
<!-- List.svelte -->
<script>
  export let items
</script>
<ul>
  {#each items as item}
    <li><slot {item} /></li>
  {/each}
</ul>
```

```svelte
<script>
  import List from './List.svelte'
  const items = [{ url: '/docs', name: 'Docs' }]
</script>
<List {items} let:item>
  <a href={item.url}>{item.name}</a>
</List>
```

v5:
```svelte
<!-- List.svelte -->
<script lang="ts">
  import type { Snippet } from 'svelte'
  type Props<T> = { items: T[]; row: Snippet<[T]> }
  let { items, row }: Props<{ url: string; name: string }> = $props()
</script>
<ul>
  {#each items as item}
    <li>{@render row(item)}</li>
  {/each}
</ul>
```

```svelte
<script>
  import List from './List.svelte'
  const items = [{ url: '/docs', name: 'Docs' }]
</script>
<List {items}>
  {#snippet row(item)}
    <a href={item.url}>{item.name}</a>
  {/snippet}
</List>
```

Snippet은 first-class 값이므로 여러 개를 전달, prop으로 받기, 인자에 타입 부여가 가능하다. slot보다 강력하며 오래된 `let:` 문법은 사라졌다.

### Named slots

v4의 `<slot name="header" />` → 타입 `Snippet`인 named prop, `{@render header?.()}`로 렌더링. 부모는 component 태그 내부에 `{#snippet header()}...{/snippet}`을 작성한다.

## Stores

`svelte/store` API는 여전히 작동한다. 그러나 새 코드는 `.svelte.ts` 모듈의 runes를 선호해야 한다.

### v4

```ts
// cart.ts
import { writable, derived } from 'svelte/store'
type Item = { id: string; name: string; qty: number; unitPrice: number }
export const items = writable<Item[]>([])
export const total = derived(items, ($items) =>
  $items.reduce((n, it) => n + it.qty * it.unitPrice, 0),
)
```

```svelte
<script>
  import { items, total } from './cart'
</script>
<p>Total: {$total}</p>   <!-- $ prefix for auto-subscribe -->
```

### v5

SSR에서는 위 v4 모듈도 요청 간에 공유된다. [레이아웃 context 예제](../SKILL-ko.md)처럼 각 레이아웃에서 `createCart()`를 호출하고 자식에서 context로 읽는다.

이점:

- subscribe/unsubscribe 춤 없음.
- class와 object에서 작동, getter로 노출.
- TypeScript 타입이 `Writable<T>` wrapper 없이 흐른다.

점진적 마이그레이션을 위해 v4 store를 유지하면, `.svelte` 파일에서 여전히 `$` prefix로 자동 subscribe된다.

## Dynamic components

v4:
```svelte
<svelte:component this={Component} {...props} />
```

v5:
```svelte
<Component {...props} />
```

Component는 v5에서 평범한 값이다. 변수에 할당, prop으로 전달, `$derived`에서 선택. `<svelte:component>`는 legacy mode에서 여전히 컴파일되지만 불필요하다.

## Mixed mode

Svelte 5는 v4 스타일 파일을 runes-mode 파일과 함께 실행할 수 있다. 중요한 규칙:

- **한 파일에 섞지 마라.** 단일 component는 legacy 또는 runes 중 하나이다. `export let`도 있는 파일에서 `$state`를 사용하면 컴파일에 실패한다.
- **runes mode는 파일별 opt-in이다.** `$state`, `$props` 등 어떤 rune이든 작성하면 파일이 flip된다. 그렇지 않으면 컴파일러가 v4 의미를 유지한다.
- 드물게 heuristic이 실패하면 `<svelte:options runes={true} />` 또는 `<svelte:options runes={false} />`를 **명시적으로 설정**할 수 있다.

큰 앱의 권장 마이그레이션 경로:

1. 코드 변경 없이 Svelte 5로 업그레이드한다. legacy mode가 작동하게 한다.
2. 먼저 leaf component를 마이그레이션한다. 의존성이 가장 적다.
3. 다른 컴포넌트가 사용하는 store 계약을 유지한다.
4. 호출자가 준비된 뒤 레이아웃과 라우트를 전환한다.

## Automated migration

Svelte는 `sv migrate svelte-5`를 제공한다:

```bash
npx sv migrate svelte-5
```

이는 ambiguous한 경우에 prompt와 함께 파일별로 기계적인 변환인 props, `$:`, `on:event`, `<slot>`을 처리한다. 브랜치에서 실행하고, diff를 검토하고, 유지할 것을 선택하는 것이 안전하다.

store를 `.svelte.ts` 모듈로 변환하지 **않는데**, 너무 프로젝트별이기 때문이다. 관심사를 섞은 component도 재구조화하지 않는다. 그것들은 사람이 직접 처리하도록 남겨둔다.

## Gotchas worth calling out

- **Legacy mode는 runes를 주지 않는다.** v5 프로젝트에서 열린 v4 파일은 나머지 앱이 v5 컴파일러 하에 실행 중이라도 여전히 `$:` reactivity를 사용한다. "부분적으로 업그레이드"하기를 바라며 `$state`를 뿌리지 마라.
- **`$$props` / `$$restProps`는 legacy 전용이다.** runes mode에서는 `let { ...rest } = $props()`을 사용한다.
- **DOM element의 `on:event`**는 legacy mode에서 여전히 컴파일된다. 그러나 runes mode에서는 일반 attribute로 전환한다. `on:*` 타입은 DOM attribute 타입보다 덜 정확하다.
- SvelteKit 2.12 이상의 컴포넌트를 runes로 전환할 때 라우트 값은 `$app/state`에서 읽는다. 기존 legacy 컴포넌트를 유지하는 동안은 `$app/stores` 구독이 라우트 변경을 추적한다.
- **`beforeNavigate` / `afterNavigate` lifecycle hook**은 `$app/navigation`으로 이동했다. `svelte`에서 import하고 있다면 멈춰라.
