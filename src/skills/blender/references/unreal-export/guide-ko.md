# Unreal 내보내기

Unreal Engine용 FBX를 준비할 때 스케일, LOD, UCX 충돌체, 소켓, 재질과 스켈레탈 메시 작업을 확인한다.

센티미터 기준 크기를 확인하고 LOD와 소켓 이름, UCX 충돌체를 Unreal 규칙에 맞춘다.

## 적용할 작업

- 정적 메시 또는 골격 메시 ~ Unreal
- UCX/UBX 충돌 내보내기
- LOD 체인 가져오기
- 게임플레이를 위한 소켓/피벗 설정

## 사전 점검

1. `asset-optimization` PASS
2. `lod-pipeline` LOD0-N의 경우
3. UCX 메시용 `collision-proxy`
4. 규모를 적용합니다. 의도된 UE 원점에서 피벗

## 스케일 노트

프로젝트의 FBX 단위 변환 설정을 적용한다. Blender에서 길이 1 m인 기준 모서리가 Unreal에서 100 cm인지 확인한다.

## FBX 기본값, 정적

```
Selected Objects
Apply Scalings: FBX All
Forward: -Z Forward
Up: Y Up
Mesh: ON
Smoothing: Face
```

## UE의 명명

| 유형 | 패턴 |
|------|---------|
| 정적 메시 | `SM_Name` |
| 골격 | `SK_Name` |
| 해골 | `SKEL_Name` |
| LOD | `SM_Name_LOD0` … |
| 충돌 | `UCX_SM_Name_01` |
| 소켓용 Empty | `SOCKET_SM_Name_01` |

## 충돌

- 복잡한 메시 콜라이더보다 볼록한 UCX 조각을 선호합니다.
- 렌더 메시 `SM_Crate`와 볼록 충돌 메시 `UCX_SM_Crate_01`을 같은 FBX에 내보낸다.
- 참조 `collision-proxy`

## 골격

- 필요한 경우 UE 마네킹 중심 비율
- 루트 본; 남은 Blender 변형 남은 음식 없음
- 필요한 경우 모프 타겟 내보내기, 셰이프 키

## Unreal에서 확인

- [ ] 규모, 문 ~200cm, 문자 ~180cm
- [ ] 충돌 와이어프레임
- [ ] LOD가 자동 감지됨
- [ ] 재질 / 텍스처 샘플링
- [ ] 소켓 변환

## 제약 조건

### 필수 작업
- 알려진 치수 테스트로 규모 확인
- 볼록 충돌 메시의 이름은 `UCX_`로 시작한다
- 가져온 후 LOD 및 재질 검증

### 피해야 할 작업
- 물리 액터에 대한 충돌 계획 없이 내보내기
- 문서화되지 않은 혼합 장치 시스템

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| Unreal 체크리스트 | [Unreal 가져오기 체크리스트](unreal-checklist-ko.md) | 해당 작업 시 |
| UCX 이름 지정 | [UCX 명명](ucx-naming-ko.md) | 해당 작업 시 |

## 관련 지침

[export-pipeline](../export-pipeline/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [materials](../materials/guide-ko.md)

검색어 `Unreal`, `UE5`, `UE4`, `Unreal export`, `UCX`, `Unreal LOD`, `skeletal mesh`, `Unreal FBX`, `socket`.
