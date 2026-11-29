# 분산 시스템

## 암석 산란

```
Input: Cliff surface mesh
Density: 0.3–1.0 per m²
Scale: 0.5–2.0 (non-uniform 0.8–1.2)
Rotation: Random Z; align normal optional
Cull: Slope > 45° exclude
```

## 잔디 분산

```
Density: 5–20 per m² (adjust for target polycount)
Scale: 0.8–1.2
Only on upward-facing normals (Normal dot Z > 0.7)
```

## 잔해물 흩뿌리기

```
Clustered: Poisson disk minimum distance 0.3m
Seed-exposed for art iteration
Realize before export; cap instance count
```

## 성능 한도

최대 인스턴스 수 입력을 설정합니다. 배경: 500. 영웅 영역: 최대 2000
