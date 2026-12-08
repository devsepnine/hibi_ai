# Runes

Runes는 Svelte 5에서 reactivity를 구동하는 primitive이다. `$`로 prefix된 `$state`, `$derived`, `$effect`, `$props`, `$bindable`, `$inspect`는 함수처럼 보이지만 컴파일 타임 키워드이다. 컴파일러가 이를 기저 reactivity 머신으로 다시 작성한다.

mental model: **runes는 reactive 형태를 선언하고; 일반 JavaScript가 그것들을 구동한다**. rune에 절대 "subscribe"하지 않는다. rune의 값을 read하면, 컴파일러가 의존성을 추적한다. 그것에 write하면, read한 모든 것이 다시 실행된다.

## `$state`: the default reactive source

변경되고 그 변경이 UI를 업데이트해야 하는 모든 값에 `$state`를 사용한다.

```svelte
<script lang="ts">
  type Todo = { title: string; done: boolean }
  let count = $state(0)
  let todos = $state<Todo[]>([])
</script>
```

`$state`는 배열과 일반 객체를 재귀적으로 프록시 처리한다. 클래스 인스턴스의 내부는 추적하지 않는다. 필드 변경을 화면에 반영하려면 아래 Counter 예제처럼 반응형 클래스 필드를 선언한다.

```ts
let user = $state({ name: 'Ada', address: { city: 'London' } })
user.name = 'Grace'              // triggers
user.address.city = 'NYC'        // triggers (nested works)
user.address = { city: 'Paris' } // triggers
```

### `$state.raw`: shallow, no proxy

중첩 업데이트가 아니라 교체로 mutate하는 큰 데이터에 `$state.raw`를 적용한다. 전체 값을 항상 다시 할당할 뿐이라면 proxy 오버헤드는 낭비이다.

```ts
let rows = $state.raw<Row[]>([])   // no per-cell tracking
function setRows(next: Row[]) { rows = next }
```

raw와 non-raw 액세스를 **섞지 마라.** raw 배열의 `rows.push(...)`는 트리거하지 않는다. 대신 `rows = [...rows, item]`을 사용하거나 `raw`를 drop한다.

### Class fields can be reactive too

```ts
class Counter {
  value = $state(0)
  step = $state(1)
  increment() { this.value += this.step }
}
```

각 `$state` field는 인스턴스별로 reactive이다. class는 여전히 class처럼 동작하며 `new Counter()`, `extends` 등도 그대로이다.

### Gotchas

- **state proxy 반복**은 reactive read를 생성한다; `$derived`에서 반복하면 배열이 변경될 때 derived가 다시 실행된다. 보통 원하는 것이지만, 인지하라.
- **`JSON.stringify(state)`**는 모든 property를 read하므로 caller가 전체 트리에 의존하게 만든다. 로깅에는 괜찮지만; hot `$derived`에서는 피하라.
- **`$state.snapshot(state)`**는 non-reactive 복사본을 준다. optimistic UI 패턴을 위한 스냅샷을 원할 때 유용하다.

## `$derived`: computed values

`$derived(expr)`은 의존성이 변경될 때 다시 평가되는 순수 표현이다.

```ts
let count = $state(0)
const doubled = $derived(count * 2)
const label  = $derived(`Count: ${count}`)
```

규칙:

- 표현은 **순수**해야 한다. I/O 없음, state write 없음, `console.log` 없음. 컴파일러가 마음대로 다시 실행한다.
- 표현 내부에서 read한 모든 reactive state가 의존성이 된다.
- 의존성은 실행마다 발견된다; 조건부 read가 정확히 작동한다.

### `$derived.by(() => ...)`: function form

표현이 여러 statement나 early return이 필요할 때:

```ts
const tax = $derived.by(() => {
  if (country === 'US') return price * 0.07
  if (country === 'KR') return price * 0.10
  return 0
})
```

`$derived`와 같은 규칙이며 순수성은 협상 불가이다.

### Don't put effects in a derived

로깅, fetch, mutate하는 `$derived`는 버그이다. 그것을 `$effect`나 트리거 이벤트 핸들러로 옮긴다.

## `$effect`: side effects

`$effect`는 브라우저에서 마운트 후 실행되며, 동기적으로 읽은 반응형 값이 바뀌면 다시 실행된다. SSR에서 필요한 작업은 서버 실행 경로에 둔다.

```ts
$effect(() => {
  // dependency: `selectedId`. Runs after mount + on every change.
  localStorage.setItem('selected', String(selectedId))
})

$effect(() => {
  const socket = new WebSocket(url)
  return () => socket.close()        // cleanup — runs on change + unmount
})
```

cleanup은 반환 값이다. 정리할 것이 없으면 `undefined`를 반환한다.

### `$effect.pre`: before DOM commit

드물지만 layout read, 즉 페인트 전 측정에 필요하다:

```svelte
<script lang="ts">
  let { label }: { label: string } = $props()
  let el = $state<HTMLSpanElement>()
  $effect.pre(() => {
    if (el) console.debug(label, el.getBoundingClientRect().width)
  })
</script>
<span bind:this={el}>{label}</span>
```

대부분의 effect는 일반 `$effect`여야 한다.

### `$effect.root`: imperative lifetimes

component 외부에서 소유된 effect, 예: 한 번 초기화되는 `.svelte.ts` 모듈:

```ts
const destroy = $effect.root(() => {
  $effect(() => { /* ... */ })
  return () => { /* root teardown */ }
})
```

효과를 소유하는 코드가 끝날 때 `destroy()`를 호출해 이 루트의 구독을 해제한다.

### Golden rule

**`$effect`는 외부 세계를 위한 것이다**. DOM API, 타이머, subscription, 분석, 로깅. 자신의 state 전환을 위한 re-run hook이 **아니다**.

```ts
// This guard settles once count reaches zero.
$effect(() => {
  if (count > 10) count = 0
})

// ✅ put the logic where the change originates
function increment() {
  count = count >= 10 ? 0 : count + 1
}
```

## `$props`: component inputs

```svelte
<script lang="ts">
  import type { Snippet } from 'svelte'
  type Props = {
    title: string
    count?: number
    children?: Snippet
  }
  let { title, count = 0, children }: Props = $props()
</script>
```

- 이름을 아는 prop은 구조 분해하고 일괄 전달할 때는 객체로 받을 수 있다.
- 기본값은 type이 아닌 destructure에 들어간다.
- 타이핑은 일반 TS destructure annotation이며 특수 문법은 없다.

### Renaming, rest, forwarding

```svelte
<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements'
  let { title, class: className, ...rest }: HTMLButtonAttributes = $props()
</script>
<button class={className} {...rest}>{title}</button>
```

### Reading without destructuring

`$props()`는 proxy 같은 객체를 반환한다. field에 이름을 주지 않고 전체 묶음이 정말로 필요하다면, 전체로 잡을 수 있다:

```ts
const all = $props()
console.log(all.title, all.count)
```

거의 유용하지 않다. 한눈에 props가 보이도록 destructure를 선호한다.

## `$bindable`: opt-in two-way binding

자식에서 일반 prop을 재할당하면 자식의 값이 바뀐다. `bind:value`를 쓰는 부모에도 변경을 전달하려면 `value`를 `$bindable`로 선언한다.

```svelte
<!-- TextField.svelte -->
<script>
  let { value = $bindable('') } = $props()
</script>
<input bind:value />
```

```svelte
<script>
  import TextField from './TextField.svelte'
  let name = $state('Ada')
</script>
<TextField bind:value={name} />
<p>{name}</p>
```

양방향 prop은 `$bindable`로 선언한다. 기본값을 지정했다면 부모가 바인딩하는 값도 정의되어 있어야 한다. 입력란을 수정해 부모에 새 값이 표시되는지 확인한다.

## `$inspect`: dev-only logging

```ts
$inspect(count, doubled)             // logs every time they change
$inspect('search:', query).with((type, value) => {
  if (type === 'update') sendMetric(value)
})
```

- production 빌드에서 strip된다.
- `.with`는 initial vs update event를 위한 커스텀 핸들러를 준다.
- reactivity 디버깅에 좋다. re-run을 기대하는데 발생하지 않을 때, `$inspect`는 값이 실제로 변경되었는지 알려준다.

## `$host`: custom elements only

`<svelte:options customElement="...">` component 내부에서 `$host()`는 호스팅 custom element를 반환한다. DOM 이벤트 dispatch, 브라우저가 설정한 attribute read 등. 일반 Svelte 앱에는 관련 없다.

## Decision tree

- "변경되는 값이 있다" → `$state`
- "다른 것에서 계산된 값이 있다" → `$derived`, 또는 `$derived.by`
- "Svelte 외부에서 값이 변경될 때 무언가 해야 한다" → `$effect`
- "component를 작성 중이다" → `$props`, 매번
- "내 component에서 `bind:value`를 원한다" → `$bindable`
- "왜 이것이 다시 실행되었나/안 되었나?" → `$inspect`
