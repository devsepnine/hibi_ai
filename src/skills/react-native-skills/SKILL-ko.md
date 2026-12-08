---
name: react-native-skills
description: "React Native/Expo practices: FlashList performance, Reanimated, navigation, native modules, monorepo setup. Use when building RN/Expo apps. 리액트 네이티브, Expo, 모바일 성능, 네이티브 모듈."
license: MIT
metadata:
  author: vercel
  version: '1.0.0'
---

# React Native Skills

React Native 및 Expo 애플리케이션을 위한 종합 베스트 프랙티스. 성능, 애니메이션, UI 패턴, 플랫폼별 최적화를 아우르는 여러 카테고리의 규칙을 담고 있다.

## 적용 시점

다음 상황에서 이 가이드를 참조한다:

- React Native 또는 Expo 앱을 만들 때
- 리스트 및 스크롤 성능 최적화
- Reanimated로 애니메이션 구현
- 이미지 및 미디어 작업
- 네이티브 모듈 또는 폰트 설정
- 네이티브 의존성을 가진 모노레포 프로젝트 구조화

## 섹션별 규칙

섹션 순서와 impact 등급은 `rules/_sections.md`에서 온다. 아래 각 항목은 파일 하나다:
`rules/<id>.md`이고, 한국어 번역은 `rules/<id>-ko.md`다.

### 1. Core Rendering: CRITICAL

- `rendering-text-in-text-component` - 텍스트는 Text 컴포넌트로 감싼다
- `rendering-no-falsy-and` - JSX의 숫자 조건은 명시적으로 비교한다

### 2. List Performance: HIGH

- `list-performance-virtualize` - 길거나 계속 늘어나는 목록에는 프로젝트의 가상화 리스트를 사용한다.
- `list-performance-item-memo` - 메모이제이션된 행에 필요한 필드만 전달한다
- `list-performance-callbacks` - 콜백 참조를 안정화한다
- `list-performance-inline-objects` - 메모이제이션된 행에 전달하는 객체 prop을 고정한다
- `list-performance-function-references` - 변경되지 않은 행의 객체 참조를 유지한다
- `list-performance-images` - 리스트 안의 이미지를 최적화한다
- `list-performance-item-expensive` - 비싼 작업은 아이템 바깥으로 옮긴다
- `list-performance-item-types` - 이질적 리스트에는 item types를 쓴다

### 3. Animation: HIGH

- `animation-gpu-properties` - 주변 요소의 배치가 고정된 효과에는 transform과 opacity를 우선한다.
- `animation-derived-value` - 계산된 애니메이션에는 useDerivedValue를 쓴다
- `animation-gesture-detector-press` - 누르기 애니메이션 피드백에는 Gesture.Tap을 사용한다

### 4. Scroll Performance: HIGH

- `scroll-position-no-state` - 스크롤 위치를 useState에 저장하지 않는다

### 5. Navigation: HIGH

- `navigation-native-navigators` - JS 네비게이터보다 native stack과 native tabs를 사용한다

### 6. React State: MEDIUM

- `react-state-minimize` - 기존 props와 state에서 계산할 수 있는 값은 파생한다
- `react-state-dispatcher` - 다음 상태가 이전 값에 의존할 때 updater를 사용한다
- `react-state-fallback` - 사용자가 선택할 때까지 부모나 서버의 최신 기본값을 따른다

### 7. State Architecture: MEDIUM

- `state-ground-truth` - state는 파생된 시각 값이 아니라 실제 상태를 표현한다

### 8. React Compiler: MEDIUM

- `react-compiler-destructure-functions` - 메서드의 수신 객체를 유지한다
- `react-compiler-reanimated-shared-values` - 컴파일러와 함께 shared value를 다룬다

### 9. User Interface: MEDIUM

- `ui-expo-image` - 기존 이미지 컴포넌트를 우선하고 필요한 기능에 따라 expo-image를 선택한다.
- `ui-image-gallery` - 이미지 라이트박스는 Galeria를 사용한다
- `ui-pressable` - TouchableOpacity 대신 Pressable을 사용한다
- `ui-safe-area-scroll` - iOS ScrollView의 safe area를 처리한다
- `ui-scrollview-content-inset` - iOS는 스크롤 inset, Android는 콘텐츠 패딩을 사용한다
- `ui-menus` - 네이티브 컨텍스트 메뉴를 사용한다
- `ui-native-modals` - 가능하면 네이티브 모달을 사용한다
- `ui-measure-views` - onLayout으로 크기를 추적하고 필요하면 마운트 시 측정한다
- `ui-styling` - padding과 gap으로 간격을 지정하고 플랫폼이 지원하는 시각 효과를 사용한다

### 10. Design System: MEDIUM

- `design-system-compound-components` - polymorphic children 대신 compound component를 쓴다

### 11. Monorepo: LOW

- `monorepo-native-deps-in-app` - 네이티브 의존성은 앱 패키지에 둔다
- `monorepo-single-dependency-versions` - 패키지 간 단일 버전을 유지한다

### 12. Third-Party Dependencies: LOW

- `imports-design-system-folder` - 디자인 시스템 import를 정리한다

### 13. JavaScript: LOW

- `js-hoist-intl` - Intl 객체 생성을 hoist 한다

### 14. Fonts: LOW

- `fonts-config-plugin` - 커스텀 폰트는 config plugin을 사용한다

## 사용 방법

변경이 닿는 규칙 파일만 읽는다. 각 파일에는 그 규칙이 왜 중요한지, 잘못된 예제,
올바른 예제, 참고 자료가 들어 있다.
