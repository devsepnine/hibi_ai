---
title: Use Compressed Images in Lists
impact: HIGH
impactDescription: faster load times, less memory
tags: lists, images, performance, optimization
---

## Use Compressed Images in Lists

리스트에서는 항상 압축되고 적절한 크기로 만든 이미지를 로드한다. 풀 해상도
이미지는 메모리를 과도하게 잡아먹고 스크롤 jank를 일으킨다. 서버에서 thumbnail을
요청하거나 resize 파라미터를 지원하는 이미지 CDN을 쓴다.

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

목록 API가 2배 밀도 화면의 100×100 칸에 맞는 200×200 이미지 주소를 `product.thumbnailUrl`에 제공한다고 가정한다.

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

화면 표시 크기와 기기 픽셀 밀도에 맞는 썸네일을 요청한다. 프로젝트에서 사용하는 이미지 컴포넌트로 표시하고 필요에 따라 캐시와 placeholder를 적용한다.
