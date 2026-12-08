---
name: composition-patterns
description: "React composition: compound components, context, state lifting, render props instead of boolean-prop sprawl; React 19 APIs. Use when designing component APIs. 컴포지션 패턴, 컴포넌트 설계, 컴파운드 컴포넌트."
license: MIT
metadata:
  author: vercel
  version: '1.0.0'
---

# React 컴포지션 패턴

유연하고 유지보수 가능한 React 컴포넌트를 만드는 컴포지션 패턴. compound
component, 상태 끌어올리기, 내부 컴포지션을 사용해 boolean prop 증식을
방지한다. 이 패턴들은 코드베이스가 확장될 때 사람과 AI 에이전트 모두에게
작업하기 쉬운 코드를 만든다.

## 적용 시점

다음 상황에서 이 가이드라인을 참조한다:

- 다수의 boolean prop을 가진 컴포넌트 리팩토링
- 재사용 가능한 컴포넌트 라이브러리 구축
- 유연한 컴포넌트 API 설계
- 컴포넌트 아키텍처 리뷰
- compound component 또는 context provider 작업

## 빠른 참조

컨텍스트 예제는 React 19 이상을 사용한다. React 18에서는 `<Context.Provider>`로 값을 제공하고 컴포넌트 최상위에서 `useContext(Context)`로 읽는다.

### 1. Component Architecture, impact HIGH

- `architecture-avoid-boolean-props` - 독립적인 토글은 불리언으로, 배타적인 모드는 판별 유니온으로 표현한다. 호출자가 UI 요소를 조합해야 하면 컴포지션을 사용한다.
- `architecture-compound-components` - 공유 context로 복잡한 컴포넌트
  구조화

### 2. State Management, impact MEDIUM

- `state-decouple-implementation` - Provider만이 상태 관리 방법을 알아야
  하는 유일한 곳
- `state-context-interface` - 의존성 주입을 위해 state, actions, meta로
  제네릭 인터페이스 정의
- `state-lift-state` - 형제 접근을 위해 상태를 provider 컴포넌트로 이동

### 3. Implementation Patterns, impact MEDIUM

- `patterns-explicit-variants` - boolean 모드 대신 명시적 variant
  컴포넌트 생성
- `patterns-children-over-render-props` - renderX prop 대신 children
  으로 컴포지션

### 4. React 19 APIs, impact MEDIUM

> **⚠️ React 19+ 전용.** React 18 이하 사용 시 이 섹션은 건너뛴다.

- `react19-no-forwardref` 함수 컴포넌트는 `ref`를 prop으로 받고, 조건부 컨텍스트 읽기에는 `use`를 쓸 수 있다.
- `react19-actions` - Actions + `useActionState` / `useFormStatus` / `useOptimistic`로 폼을 구성한다; 직접 만든 loading/error 배선은 제거

## 사용 방법

자세한 설명과 코드 예제는 개별 규칙 파일을 참조한다:

```
rules/architecture-avoid-boolean-props.md
rules/state-context-interface.md
```

각 규칙 파일은 다음을 포함한다:

- 왜 중요한지에 대한 간단한 설명
- 잘못된 코드 예제와 설명
- 올바른 코드 예제와 설명
- 추가 컨텍스트 및 참고 자료

