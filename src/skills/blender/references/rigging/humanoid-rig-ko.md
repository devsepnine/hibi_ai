# 휴머노이드 리그

## 게임용 최소 본 구성

```
root → spine_01 → spine_02 → spine_03 → neck → head
spine_03 → L/R clavicle → upper_arm → lower_arm → hand
root → L/R upper_leg → lower_leg → foot → toe
```

선택사항: 손가락, 3마디, 턱, 눈, 시선.

## IK 설정

| 체인 | IK 타깃 | 폴 타깃 |
|-------|-----------|-------------|
| 왼쪽 다리 | `foot.L` | `knee.L`, 앞쪽에 배치 |
| 오른쪽 다리 | `foot.R` | `knee.R` |
| 왼팔 | `hand.L` | `elbow.L` |
| 오른팔 | `hand.R` | `elbow.R` |

## 트위스트 본

깔끔한 변형을 위해 upper_arm/upper_leg를 위쪽 + 비틀기 + 아래쪽으로 분할:
- `upper_arm_twist`: 상단에서 33% 무게, 하단에서 66%

## 웨이트 페인팅 순서

1. 자동 가중치
2. 모두 정규화
3. 어깨와 엉덩이의 웨이트를 부드럽게 정리한다.
4. T자 포즈, 팔 올리고 웅크리기 테스트
5. 정점당 영향을 4로 제한

## 얼굴, 게임 최소

- `jaw` 뼈: 턱 열림
- `eye.L/R`: 깜박임, 크기 조정 또는 눈꺼풀 뼈 분리
- 대화 영웅을 위한 옵션 셰이프 키

## 내보내기

아마추어와 메시를 같은 FBX에 담는다. 변환을 적용하고 스케일 키프레임은 넣지 않는다.
