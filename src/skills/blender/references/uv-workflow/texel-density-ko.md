# 텍셀 밀도

## 계산

```
Texel Density (px/m) = Texture Resolution / Physical Size (m)

Example: 2048px texture over 2m wall = 1024 px/m
```

## 일치하는 밀도

1. 참조 객체로 UV 아일랜드 선택
2. 참조 TD와 일치하도록 모든 섬 크기 조정
3. UV 동기화 도구를 사용하거나 알려진 UV 대 월드 비율에서 수동 스케일링 사용

## 영웅 대 배경

동일한 키트: 히어로 모듈 1024px/m, 배경 모듈 512px/m, 장면에서 인접하지 않은 경우 허용됩니다.

## UDIM

각 타일은 신체 영역별로 독립적인 TD. 문서 타일 할당을 유지합니다.
