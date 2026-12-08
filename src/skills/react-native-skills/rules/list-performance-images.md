---
title: Use Compressed Images in Lists
impact: HIGH
impactDescription: faster load times, less memory
tags: lists, images, performance, optimization
---

## Use Compressed Images in Lists

Always load compressed, appropriately-sized images in lists. Full-resolution
images consume excessive memory and cause scroll jank. Request thumbnails from
your server or use an image CDN with resize parameters.

**Incorrect, full-resolution images:**

```tsx
import { Image, Text, View } from 'react-native'

function ProductItem({ product }: { product: Product }) {
  return (
    <View>
      {/* 4000x3000 image loaded for a 100x100 thumbnail */}
      <Image
        source={{ uri: product.imageUrl }}
        style={{ width: 100, height: 100 }}
      />
      <Text>{product.name}</Text>
    </View>
  )
}
```

Here the list API supplies product.thumbnailUrl for a 200×200 thumbnail, sized for a 100×100 slot on a 2× display.

**Correct, request appropriately-sized image:**

```tsx
import { Image, Text, View } from 'react-native'

function ProductItem({ product }: { product: Product }) {
  return (
    <View>
      <Image
        source={{ uri: product.thumbnailUrl }}
        style={{ width: 100, height: 100 }}
        resizeMode="cover"
      />
      <Text>{product.name}</Text>
    </View>
  )
}
```

Request a thumbnail sized for the displayed image and the device pixel density. Use the project’s image component and enable caching or placeholders when needed.
