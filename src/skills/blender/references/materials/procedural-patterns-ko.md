# 절차적 재질 패턴

## 가장자리 마모

```
Geometry: Pointiness or Bevel → ColorRamp → Mix with base color/roughness
Mask: Fresnel (high IOR) for edge-only wear
```

## 먼지 축적

```
AO (inverted) → Multiply with dirt brown
Combine with cavity mask from curvature
Apply to roughness increase, not albedo darkening alone
```

## 녹 오버레이

```
Noise (scale 5–20) → ColorRamp threshold
Mix rust orange-brown over metal base
Increase roughness in rust areas
Metallic: 0 in rust zones
```

## 이끼/성장

```
AO + upward normal (Z+) → Moss green overlay
Roughness increase in moss areas
Subtle subsurface on moss if stylized-realistic
```

## 물 얼룩

```
Vertical gradient + noise → Darken albedo
Increase roughness slightly
Place on concrete, plaster, ceiling corners
```

## 패널 색상 변형

```
Object Info (Random per object) → Hue Saturation Value
Subtle: ±5% hue, ±10% value
```

## 마스터 그래프 패턴

마스터 `MAT_*_Base` 재료에 연결된 재사용 가능한 노드 그룹으로 마모/먼지를 유지합니다.
