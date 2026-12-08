---
title: Use Compound Components
impact: HIGH
impactDescription: enables flexible composition without prop drilling
tags: composition, compound-components, architecture
---

## Use Compound Components

컨텍스트 예제는 React 19 이상을 사용한다. React 18에서는 `<Context.Provider>`로 값을 제공하고 컴포넌트 최상위에서 `useContext(Context)`로 읽는다.

복잡한 컴포넌트를 공유 context를 가진 compound component로 구조화한다. 각 하위 컴포넌트는 prop이 아닌 context를 통해 공유 상태에 접근한다. 소비자는 필요한 부분만 조합한다.

**Incorrect, monolithic component with render props:**

```tsx
function Composer({
  renderHeader,
  renderFooter,
  renderActions,
  showAttachments,
  showFormatting,
  showEmojis,
}: Props) {
  return (
    <form>
      {renderHeader?.()}
      <Input />
      {showAttachments && <Attachments />}
      {renderFooter ? (
        renderFooter()
      ) : (
        <Footer>
          {showFormatting && <Formatting />}
          {showEmojis && <Emojis />}
          {renderActions?.()}
        </Footer>
      )}
    </form>
  )
}
```

**Correct, compound components with shared context:**

```tsx
const ComposerContext = createContext<ComposerContextValue | null>(null)

function useComposerContext() {
  const value = use(ComposerContext)
  if (value === null) throw new Error('Composer.Provider is required')
  return value
}

function ComposerProvider({ children, state, actions, meta }: ProviderProps) {
  return (
    <ComposerContext value={{ state, actions, meta }}>
      {children}
    </ComposerContext>
  )
}

function ComposerFrame({ children }: { children: React.ReactNode }) {
  return <form>{children}</form>
}

function ComposerInput() {
  const {
    state,
    actions: { update },
    meta: { inputRef },
  } = useComposerContext()
  return (
    <TextInput
      ref={inputRef}
      value={state.input}
      onChangeText={(text) => update((s) => ({ ...s, input: text }))}
    />
  )
}

function ComposerSubmit() {
  const {
    actions: { submit },
  } = useComposerContext()
  return <Button onPress={submit}>Send</Button>
}

// Export as compound component
const Composer = {
  Provider: ComposerProvider,
  Frame: ComposerFrame,
  Input: ComposerInput,
  Submit: ComposerSubmit,
  Header: ComposerHeader,
  Footer: ComposerFooter,
  Attachments: ComposerAttachments,
  Formatting: ComposerFormatting,
  Emojis: ComposerEmojis,
}
```

**Usage:**

```tsx
<Composer.Provider state={state} actions={actions} meta={meta}>
  <Composer.Frame>
    <Composer.Header />
    <Composer.Input />
    <Composer.Footer>
      <Composer.Formatting />
      <Composer.Submit />
    </Composer.Footer>
  </Composer.Frame>
</Composer.Provider>
```

소비자는 필요한 것을 정확히 명시적으로 조합한다. 숨겨진 조건문이 없다. 그리고 state, actions, meta는 부모 provider에 의해 의존성 주입되어 동일한 컴포넌트 구조를 여러 용도로 사용할 수 있게 한다.
