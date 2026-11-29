# Godot 내보내기

Blender 에셋을 Godot로 내보낼 때 GLTF나 GLB 형식을 우선 고려한다. MCP를 통해 스케일, 재질, 애니메이션 클립과 충돌 형태를 확인한다.

노드 계층을 정리하고 Godot가 읽을 수 있는 재질과 애니메이션을 준비한다.

## 적용할 작업

- 메시/애니메이션을 Godot 4.x로 배송
- GLB 단일 파일 소품 및 문자
- 단순 충돌 동반자

## 사전 점검

1. `asset-optimization` PASS
2. 변환을 적용합니다. Y-up 친화적인 계층 구조
3. 재질 금속 거칠기 호환

## 형식

| 케이스 | 형식 |
|------|--------|
| 기본값 | GLB |
| 편집 가능한 사이드카 텍스처 | GLTF 별도 |

## 설정

```
Format: GLB
+Y Up
Apply Modifiers: ON (when final)
Animation: include when needed
```

## 계층 구조

- 루트가 비어 있거나 장면 루트의 이름이 지정된 개체
- 쓸모없는 빈 공간을 피하십시오
- GLB에서 충돌 전용 메시 이름 끝에 `-colonly`를 붙이면 정적 삼각형 충돌체가, `-convcolonly`를 붙이면 볼록 충돌체가 생성된다. 예를 들어 상자의 볼록 충돌 메시 이름은 `CrateProxy-convcolonly`로 지정한다.

## 재질

- Principled BSDF → GLTF PBR
- 이미지를 압축하거나 상대 경로를 일관되게 유지하세요.
- 의도한 곳에서만 방출

## 애니메이션

- NLA 또는 클립으로 내보낸 작업
- 이름 작업 `AN_[Clip]`
- 사용된 경우 루트 모션이 문서화됨

## Godot에서 확인

- [ ] 스케일
- [ ] 재질 가져오기
- [ ] 애니메이션 라이브러리
- [ ] 가져온 StaticBody3D와 그 아래의 CollisionShape3D를 확인한다

## 제약 조건

### 필수 작업
- 프로젝트에 달리 명시되지 않는 한 GLB를 선호합니다.
- 가져오기를 한 번 테스트해 보세요.
- [명명 규칙](../shared/naming-conventions-ko.md)와 일관된 이름을 유지하세요

### 피해야 할 작업
- 내보내지 않는 블렌더 전용 셰이더 노드에 의존

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| Godot 체크리스트 | [Godot 가져오기 체크리스트](godot-checklist-ko.md) | 해당 작업 시 |

## 관련 지침

[export-pipeline](../export-pipeline/guide-ko.md), [lod-pipeline](../lod-pipeline/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [materials](../materials/guide-ko.md)

검색어 `Godot`, `Godot export`, `Godot GLTF`, `Godot GLB`, `Godot materials`, `Godot animation`.
