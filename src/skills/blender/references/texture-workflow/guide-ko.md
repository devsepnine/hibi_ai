# 텍스처 제작과 베이크

텍스처 아틀라스, AO·곡률·노멀·러프니스 맵 베이크, 데칼과 텍스처 메모리 최적화를 다룬다.

하이 폴리의 디테일을 텍스처 세트에 베이크하고 메모리 사용량과 엔진용 출력 형식을 확인한다.

## 적용할 작업

- 베이킹 조각 디테일을 노멀 맵로
- 모듈형 키트용 텍스처 아틀라스 제작
- PBR 텍스처 세트 생성
- 데칼 배치 및 블렌딩
- 텍스처 메모리 최적화

## 작업 순서

```
High/Low Poly Setup → Cage Setup → Bake Maps → Composite
    → Atlas Pack → Engine Format Export → Validation
```

## 표준 PBR 텍스처 세트

| 지도 | 형식 | 메모 |
|-----|--------|-------|
| 기본 색상 | sRGB PNG | 임베디드 AO 없음 |
| 노멀 | 선형 PNG | 엔진이 지정하지 않는 한 OpenGL 규칙 |
| 거칠기 | 선형 PNG | 단일 채널 |
| 금속성 | 선형 PNG | 단일 채널 |
| AO | 선형 PNG | 기본 색상이 아닌 셰이더로 곱하기 |
| 높이 | 선형 PNG | 선택적 시차 |
| 방출광 | sRGB PNG | 마스크 기반 |
| ORM 포장됨 | 선형 PNG | R=AO, G=Roughness, B=Metallic, Unreal |

명명: [명명 규칙](../shared/naming-conventions-ko.md)당 `T_[Asset]_[Map]`

## 베이크 설정

```
1. Low-poly mesh with UVs (active)
2. High-poly mesh (sculpt or detail) — selected
3. Cage extrusion: 0.01–0.05m (adjust per asset scale)
4. Ray distance: match cage
5. Bake margin: 16px minimum
6. Anti-aliasing: enabled
```

## 베이크에 매핑

| 지도 | 원본 | 우선순위 |
|-----|--------|----------|
| 노멀 | 높음→낮음 | 필수 |
| AO | 높거나 낮음, 캐비티 | 필수 |
| 곡률 | 높은 조각 | 마스크를 착용하세요 |
| 위치 | 높음 | 선택사항, 블렌딩 |
| 두께 | 지하 메시 | 캐릭터 |

## 텍스처 아틀라스 전략

모듈형 키트는 하나의 아틀라스를 공유합니다.
```
1. All modules UV'd to shared 0–1 or UDIM space
2. Bake each module to atlas regions
3. Trim sheet areas for repeating detail
4. Single material references atlas
5. Document region map for artists
```

## 데칼

- 표면에 투영된 데칼 메시
- 별도의 UV 채널 또는 아틀라스 영역
- 알파 마스크를 통한 블렌드
- 엔진의 데칼 오버드로 제한

## 메모리 최적화

| 기술 | 절약 |
|-----------|---------|
| ORM 포장 | 텍스처 3개 → 1개 |
| 공유 아틀라스 | N 재질 → 1 텍스처 |
| 숨겨진 표면의 낮은 해상도 | 50%+ 메모리 |
| 엔진의 BC 압축 | 4:1 또는 6:1 |
| 시트 다듬기 | 에셋 전체에서 세부정보 재사용 |

## 해결 지침

[폴리카운트 예산](../shared/polycount-budgets-ko.md) 텍스처 섹션을 참조하세요.

## MCP 연동

1. MCP를 통해 베이크 객체 설정
2. 지원되는 경우 MCP를 통해 베이크 설정 구성
3. MCP를 통해 베이크한 이미지 내보내기
4. MCP를 통해 베이크한 텍스처를 재질에 할당
5. 쿼리 텍스처 수 및 해상도

## 검수 항목

- [ ] 노멀 맵 올바른 방향, 엔진 테스트
- [ ] 베이크에는 UV 이음새가 표시되지 않습니다.
- [ ] 기본 색상으로 베이크한가 아닌 AO
- [ ] 최종 텍스처에서 일관된 텍셀 밀도
- [ ] 예산 내에서 텍스처 해상도
- [ ] 규칙에 따라 이름이 지정된 파일
- [ ] sRGB 대 선형이 올바르게 할당됨

## 제약 조건

### 필수 작업
- 조각품 폐기 전 베이크 하이 폴리 디테일
- 깨끗한 일반 베이킹에는 케이지를 사용하세요.
- 엔진 효율을 위한 ORM 팩
- 대상 엔진에서 노멀 맵 방향 테스트
- 모듈러 키트용 문서 아틀라스 영역

### 피해야 할 작업
- 복잡한 형상에 케이지가 없는 베이크
- 기본 색상에 AO 포함, PBR 표준
- LOD 정당화 없이 텍스처 예산 초과
- 일관되지 않은 노멀 맵 규칙을 사용하세요.
- 베이크 설정에서 마진 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 베이크 문제 해결 | [베이크 문제 해결](bake-troubleshooting-ko.md) | 베이크 아티팩트 |
| ORM 포장 | [ORM 포장](orm-packing-ko.md) | Unreal/Unity 내보내기 |

## 관련 지침

[uv-workflow](../uv-workflow/guide-ko.md), [materials](../materials/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md)

검색어 `texture`, `bake`, `normal map`, `AO`, `curvature`, `roughness`, `metallic`, `height`, `atlas`, `decal`, `emission`.
