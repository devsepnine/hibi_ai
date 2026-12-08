---
title: Modern React Native Styling Patterns
impact: MEDIUM
impactDescription: consistent design, smoother borders, cleaner layouts
tags: styling, css, layout, shadows, gradients
---

## Modern React Native Styling Patterns

Follow these styling patterns for cleaner, more consistent React Native code.

**For continuous corners on iOS 13+, pair borderRadius with borderCurve.**

```tsx
// Default curve
const rounded = { borderRadius: 12 }

// Correct – smoother iOS-style corners
const continuous = { borderRadius: 12, borderCurve: 'continuous' }
```

**Use `gap` instead of margin for spacing between elements:**

```tsx
// Incorrect – margin on children
const withMargins = <View>
  <Text style={{ marginBottom: 8 }}>Title</Text>
  <Text style={{ marginBottom: 8 }}>Subtitle</Text>
</View>

// Correct – gap on parent
const withGap = <View style={{ gap: 8 }}>
  <Text>Title</Text>
  <Text>Subtitle</Text>
</View>
```

**Use `padding` for space within, `gap` for space between:**

```tsx
<View style={{ padding: 16, gap: 12 }}>
  <Text>First</Text>
  <Text>Second</Text>
</View>
```

**Use `experimental_backgroundImage` for linear gradients:**

```tsx
// Incorrect – third-party gradient library
const libraryGradient = <LinearGradient colors={['#000', '#fff']} />

// Correct – native CSS gradient syntax
const nativeGradient = <View
  style={{
    experimental_backgroundImage: 'linear-gradient(to bottom, #000, #fff)',
  }}
/>
```

**Use CSS `boxShadow` string syntax for shadows:**

```tsx
// Incorrect – legacy shadow objects or elevation
const legacyShadow = { shadowColor: '#000', shadowOffset: { width: 0, height: 2 }, shadowOpacity: 0.1 }
const elevated = { elevation: 4 }

// Correct – CSS box-shadow syntax
const shadow = { boxShadow: '0 2px 8px rgba(0, 0, 0, 0.1)' }
```

**Avoid multiple font sizes. Use weight and color for emphasis:**

```tsx
// Incorrect – varying font sizes for hierarchy
const largeTitle = <Text style={{ fontSize: 18 }}>Title</Text>
const subtitle = <Text style={{ fontSize: 14 }}>Subtitle</Text>
const caption = <Text style={{ fontSize: 12 }}>Caption</Text>

// Correct – consistent size, vary weight and color
const boldTitle = <Text style={{ fontWeight: '600' }}>Title</Text>
const secondary = <Text style={{ color: '#666' }}>Subtitle</Text>
const muted = <Text style={{ color: '#999' }}>Caption</Text>
```

Limiting font sizes creates visual consistency. Use `fontWeight` with bold or semibold
and grayscale colors for hierarchy instead.
