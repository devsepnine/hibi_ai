---
title: Define Generic Context Interfaces for Dependency Injection
impact: HIGH
impactDescription: enables dependency-injectable state across use-cases
tags: composition, context, state, typescript, dependency-injection
---

## Define Generic Context Interfaces for Dependency Injection

컨텍스트 예제는 React 19 이상을 사용한다. React 18에서는 `<Context.Provider>`로 값을 제공하고 컴포넌트 최상위에서 `useContext(Context)`로 읽는다.

컴포넌트 context를 위한 **제네릭 인터페이스**를 세 부분으로 정의한다: `state`, `actions`, `meta`. 이 인터페이스는 어떤 provider든 구현할 수 있는 계약이며, 같은 UI 컴포넌트가 완전히 다른 상태 구현과 함께 작동하도록 한다.

**Core principle:** 상태를 끌어올리고, 내부 구성요소를 조합하며, 상태를 의존성 주입 가능하게 만든다.

**Incorrect, UI coupled to specific state implementation:**

```tsx
function ComposerInput() {
  // Tightly coupled to a specific hook
  const { input, setInput } = useChannelComposerState()
  return <TextInput value={input} onChangeText={setInput} />
}
```

**Correct, generic interface enables dependency injection:**

```tsx
// Define a GENERIC interface that any provider can implement
interface ComposerState {
  input: string
  attachments: Attachment[]
  isSubmitting: boolean
}

interface ComposerActions {
  update: (updater: (state: ComposerState) => ComposerState) => void
  submit: () => void
}

interface ComposerMeta {
  inputRef: React.RefObject<TextInput | null>
}

interface ComposerContextValue {
  state: ComposerState
  actions: ComposerActions
  meta: ComposerMeta
}

const ComposerContext = createContext<ComposerContextValue | null>(null)

function useComposerContext() {
  const value = use(ComposerContext)
  if (value === null) throw new Error('Composer.Provider is required')
  return value
}
```

**UI components consume the interface, not the implementation:**

```tsx
function ComposerInput() {
  const {
    state,
    actions: { update },
    meta,
  } = useComposerContext()

  // This component works with ANY provider that implements the interface
  return (
    <TextInput
      ref={meta.inputRef}
      value={state.input}
      onChangeText={(text) => update((s) => ({ ...s, input: text }))}
    />
  )
}
```

**Different providers implement the same interface:**

```tsx
// Provider A: Local state for ephemeral forms
function ForwardMessageProvider({ messageId, children }: { messageId: string; children: React.ReactNode }) {
  const [state, setState] = useState(initialState)
  const inputRef = useRef<TextInput | null>(null)
  const submit = useForwardMessage(messageId)

  return (
    <ComposerContext
      value={{
        state,
        actions: { update: setState, submit },
        meta: { inputRef },
      }}
    >
      {children}
    </ComposerContext>
  )
}

// Provider B: Global synced state for channels
function ChannelProvider({ channelId, children }: Props) {
  const { state, update, submit } = useGlobalChannel(channelId)
  const inputRef = useRef<TextInput | null>(null)

  return (
    <ComposerContext
      value={{
        state,
        actions: { update, submit },
        meta: { inputRef },
      }}
    >
      {children}
    </ComposerContext>
  )
}
```

**The same composed UI works with both:**

```tsx
// Works with ForwardMessageProvider (local state)
<ForwardMessageProvider messageId="xyz">
  <Composer.Frame>
    <Composer.Input />
    <Composer.Submit />
  </Composer.Frame>
</ForwardMessageProvider>

// Works with ChannelProvider (global synced state)
<ChannelProvider channelId="abc">
  <Composer.Frame>
    <Composer.Input />
    <Composer.Submit />
  </Composer.Frame>
</ChannelProvider>
```

**Custom UI outside the component can access state and actions:**

중요한 것은 provider 경계지 시각적 중첩이 아니다. 공유 상태가 필요한 컴포넌트는 `Composer.Frame` 내부에 있을 필요가 없다. provider 내부에 있기만 하면 된다.

```tsx
function ForwardMessageDialog({ messageId }: { messageId: string }) {
  return (
    <ForwardMessageProvider messageId={messageId}>
      <Dialog>
        {/* The composer UI */}
        <Composer.Frame>
          <Composer.Input />
          <Composer.Footer>
            <Composer.Formatting />
            <Composer.Emojis />
          </Composer.Footer>
        </Composer.Frame>

        {/* Custom UI OUTSIDE the composer, but INSIDE the provider */}
        <MessagePreview />

        {/* Actions at the bottom of the dialog */}
        <DialogActions>
          <CancelButton />
          <ForwardButton />
        </DialogActions>
      </Dialog>
    </ForwardMessageProvider>
  )
}

// This button lives OUTSIDE Composer.Frame but can still submit based on its context!
function ForwardButton() {
  const {
    actions: { submit },
  } = useComposerContext()
  return <Button onPress={submit}>Forward</Button>
}

// This preview lives OUTSIDE Composer.Frame but can read composer's state!
function MessagePreview() {
  const { state } = useComposerContext()
  return <Preview message={state.input} attachments={state.attachments} />
}
```

`ForwardButton`과 `MessagePreview`는 시각적으로 composer 박스 안에 있지 않지만, 여전히 그 상태와 actions에 접근할 수 있다. 이것이 상태를 provider로 끌어올리는 것의 힘이다.

UI는 함께 조합하는 재사용 가능한 조각이다. 상태는 provider에 의해 의존성 주입된다. provider를 바꾸고 UI는 유지한다.
