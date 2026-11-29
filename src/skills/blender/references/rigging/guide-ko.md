# 리깅

캐릭터나 소품에 애니메이션을 넣기 전에 아마추어, IK와 FK, 제약 조건, 웨이트 페인팅, 드라이버를 설정한다. MCP를 사용해 얼굴과 기계식 리그도 구성할 수 있다.

의도한 동작에서 메시가 자연스럽게 변형되는지 확인하고 대상 엔진이 읽을 수 있는 본 계층을 만든다.

## 적용할 작업

- 캐릭터/생물 변형 리그
- 기계적 제약 리그
- 얼굴 표정 리그
- 소품 리그, 문, 차량, 무기
- 애니메이션 작업 전

## 작업 순서

```
Skeleton Design → Bone Placement → Hierarchy → Constraints/IK
    → Weight Painting → Deformation Test → Export Prep
```

## 아마추어 이름 규칙

접두사: `ARM_[AssetName]`
본: `[side]_[region]_[name]`, 예를 들어, `L_arm_upper`, `spine_01`, `jaw`

## 본 계층

```
ARM_Character
├── root
├── spine_01 → spine_02 → spine_03
│   ├── L_clavicle → L_arm_upper → L_arm_lower → L_hand
│   └── R_clavicle → R_arm_upper → R_arm_lower → R_hand
├── L_leg_upper → L_leg_lower → L_foot → L_toe
└── R_leg_upper → R_leg_lower → R_foot → R_toe
```

## IK와 FK

| IK 적용 | FK 적용 |
|--------|--------|
| 다리, 접지 접촉 | 척추, 유연한 호 |
| 팔, 손 배치 | 어깨의 후속 움직임 |
| 발 위치 고정 | 손가락 디테일 |
| 기계적 도달 범위 | 채찍/꼬리 모션 |

다리에는 IK, 척추에는 FK를 쓰고 게임 캐릭터의 팔은 두 방식 사이를 전환할 수 있게 한다.

## 제약 조건

| 제약 조건 | 사용 |
|------------|-----|
| IK | 사지 위치 |
| Copy Rotation | 기계적 동기화 |
| Limit Rotation | 관절 범위 |
| Stretch To | 촉수, 피스톤 |
| Child Of | 무기 부착/분리 |
| Shrinkwrap | 접지 접촉, 주의 깊게 사용 |

## 웨이트 페인팅

```
1. Automatic weights as starting point only
2. Clean weights: normalize per vertex (max 4 influences)
3. Smooth problematic areas (shoulders, hips)
4. Test extreme poses: T-pose, arms up, crouch, jaw open
5. Gradient weights at joints — no hard 1.0/0.0 at bend center
```

## 기계식 리그

- 제어 핸들로 사용되는 빈 개체
- 웨이트 페인팅 대신 제약 조건
- 힌지 제한은 실제 관절 범위와 일치합니다.
- 상위 계층은 기계 조립을 미러링합니다.

## 페이셜 리그

| 접근 | 사용 사례 |
|----------|----------|
| 뼈 기반 | 게임 캐릭터 |
| 셰이프 키 | 시네마틱스, 대화 |
| 하이브리드 | 영웅 게임 캐릭터 |

최소 게임 얼굴 표정: 턱 벌리기, L/R 깜박임, 눈썹 위/아래.

## 드라이버

- 기어 회전 동기화
- 자동 눈꺼풀 깜박임
- 무기 재장전 메커니즘
- 절차적 안테나/와이어 모션

## MCP 연동

1. MCP를 통해 아마추어 생성
2. 메시를 아마추어에 자동 웨이트로 페어런팅한다.
3. 본 개수 및 계층 구조 쿼리
4. 지원되는 경우 MCP를 통해 가중치 그룹을 검증합니다.
5. [내보내기 지침](../export-pipeline/guide-ko.md)에 따라 아마추어와 메시를 함께 내보낸다.

## 변형 테스트 포즈

- T 포즈 / A 포즈, 바인드 포즈
- 양팔을 끝까지 들어 올린 자세
- 깊게 웅크리기
- 목을 끝까지 돌린 자세
- 턱이 활짝 열려 있는 캐릭터

## 제약 조건

### 필수 작업
- 리토폴로지 완료 후 리그
- 본 이름을 일관되게 정한다.
- 게임용 메시의 버텍스당 본 영향을 최대 4개로 제한한다.
- 애니메이션 이전에 극한 변형 테스트
- 애니메이터를 위해 리그 조작 방법을 문서화한다.

### 피해야 할 작업
- 정리 없는 자동 가중치, 주요 에셋
- 바인드 포즈에서 본 스케일 조정
- 토폴로지가 검증되기 전의 리그
- 팔다리의 IK 폴 타겟 건너뛰기
- 문서 없이 다중 루트 본 혼합

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 휴머노이드 리그 | [휴머노이드 리그](humanoid-rig-ko.md) | 캐릭터 |
| 기계식 리그 | [기계식 리그](mechanical-rig-ko.md) | 소품, 차량 |

## 관련 지침

[animation](../animation/guide-ko.md), [character-artist](../character-artist/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md)

검색어 `rig`, `rigging`, `armature`, `bone`, `IK`, `FK`, `weight paint`, `constraint`, `facial rig`, `driver`.
