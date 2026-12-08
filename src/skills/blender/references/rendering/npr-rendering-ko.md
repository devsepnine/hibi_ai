# NPR 렌더링

## 툰 셰이더, 셰이더에서 RGB까지

```
Principled BSDF → Shader to RGB → ColorRamp (2–3 steps) → Output
Light threshold controls cel band count
```

## 개요 방법

| 방법 | 품질 | 성능 |
|--------|---------|-------------|
| 거꾸로 선체 | 좋음 | 중간 |
| Freestyle | 최고의 제어 | 느림 |
| 합성기 가장자리 | 포스트 효과 | 빠르게 |

## 반전된 선체 설정

```
Solidify modifier (negative thickness)
Flip normals
Assign pure black emission material
Render on top of toon fill
```

## 셰이더의 림 라이트

```
Fresnel (IOR 2.0) → ColorRamp → Mix into Emission
Warm rim color for stylized characters
```

## Eevee NPR 설정

- 발광 액센트를 위한 Bloom ON
- 스크린 스페이스 리플렉션 OFF, 브레이크 툰
- 그림자 모드: 단단한 그림자를 위한 Half/Li-Sun

## 양식화된 스타일 통합

색상 팔레트와 과장 정도는 [stylized-style](../stylized-style/guide-ko.md)를 참고하세요.
