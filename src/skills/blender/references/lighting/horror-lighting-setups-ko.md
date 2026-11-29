# 공포 조명 설정

## 형광 복도

```
LGT_Key: Area light, 6500K, strength 50W, size 1.2m × 0.1m (tube shape)
Position: Ceiling, every 3m
Flicker: Noise modifier on strength, random per fixture
Fill: None or 5% ambient only
Volumetrics: Density 0.03
```

## 싱글 베어 벌브 룸

```
LGT_Key: Point light, 2800K, strength 100W
Position: Ceiling center, visible bulb mesh with emission
Fill: None
Shadows: Hard, high contrast
```

## TV 글로우, 아날로그 호러

```
LGT_Key: Area light, 5000K green tint, strength 20W
Position: Low, facing into room from TV mesh
Emission: MAT_Emissive_Screen on TV face
Room: Otherwise dark
```

## 비상구

```
LGT_Accent: Spot, green, strength 30W, narrow angle
Position: Above exit sign mesh
Purpose: False safety before threat reveal
```

## 창문을 통해 들어오는 달빛

```
World HDRI: Night, low strength 0.1
LGT_Rim: Area, 8000K, strength 20W through window opening
Interior: Near black except rim highlights
```

## 깜박임 애니메이션

```
Driver or noise on light energy:
Base: 1.0
Noise: scale 0.5, offset random per light
Amplitude: ±30% strength variation
```

1~2개의 조명만 깜박이고 동시에 모두 깜박이는 것은 아닙니다.
