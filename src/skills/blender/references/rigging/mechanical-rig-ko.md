# 기계식 리그

## 제약 우선 접근 방식

기계식 에셋은 웨이트 페인팅에 대한 제약 조건을 사용합니다.

| 조인트 종류 | 제약 조건 |
|------------|------------|
| 힌지도어 | 회전 제한, 단일 축 |
| 피스톤 | 위치 복사, Y만 + 늘이기 |
| 기어트레인 | 드라이버, 비율에 따른 회전동기 |
| 슬라이딩 패널 | 위치 제한, 축 1개 |
| 유압 | 늘이기 + 거리 제한 |

## 빈 제어 계층

```
CTRL_Root (empty)
├── CTRL_Hinge_Main (empty at pivot)
│   └── SM_Door_Panel (child)
├── CTRL_Piston (empty)
│   └── SM_Piston_Rod (child)
└── SM_Static_Frame
```

애니메이터는 빈 공간에 애니메이션을 적용합니다. 지오메트리는 다음과 같습니다.

## 기어비 드라이버

```python
# Example: driver on gear B rotation
# gear_b.rotation_euler[2] = gear_a.rotation_euler[2] * (-teeth_a / teeth_b)
```

## 내보내기

- 엔진이 제약 조건을 지원하지 않는 경우 베이크 시각적 변환
- 또는 컨트롤이 비어 있을 때 키를 누른 작업으로 내보내기
- 애니메이터를 위한 문서 관리 체계

## 이름 규칙

컨트롤의 경우 `CTRL_` 접두사가 붙은 뼈/빈 공간이 있는 `ARM_[Asset]_Mech`, 변형의 경우 `DEF_`, 있는 경우
