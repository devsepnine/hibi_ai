# 탈것

MCP를 통해 Blender에서 비율, 패널 흐름 및 게임 LOD 인식을 갖춘 자동차, 트럭, 항공기, 선박, 보트, 기계 및 운송 에셋에 대한 전용 차량 모델링

비례 구동 차량. 명확한 신체 언어. 제조 패널 흐름. 엔진 지원 LOD.

## 적용할 작업

- 자동차, 트럭, 자전거, 항공기, 보트, 선박
- 기계 및 대형 기계식 보행기
- 대중교통/산업용 차량
- 차량 작업이 일반 hard-surface에 따라 진행되어서는 안되는 경우

## 디자인 원칙

1. 비례 블록아웃 우선, 휠베이스, 캐빈, 대량 배분
2. 중심선 대칭, 초기 대칭; 손상/마모에 대해서만 파손
3. 패널 흐름, 이음매는 스탬프/조립된 구조를 따릅니다.
4. 기능적 가독성, 조명, 흡입구, 도어, 휠을 명확하게 읽을 수 있음
5. 별도의 시스템, 차체, 바퀴, 유리, 인테리어, 조명을 객체로

## 작업 순서

```
Ortho refs → Chassis blockout → Body volumes → Wheel/suspension
  → Panel breaks → Booleans/cutters → Bevels → Glass/lights
  → Interior (LOD-aware) → UVs → Materials → LODs → Collision → Export
```

## 블록아웃 체크리스트

- [ ] 전체 길이/너비/높이 고정
- [ ] 바퀴 크기와 자세가 정확함
- [ ] 캐빈/캐노피 실루엣 판독 가능
- [ ] 지상고는 의도적
- [ ] 대칭축 확립

## 개체 분할, 게임

| 개체 | 왜? |
|--------|-----|
| `SM_Vehicle_Body` | 메인 쉘 |
| `SM_Vehicle_Wheel_*` | 스핀/스티어 |
| `SM_Vehicle_Glass` | 투명성/정렬 |
| `SM_Vehicle_Light_*` | 방출형 재질 |
| `SM_Vehicle_Interior` | 먼 LOD에서 컬링 |

## LOD 지침

| LOD | 초점 |
|-----|-------|
| LOD0 | 전체 패널, 보이는 경우 내부 |
| LOD1 | 단순화된 패널, 마이크로 제거 |
| LOD2 | 본체 + 바퀴 + 유리만 |
| LOD3 | 임포스터/초저선체 |

생성 및 검증에는 `lod-pipeline`를 사용하십시오.

## 충돌

- 주요 볼륨당 단순한 볼록 껍질
- 물리 기반인 경우 휠 캡슐/실린더가 분리됩니다.
- 참조 `collision-proxy`

## 제약 조건

### 필수 작업
- 패널 디테일 전 비율 잠금
- 애니메이션할 때 바퀴를 별도의 개체로 유지
- LOD 및 몸체와의 충돌 계획

### 피해야 할 작업
- 외부 실루엣 이전의 디테일 내부
- 커터 컬렉션이 없는 부울 혼돈
- 게임 차량의 모든 시스템을 위한 단일 병합 메시

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 비율 블록아웃 | [차량 비율 블록아웃](proportion-blockout-ko.md) | 해당 작업 시 |
| 차량 개체 분할 | [차량 개체 분할](vehicle-object-split-ko.md) | 해당 작업 시 |
| 차량 로드 타겟 | [차량 LOD 타겟](vehicle-lod-targets-ko.md) | 해당 작업 시 |

## 관련 지침

[hard-surface](../hard-surface/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md), [materials](../materials/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md)

검색어 `vehicle`, `car`, `truck`, `aircraft`, `plane`, `ship`, `boat`, `mech`, `tank`, `motorcycle`, `transit`, `chassis`, `bodywork`.
