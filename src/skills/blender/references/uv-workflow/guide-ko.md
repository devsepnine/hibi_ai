# UV 전개

메시의 심, UV 패킹, 텍셀 밀도, UDIM, 라이트맵 UV와 모듈형 UV 배치를 설정해 텍스처 제작과 엔진 내보내기를 준비한다.

잘 보이지 않는 모서리에 심을 두고 표면의 텍셀 밀도를 일정하게 맞춘다.

## 적용할 작업

- 토폴로지가 잠긴 후, 텍스처링 전
- 모듈형 키트 UV 아틀라스 계획
- 라이트맵 UV 채널 설정
- 주요 에셋을 위한 UDIM 워크플로

## 작업 순서

```
UV Planning → Seam Marking → Unwrap → Texel Density Check
    → Pack → Mirror/Overlap Decision → Lightmap UV (if needed) → Validation
```

## 솔기 배치 규칙

솔기 위치:
- 머리 뒤, 척추 중심선
- 팔 안쪽, 다리 안쪽
- 턱 밑, 물체의 아래쪽
- 하드 서피스의 패널 가장자리, 구조 솔기
- 옷/겹침 아래 숨겨진 부분

다음 위치에 솔기를 놓지 마십시오.
- 얼굴, 정면
- 주요 게임플레이에 보이는 표면
- 관절센터 변형, 인근 숨은 부위로 이동

## 텍셀 밀도

**공식:** `Texel Density = Texture Resolution / UV Island Size in UV space`

눈에 보이는 표면 전반에 걸친 목표 일관성:

| 에셋 계층 | 대상 TD, px/m |
|------------|------------------|
| 주요 피사체 | 512~1024px/m |
| 표준 | 256~512px/m |
| 배경 | 128~256px/m |

아틀라스를 공유하는 모듈식 키트 조각에 동일한 밀도를 사용합니다.

## 풀기 방법

| 방법 | 사용 시기 |
|--------|----------|
| 스마트 UV 프로젝트 | Quick 블록아웃 UV 전용 |
| 액티브 쿼드 팔로우 | UV, 도로, 팔다리 제거 |
| 큐브 프로젝트 | 박시 하드 서피스 |
| 라이트맵 팩 | 라이트맵 채널 |
| 수동 솔기 + 풀기 | 생산 기본값 |

## UV 포장

- 마진: 0.002 ~ 0.01 UV 장치, 엔진에 따라 다름
- 포장 효율성을 극대화하기 위해 아일랜드를 회전시킵니다.
- 재질 ID에 의한 그룹 섬
- UV 공간에서 관련 섬을 서로 가깝게 유지하십시오.
- 제작에는 UVPackmaster 또는 기본 팩을 사용하십시오.

## 미러링된 UV

- 대칭 문자에 대한 UV 미러링, 텍스처 공간 절약
- 엔진에 고유한 베이킹이 필요한 경우 미러링된 아일랜드를 약간 오프셋합니다.
- 객체 이름 지정에 미러링된 절반 표시: `_L` / `_R` 메시, 별도인 경우

## UDIM 작업흐름

단일 4K 텍스처를 초과하는 주요 에셋의 경우:
- 타일 1001: 머리
- 타일 1002: 몸통
- 타일 1003: 팔다리
- 제작 개요의 문서 타일 할당

## 라이트맵 UV

두 번째 UV 채널 요구 사항:
- 겹치는 섬 없음
- 일관된 텍셀 밀도 덜 중요
- 라이트 블리드 방지를 위해 마진을 0.02+로 늘림
- 텍스처 UV와 별도로 포장

## 모듈형 UV 아틀라스

```
1. Plan shared atlas resolution (2048/4096)
2. Assign UV islands per module to atlas regions
3. Trim sheet regions for repeating detail
4. Vertex color variation for module differentiation
5. Document atlas layout for texture artist
```

## MCP 연동

1. 지원되는 경우 MCP를 통해 솔기 표시
2. MCP를 통해 언래핑 실행
3. UV 아일랜드 개수 및 팩 효율성 쿼리
4. MCP를 통해 UV 채널 할당
5. 의도적인 미러를 제외하고 UV가 겹치지 않는지 확인합니다.

## 검수 항목

- [ ] 의도하지 않은 UV 중첩 없음
- [ ] 눈에 보이는 표면에서 일관된 텍셀 밀도
- [ ] 게임플레이 각도에 숨겨진 솔기
- [ ] 0~1 내의 UV 아일랜드 또는 UDIM 타일 할당
- [ ] 필요한 경우 라이트맵 채널 분리
- [ ] 팩 효율성 > 75%

## 제약 조건

### 필수 작업
- 최종 모델링 전에 UV를 계획하고 UV 요구 사항에 따른 토폴로지를 계획합니다.
- 텍셀 밀도 일관성 유지
- 논리적 구성 가장자리의 이음새 숨기기
- 베이크한 조명 파이프라인을 위한 라이트맵 UV 생성
- 모듈형 키트용 문서 아틀라스 레이아웃

### 피해야 할 작업
- 최종 생산 UV로 스마트 UV 프로젝트
- 미러링되지 않은 경우 고유한 표면 세부 사항에 UV가 겹치는 경우
- 동일한 에셋 계층에서 일관되지 않은 텍셀 밀도
- 면 또는 주요 가시 표면의 이음새
- 포장 마진 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 텍셀 밀도 계산 | [텍셀 밀도](texel-density-ko.md) | 주요 에셋 |
| 시트 다듬기 | [트림 시트](trim-sheets-ko.md) | 모듈형 키트 |

## 관련 지침

[texture-workflow](../texture-workflow/guide-ko.md), [materials](../materials/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md)

검색어 `UV`, `unwrap`, `seam`, `texel density`, `UV pack`, `UDIM`, `lightmap UV`, `UV layout`.
