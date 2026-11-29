# 거리별 디테일 단계

MCP를 통해 Blender의 게임 메시에 대한 전용 LOD 생성, 이름 지정, 화면 크기 대상 및 검증

의도적인 LOD 체인. 실루엣을 유지합니다. 감소를 검증합니다.

## 적용할 작업

- LOD0-N이 필요한 게임 에셋
- 모듈형 키트용 배치 LOD
- Unity/Unreal/Godot 내보내기 전

## 작업 순서

```
Approve LOD0 → Generate LOD1..N → Fix silhouette breaks
  → Naming → Screen-size table → Export verify
```

## 일반적인 예산, 가이드

| LOD | 삼각형 대 LOD0 | 유지하다 |
|-----|--------------|------|
| LOD0 | 100% | 전체 세부정보 |
| LOD1 | 40~60% | 주요형태 |
| LOD2 | 15~30% | 실루엣 |
| LOD3 | 5~10% | Blob/임포스터 후보 |

에셋 중요도와 카메라별로 조정하세요.

## 생성 방법

1. Decimate, 평면형/접기, 빠른 소품
2. 수동 리토포 로우, 주요 캐릭터/차량
3. 인테리어/소형 부품, 차량, 건물 삭제
4. 디테일이 텍스처로 이동해야 하는 경우 LOD0 → 낮음에서 법선을 굽습니다.

## 이름 규칙

```
SM_Asset_LOD0
SM_Asset_LOD1
SM_Asset_LOD2
```

컬렉션: `COL_LODs_[Asset]`

## 검수 항목

- [ ] 의도한 거리에서 실루엣이 일치함
- [ ] 큰 구멍 없음 / 반전된 노멀
- [ ] UV는 여전히 유효하거나 리베이크됩니다.
- [ ] LOD 전체에서 일관된 재질 슬롯
- [ ] 셰이더에 필요한 정점 색상/UV가 보존됩니다.
- [ ] LOD 전환 계획, 화면 크기 %

## 화면 크기 스타터

| LOD | 화면 크기, UE와 유사한 가이드 |
|-----|-----------------------------|
| LOD0 | 1.0, 0.5 |
| LOD1 | 0.5, 0.25 |
| LOD2 | 0.25, 0.1 |
| LOD3 | 0.1, 0.0 |

## 제약 조건

### 필수 작업
- 폴리 감소 전 실루엣 보호
- LOD0를 정보 소스로 유지
- 생산 개요에 예산 문서화

### 피해야 할 작업
- 인식할 수 없을 때까지 맹목적인 학살
- 이유 없이 LOD 전체에서 다른 재질 슬롯 수를 계산합니다.

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 로드 예산 | [LOD 예산 표](lod-budgets-ko.md) | 해당 작업 시 |
| 로드 검증 | [LOD 검증](lod-validation-ko.md) | 해당 작업 시 |

## 관련 지침

[asset-optimization](../asset-optimization/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md), [unity-export](../unity-export/guide-ko.md), [unreal-export](../unreal-export/guide-ko.md), [collision-proxy](../collision-proxy/guide-ko.md)

검색어 `LOD`, `LODs`, `level of detail`, `decimate`, `LOD0`, `LOD1`, `impostor`, `screen size`.
