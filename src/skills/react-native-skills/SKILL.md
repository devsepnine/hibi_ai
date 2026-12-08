---
name: react-native-skills
description: "React Native/Expo practices: FlashList performance, Reanimated, navigation, native modules, monorepo setup. Use when building RN/Expo apps. 리액트 네이티브, Expo, 모바일 성능, 네이티브 모듈."
license: MIT
metadata:
  author: vercel
  version: '1.0.0'
---

# React Native Skills

Comprehensive best practices for React Native and Expo applications. Contains
rules across multiple categories covering performance, animations, UI patterns,
and platform-specific optimizations.

## When to Apply

Reference these guidelines when:

- Building React Native or Expo apps
- Optimizing list and scroll performance
- Implementing animations with Reanimated
- Working with images and media
- Configuring native modules or fonts
- Structuring monorepo projects with native dependencies

## Rules by Section

Section order and impact levels come from `rules/_sections.md`. Every entry below
is a file: `rules/<id>.md`, with `rules/<id>-ko.md` as the Korean translation.

### 1. Core Rendering: CRITICAL

- `rendering-text-in-text-component` - Wrap text in Text components
- `rendering-no-falsy-and` - Use boolean conditions for numeric JSX children

### 2. List Performance: HIGH

- `list-performance-virtualize` - Use the project’s virtualized list for long or growing collections.
- `list-performance-item-memo` - Pass the fields a memoized row uses
- `list-performance-callbacks` - Stabilize callback references
- `list-performance-inline-objects` - Keep object props passed to memoized rows stable
- `list-performance-function-references` - Preserve references to unchanged list items
- `list-performance-images` - Optimize images in lists
- `list-performance-item-expensive` - Move expensive work outside items
- `list-performance-item-types` - Use item types for heterogeneous lists

### 3. Animation: HIGH

- `animation-gpu-properties` - Prefer transform and opacity when surrounding layout stays fixed.
- `animation-derived-value` - Use useDerivedValue for computed animations
- `animation-gesture-detector-press` - Use Gesture.Tap for animated press feedback

### 4. Scroll Performance: HIGH

- `scroll-position-no-state` - Never track scroll position in useState

### 5. Navigation: HIGH

- `navigation-native-navigators` - Use native stack and native tabs over JS navigators

### 6. React State: MEDIUM

- `react-state-minimize` - Derive values from existing props and state
- `react-state-dispatcher` - Use an updater when the next state depends on the previous value
- `react-state-fallback` - Follow the fallback value until the user chooses

### 7. State Architecture: MEDIUM

- `state-ground-truth` - State represents ground truth, not derived visual values

### 8. React Compiler: MEDIUM

- `react-compiler-destructure-functions` - Preserve method receivers when extracting callbacks
- `react-compiler-reanimated-shared-values` - Handle shared values with compiler

### 9. User Interface: MEDIUM

- `ui-expo-image` - Use the existing image stack and select expo-image when its features are needed.
- `ui-image-gallery` - Use Galeria for image lightboxes
- `ui-pressable` - Use Pressable over TouchableOpacity
- `ui-safe-area-scroll` - Handle safe areas in iOS ScrollViews
- `ui-scrollview-content-inset` - Use iOS scroll insets and Android content padding
- `ui-menus` - Use native context menus
- `ui-native-modals` - Use native modals when possible
- `ui-measure-views` - Track size with onLayout and optionally measure during mount
- `ui-styling` - Use padding and gap for spacing and platform-supported visual styles

### 10. Design System: MEDIUM

- `design-system-compound-components` - Use compound components over polymorphic children

### 11. Monorepo: LOW

- `monorepo-native-deps-in-app` - Keep native dependencies in app package
- `monorepo-single-dependency-versions` - Use single versions across packages

### 12. Third-Party Dependencies: LOW

- `imports-design-system-folder` - Organize design system imports

### 13. JavaScript: LOW

- `js-hoist-intl` - Hoist Intl object creation

### 14. Fonts: LOW

- `fonts-config-plugin` - Use config plugins for custom fonts

## How to Use

Read only the rule files a change touches. Each one gives why the rule matters,
an incorrect example, a correct example, and references.
