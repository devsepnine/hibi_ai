# 건물 발전기

## 파라메트릭 입력

| 입력 | 유형 | 예 |
|-------|------|---------|
| 층수 | 정수 | 3~20 |
| 바닥_높이 | 플로트 | 3.0m |
| 폭 | 플로트 | 8.0m |
| 깊이 | 플로트 | 12.0m |
| window_rows | 정수 | 2~4 |
| 종자 | 정수 | 재현 가능한 변형 |

## 노드 스택 패턴

```
Footprint (mesh plane) → Extrude Mesh (floors)
    → Set Position (window cuts via index selection)
    → Instance Window Module on selected faces
    → Set Material Index
    → Realize Instances (for export)
```

## 창 절단 패턴

```
Subdivide face grid → Delete random faces (seed-driven)
    → Inset remaining → Extrude inward
```

## 지붕 변형

스위치 노드 그룹 입력:
- `flat`, 윗면 돌출
- `pitched`, 에지 분할 + 회전
- `parapet`, 낮은 벽 둘레 돌출

## 출력 구조

게임 키트의 모듈당 별도 개체:
- `SM_Env_Building_Wall_Module`
- `SM_Env_Building_Window_Module`
- `SM_Env_Building_Roof_Module`

## 성능

내보내기 전에 깨닫고 소멸하세요. 배경 건물의 최대 Floor_count입니다.
