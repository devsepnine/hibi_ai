# ORM 포장

엔진 효율성을 위해 Occlusion, Roughness, Metallic를 단일 텍스처로 압축합니다.

## 채널 할당, Unreal 표준

| 채널 | 지도 |
|---------|-----|
| R | 앰비언트 오클루전 |
| G | 거칠기 |
| B | 금속성 |

## Blender 합성

```
1. Bake or import AO, Roughness, Metallic as separate grayscale
2. Compositor: Combine RGB
   - R ← AO
   - G ← Roughness
   - B ← Metallic
3. Export as T_Asset_ORM.png (linear, no sRGB)
```

## Unity HDRP/URP

유사한 ORM 포장; 셰이더가 동일한 채널 순서를 예상하는지 확인하십시오.
일부 Unity 셰이더는 `Metallic(R) + AO(B)`를 사용합니다. 대상 셰이더 문서를 확인하세요.

## 이름 규칙

명명 규칙에 따른 `T_[Asset]_ORM`.

## 메모

- 모든 채널 선형 색 공간
- ORM 셰이더를 사용하는 경우 AO를 알베도에 곱하면 안 됩니다.
- 기본 거칠기: 맵이 그려지지 않은 경우 0.5
- Metallic: 대부분의 표면에 대해 이진수 0 또는 1; 전환 시에만 블렌드
