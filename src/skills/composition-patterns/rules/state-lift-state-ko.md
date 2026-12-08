---
title: Lift State into Provider Components
impact: HIGH
impactDescription: enables state sharing outside component boundaries
tags: composition, state, context, providers
---

## Lift State into Provider Components

컨텍스트 예제는 React 19 이상을 사용한다. React 18에서는 `<Context.Provider>`로 값을 제공하고 컴포넌트 최상위에서 `useContext(Context)`로 읽는다.

컨텍스트를 읽는 `useComposerContext`는 [컨텍스트 인터페이스 예제](state-context-interface.md)에 정의되어 있다.

상태 관리를 전용 provider 컴포넌트로 옮긴다. 이를 통해 메인 UI 외부의 형제 컴포넌트가 prop drilling이나 어색한 ref 없이 상태에 접근하고 수정할 수 있다.

**Incorrect, state trapped inside component:**

```tsx
function ForwardMessageComposer() {
  const [state, setState] = useState(initialState)
  const forwardMessage = useForwardMessage()

  return (
    <Composer.Frame>
      <Composer.Input />
      <Composer.Footer />
    </Composer.Frame>
  )
}

// Problem: How does this button access composer state?
function ForwardMessageDialog() {
  return (
    <Dialog>
      <ForwardMessageComposer />
      <MessagePreview /> {/* Needs composer state */}
      <DialogActions>
        <CancelButton />
        <ForwardButton /> {/* Needs to call submit */}
      </DialogActions>
    </Dialog>
  )
}
```

**Incorrect, useEffect to sync state up:**

```tsx
function ForwardMessageDialog() {
  const [input, setInput] = useState('')
  return (
    <Dialog>
      <ForwardMessageComposer onInputChange={setInput} />
      <MessagePreview input={input} />
    </Dialog>
  )
}

function ForwardMessageComposer({ onInputChange }) {
  const [state, setState] = useState(initialState)
  useEffect(() => {
    onInputChange(state.input) // Sync on every change 😬
  }, [state.input])
}
```

**Incorrect, reading state from ref on submit:**

```tsx
function ForwardMessageDialog() {
  const stateRef = useRef(null)
  return (
    <Dialog>
      <ForwardMessageComposer stateRef={stateRef} />
      <ForwardButton onPress={() => submit(stateRef.current)} />
    </Dialog>
  )
}
```

**Correct, state lifted to provider:**

```tsx
function ForwardMessageProvider({ messageId, children }: { messageId: string; children: React.ReactNode }) {
  const [state, setState] = useState(initialState)
  const forwardMessage = useForwardMessage(messageId)
  const inputRef = useRef<TextInput | null>(null)

  return (
    <Composer.Provider
      state={state}
      actions={{ update: setState, submit: forwardMessage }}
      meta={{ inputRef }}
    >
      {children}
    </Composer.Provider>
  )
}

function ForwardMessageDialog({ messageId }: { messageId: string }) {
  return (
    <ForwardMessageProvider messageId={messageId}>
      <Dialog>
        <Composer.Frame>
          <Composer.Input />
        </Composer.Frame>
        <MessagePreview /> {/* Custom components can access state and actions */}
        <DialogActions>
          <CancelButton />
          <ForwardButton /> {/* Custom components can access state and actions */}
        </DialogActions>
      </Dialog>
    </ForwardMessageProvider>
  )
}

function ForwardButton() {
  const { actions } = useComposerContext()
  return <Button onPress={actions.submit}>Forward</Button>
}
```

ForwardButton은 Composer.Frame 외부에 있지만 여전히 submit 액션에 접근할 수 있다. provider 내부에 있기 때문이다. 일회성 컴포넌트라 하더라도 UI 자체 외부에서 composer의 상태와 액션에 접근할 수 있다.

**Key insight:** 공유 상태가 필요한 컴포넌트는 서로 시각적으로 중첩될 필요가 없다. 같은 provider 내에 있기만 하면 된다.
