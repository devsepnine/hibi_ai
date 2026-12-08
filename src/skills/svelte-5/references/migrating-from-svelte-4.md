# Migrating from Svelte 4 to Svelte 5

Use this guide when a component is being migrated. Svelte 5 supports legacy components alongside runes components. Keep the existing component mode for routine maintenance.

## Quick reference

Check callers for `bind:` before migrating each exported prop. Use a plain prop for one-way input. For an existing `bind:count`, preserve two-way updates with `count = $bindable(0)` in the props destructuring. Initialize the bound parent value when retaining this fallback.

| v4 | v5 |
|----|----|
| `export let name`, one-way | `let { name } = $props()` |
| `export let count = 0`, `bind:count` | `let { count = $bindable(0) } = $props()` |
| `export let count = 0`, one-way | `let { count = 0 } = $props()` |
| `let x = 0`<br>`$: y = x * 2` | `let x = $state(0)`<br>`const y = $derived(x * 2)` |
| `$: if (x > 10) warn()` | Use `$effect` for browser-only warnings. Preserve required SSR warnings in the server execution path. |
| `$: { /* multi-line */ }` | Use `$derived.by` for a calculation. Choose the execution environment for side effects. |
| `on:click={fn}` | `onclick={fn}` |
| `on:click\|preventDefault={fn}` | `onclick={(e) => { e.preventDefault(); fn(e) }}` |
| `createEventDispatcher(); dispatch('save', x)` | `onsave: (x) => void` callback prop |
| `<slot />` | `{@render children?.()}` + `children?: Snippet` prop |
| `<slot name="header" />` | `{@render header?.()}` + `header?: Snippet` prop |
| `<slot {item} />` inside `{#each}` | pass an argumented snippet: `row: Snippet<[Item]>` |
| `<svelte:component this={Comp} />` | `<Comp />`, since components are values |
| `writable(0)` in `.ts` | `let v = $state(0)` in `.svelte.ts` |
| `$store` auto-subscribe | `store.value` if using a runed store |
| `bind:this={el}` | same, unchanged |
| `<svelte:self />` | same, unchanged |

## Props

### v4

```svelte
<script>
  export let title
  export let count = 0
</script>
```

### v5

This caller binds `count` and passes `title` as one-way input.

```svelte
<script lang="ts">
  type Props = { title: string; count?: number }
  let { title, count = $bindable(0) }: Props = $props()
</script>
```

Points of care:

- TypeScript types go in the destructure annotation, not via JSDoc.
- Defaults are normal JS destructure defaults.
- Props are **reactive by default**: reads track, no `$:` needed.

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

`$:` in v4 did two things that runes now split:

- **Computed values** → `$derived`
- **Browser side effects** → `$effect`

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

The guard settles when the reset makes the count zero. An effect that reads a log array and replaces it with a new array on every run keeps scheduling itself. Move the reset and log append into the increment handler.

## Events

v4 used event directives such as `on:click` with modifier shortcuts. v5
uses plain attributes.

### v4

```svelte
<button on:click={handle} on:click|preventDefault={handle2}>Run</button>
```

### v5

```svelte
<button onclick={(e) => { handle(e); e.preventDefault(); handle2(e) }}>Run</button>
```

The modifiers `|preventDefault`, `|stopPropagation`, `|once`,
`|capture`, `|self`, `|trusted`, `|nonpassive`, and `|passive` don't
apply to event attributes such as `onclick`. Preserve their behavior in the handler:

| v4 modifier | v5 equivalent |
|-------------|---------------|
| `preventDefault` | call `e.preventDefault()` before the handler it modifies |
| `stopPropagation` | call `e.stopPropagation()` |
| `once` | wrap handler to unsubscribe after first call |
| `capture` | use a capture event attribute such as `onclickcapture` |
| `self` | check `e.target === e.currentTarget` |
| `trusted` | check `e.isTrusted` |
| `passive` / `nonpassive` | register the listener with its explicit `passive` option using the version-specific lifecycle below |

On Svelte 5.29 and later, `{@attach listen}` calls the attachment with the element. Return a function that removes the listener. On earlier Svelte 5 versions, use a `use:listen` action and return an object whose `destroy` method removes it. Use the same handler and capture setting for registration and removal.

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

The child calls the callback directly, with no `.detail`, no
`CustomEvent`. Types flow naturally through the prop.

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

Snippets are first-class values, so you can pass multiple, accept
them as props, and type their arguments. More power than slots,
and the old `let:` syntax is gone.

### Named slots

v4's `<slot name="header" />` → a named prop of type `Snippet`,
rendered with `{@render header?.()}`. The parent writes
`{#snippet header()}...{/snippet}` inside the component tag.

## Stores

The `svelte/store` API still works, but new code should prefer
runes in `.svelte.ts` modules.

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

SSR also shares the v4 module above across requests. Follow the [layout context example](../SKILL.md) to call `createCart()` in each layout instance and read that cart from context in descendants.

Benefits:

- No subscribe/unsubscribe dance.
- Works in classes and objects, exposed via getters.
- TypeScript types flow without `Writable<T>` wrappers.

If you keep v4 stores for a gradual migration, they still auto-subscribe
in `.svelte` files with the `$` prefix.

## Dynamic components

v4:
```svelte
<svelte:component this={Component} {...props} />
```

v5:
```svelte
<Component {...props} />
```

Components are ordinary values in v5. Assign them to variables,
pass them through props, pick one in a `$derived`. `<svelte:component>`
still compiles in legacy mode but is unnecessary.

## Mixed mode

Svelte 5 can run v4-style files alongside runes-mode files.
Important rules:

- **Don't mix in one file.** A single component is either legacy or
  runes. Using `$state` in a file that also has `export let` fails
  to compile.
- **Runes mode is opt-in per file.** Writing any rune, such as `$state`
  or `$props`, flips the file. Otherwise the compiler keeps v4
  semantics.
- **You can explicitly set** `<svelte:options runes={true} />` or
  `<svelte:options runes={false} />` if the heuristic fails, which is rare.

Recommended migration path for a large app:

1. Upgrade to Svelte 5 with no code changes. Legacy mode keeps it
   working.
2. Migrate leaf components first, since they have the fewest dependencies.
3. Preserve store contracts used by other components.
4. Migrate layouts and routes when their consumers are ready.

## Automated migration

Svelte ships `sv migrate svelte-5`:

```bash
npx sv migrate svelte-5
```

This handles the mechanical translations, meaning props, `$:`, `on:event`,
and `<slot>`, file-by-file with prompts for ambiguous cases. It's safe
to run on a branch, review the diff, and pick what to keep.

It does **not** convert stores to `.svelte.ts` modules, which are too
project-specific, or restructure components that mix concerns.
Save those for a human pass.

## Gotchas worth calling out

- **Legacy mode doesn't give you runes.** A v4 file opened in a v5
  project still uses `$:` reactivity, even though the rest of the app
  is running under a v5 compiler. Don't sprinkle `$state` into it
  hoping to "partially upgrade."
- **`$$props` / `$$restProps` are legacy-only.** In runes mode, use
  `let { ...rest } = $props()`.
- **`on:event` on DOM elements** still compiles under legacy mode,
  but in runes mode, switch to plain attributes. The types for
  `on:*` are less precise than the DOM attribute types.
- When migrating a component to runes on SvelteKit 2.12 or later, read route state from `$app/state`. Keep the existing `$app/stores` subscription for reactive route updates while the component remains in legacy mode.
- **`beforeNavigate` / `afterNavigate` lifecycle hooks** moved to
  `$app/navigation`. If you were importing from `svelte`, stop.
