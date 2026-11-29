# NPR 셰이더 설정

## 셀 셰이더, Eevee/Cycles

```
[Layer Weight or Fresnel] → [ColorRamp 3 stops] → [Mix with Base Color] → Output
Stops: Shadow (dark), Mid, Highlight (bright)
```

## Toon BSDF, 사용 가능한 경우

밝은 대역폭에 대한 크기 매개변수가 있는 직접 툰 셰이딩.

## 아웃라인 패스

거꾸로 선체:
```
Solidify: -0.02m
Flip Normals
Material: Emission black, backface culling off
```

별도의 패스로 렌더링합니다. 아름다움보다 합성.

## 림 라이트 노드

```
Fresnel (1.5) → Multiply → Add to Emission
Color: warm (#FFAA66) for heroes, cool for villains
```

## 반사광 제어

플랫한 스타일의 모양을 위해 반사광을 0에서 0.2로 줄입니다.
또는 반사광 출력에 하드 ColorRamp를 사용하세요.

## 그림자 경도

태양 크기: 0°, 툰의 단단한 그림자.
영역 조명 크기: 날카로운 터미네이터의 경우 작습니다.

## 양식화된 피부

```
Base color (warm)
+ Subsurface (high radius, low weight)
+ Painted blush in vertex colors
+ Hard shadow terminator (ColorRamp on Lambert)
```

## 게임 엔진으로 내보내기

대상 엔진에 툰 셰이더가 부족한 경우 베이크 NPR 결과가 텍스처로 설정됩니다.
또는 엔진 재현을 위해 셰이더 그래프 문서를 내보냅니다.
