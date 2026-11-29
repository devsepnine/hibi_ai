# Unity 내보내기

Blender 에셋을 Unity로 내보내면서 스케일, 축, 재질, 휴머노이드와 일반 리그, LOD와 충돌체 임포트를 확인한다.

최신 워크플로에서는 GLB나 GLTF를 우선 검토하고 기존 애니메이션 파이프라인에는 FBX를 사용한다. 변환, 재질, LOD와 충돌체를 함께 검사한다.

## 적용할 작업

- 에셋을 Unity로 배송
- 휴머노이드 캐릭터 내보내기
- 조립식 지향 메시 분할 및 LOD

## 사전 점검

1. `asset-optimization` PASS
2. LOD가 필요한 경우 `lod-pipeline`
3. 물리학이 필요한 경우 `collision-proxy`
4. 변환을 적용합니다. 올바른 피벗

## 권장 형식

| 케이스 | 형식 |
|------|--------|
| 정적 메시 현대 | GLB |
| 애니메이션/인간형 | FBX |
| 단순 소품 | GLB 또는 FBX |

## 변환 기본값

```
Unit: Meters (Unity 1 unit = 1m)
Forward: -Z (Blender) → verify in Unity
Scale Factor: 1.0 (fix if model tiny/huge)
```

## 재질

- Unity 워크플로와 일치하는 단일 재질 슬롯을 선호합니다.
- GLTF의 금속 거칠기
- FBX 옆에 텍스처를 삽입하거나 제공하세요.
- 재료 이름을 `MAT_`로 일관되게 지정

## 캐릭터

- 프로젝트당 T-pose 또는 A-pose
- 원점에서 루트 본; 엉덩이가 올바르게 배치됨
- 휴머노이드: 본 이름 지정 지우기; 테스트 아바타 매핑
- 필요할 때 애니메이션을 별도의 클립으로 내보내기

## LOD 및 충돌

- LOD 그룹 이름 지정: `SM_Name_LOD0..N` 또는 Unity LOD 그룹 메시
- 충돌: 프록시의 볼록 메시 또는 Unity 기본 콜라이더
- FBX 규칙을 사용하는 경우 UCX 스타일 이름 지정은 `collision-proxy`를 참조하세요.

## Unity에서 확인

- [ ] 규모 대 참조 큐브
- [ ] 피벗/조립식 배치
- [ ] 노멀 / 접선
- [ ] 재질 할당됨
- [ ] LOD 전환
- [ ] 애니메이터 클립, 있는 경우

## 제약 조건

### 필수 작업
- 내보내기 전 검증
- 사용된 문서 배율 인수
- 완료를 선언하기 전에 가져오기를 한 번 테스트해 보세요.

### 피해야 할 작업
- 프로젝트 규칙 없이 FBX 설정을 가정합니다.
- 사용하지 않은 하이 폴리 LOD를 프리팹에 남겨두세요

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| Unity 체크리스트 | [Unity 가져오기 체크리스트](unity-checklist-ko.md) | 해당 작업 시 |
| Unity 재질 | [Unity 재질 참고 사항](unity-materials-ko.md) | 해당 작업 시 |

## 관련 지침

[export-pipeline](../export-pipeline/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [materials](../materials/guide-ko.md)

검색어 `Unity`, `Unity export`, `Unity FBX`, `Unity GLTF`, `humanoid`, `Unity materials`, `Unity LOD`, `Unity collision`.
