---
name: composition-patterns
description: "React composition: compound components, context, state lifting, render props instead of boolean-prop sprawl; React 19 APIs. Use when designing component APIs. 컴포지션 패턴, 컴포넌트 설계, 컴파운드 컴포넌트."
license: MIT
metadata:
  author: vercel
  version: '1.0.0'
---

# React Composition Patterns

Composition patterns for building flexible, maintainable React components. Avoid
boolean prop proliferation by using compound components, lifting state, and
composing internals. These patterns make codebases easier for both humans and AI
agents to work with as they scale.

## When to Apply

Reference these guidelines when:

- Refactoring components with many boolean props
- Building reusable component libraries
- Designing flexible component APIs
- Reviewing component architecture
- Working with compound components or context providers

## Quick Reference

The context examples use React 19 or later. In React 18, provide the value with `<Context.Provider>` and read it with `useContext(Context)` at the top level of the component.

### 1. Component Architecture, impact HIGH

- `architecture-avoid-boolean-props` - Use booleans for independent toggles, a discriminated union for exclusive modes, and composition when callers assemble UI elements.
- `architecture-compound-components` - Structure complex components with shared
  context

### 2. State Management, impact MEDIUM

- `state-decouple-implementation` - Provider is the only place that knows how
  state is managed
- `state-context-interface` - Define generic interface with state, actions, meta
  for dependency injection
- `state-lift-state` - Move state into provider components for sibling access

### 3. Implementation Patterns, impact MEDIUM

- `patterns-explicit-variants` - Create explicit variant components instead of
  boolean modes
- `patterns-children-over-render-props` - Use children for composition instead
  of renderX props

### 4. React 19 APIs, impact MEDIUM

> **⚠️ React 19+ only.** Skip this section if using React 18 or earlier.

- `react19-no-forwardref` Function components can receive `ref` as a prop and can use `use` to read context conditionally.
- `react19-actions` - Compose forms around Actions + `useActionState` / `useFormStatus` / `useOptimistic`; remove hand-rolled loading/error plumbing

## How to Use

Read individual rule files for detailed explanations and code examples:

```
rules/architecture-avoid-boolean-props.md
rules/state-context-interface.md
```

Each rule file contains:

- Brief explanation of why it matters
- Incorrect code example with explanation
- Correct code example with explanation
- Additional context and references

