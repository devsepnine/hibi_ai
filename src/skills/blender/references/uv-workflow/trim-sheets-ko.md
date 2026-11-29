# 트림 시트

## 레이아웃 전략

모듈식 키트 전체에서 공유되는 단일 2048 또는 4096 텍스처:

```
[Top edge trim | Corner trim | Panel fill | Window frame | Damage variants | Bolts/rivets]
```

## UV 할당

- 트림 영역이 할당된 각 모듈 UV
- 모듈 전체에서 일관된 텍셀 밀도 유지
- 트림 영역 사이에 2~4px 여백을 남겨두세요

## 모델링 트림 지오메트리

- 베벨 프로파일은 트림 시트 단면과 일치합니다.
- 트림 UV 좌표를 사용하여 가장자리를 따라 돌출
- 모듈당 고유 트림 지리를 방지하고 UV 영역을 재사용합니다.

## 변형

| 방법 | 사용 |
|--------|-----|
| UV 오프셋 | 같은 트림, 다른 지역 |
| 정점 색상 | 새로운 질감이 없는 틴트 |
| 재질 인스턴스 | Roughness 변형 |

## 노트 내보내기

제작 개요에서 트림 시트 영역을 문서화합니다.

```
Region A (0.0–0.25 U): Wall panel standard
Region B (0.25–0.5 U): Wall panel damaged
Region C (0.5–0.75 U): Corner trim
Region D (0.75–1.0 U): Window surround
```
