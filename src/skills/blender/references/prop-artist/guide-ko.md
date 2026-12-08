# 소품

가구, 도구, 가정용품, 키트배시 부품 및 읽기 쉬운 게임 소품에 대한 일상적이고 영웅적인 소품 모델링. hard-surface가 너무 공상과학/기계적이며 에셋이 접지된 소품인 경우에 사용합니다.

접지되고 판독 가능한 소품. 먼저 실루엣. 실제 규모. Kitbash 친화적인 부품.

## 적용할 작업

- 가구, 공구, 용기, 전자제품, 가정용품
- 히어로 인터랙티브 소품 및 배경 세트 드레싱 피스
- 키트배시 라이브러리, 핸들, 브래킷, 패널, 패스너
- hard-surface 공상과학 언어가 잘못되었다고 느낄 때

## 디자인 원칙

1. 실제 규모, 사람에 대한 측정, 문 2.0~2.1m, 의자 좌석 ~0.45m
2. 실루엣 가독성, 게임 카메라 거리에서 읽기
3. 마모 계층, 접촉 가장자리가 더럽습니다. 보호된 얼굴 클리너
4. 부품 로직, 재료나 LOD가 다른 별도의 메시
5. 필요에 따라 피벗 정확성, 바닥 접촉, 그립, 힌지 또는 소켓

## 작업 순서

```
Reference → Scale blockout → Primary volumes → Secondary forms
  → Edge bevels → Wear/damage → UVs → Materials → Optimize → Export
```

## 소품 계층

| 계층 | 삼각형, 가이드 | 세부정보 | 사용 |
|------|--------------|--------|-----|
| 주요 피사체 | 2천~8천 | 전체 베벨, 독특한 마모 | 인터랙티브, 클로즈업 |
| 표준 | 500~2천 | 깔끔한 양식, 공유 매트 | 미드그라운드 |
| 배경 | 100~500 | 블록 형태, 아틀라스 매트 | 원거리/밀도 드레싱 |

## 키트배시 규칙

- 부품 이름 `SM_KB_[Category]_[Part]`
- 논리적 연결 지점에서 원본 유지
- 모듈형 크기, 0.05 / 0.1 / 0.25m 그리드 선호
- 컬렉션: `COL_Kitbash_[Set]`

## 재질 지침

- 고유한 재질를 제한합니다. 가능한 경우 아틀라스
- 엔진에 필요한 경우 별도의 유리/방출/불투명
- 알베도 먼지뿐만 아니라 거칠기/AO를 통한 마모

## 작업 인계

- UV → `uv-workflow`
- 봐 → `materials` / `lookdev`
- 배치 → `set-dressing`
- 선박 → [asset-optimization](../asset-optimization/guide-ko.md) → [export-pipeline](../export-pipeline/guide-ko.md) 또는 엔진 내보내기 지침

## 제약 조건

### 필수 작업
- 세부화하기 전에 실제 규모 설정
- 의도적으로 피벗 배치
- 소품 계층을 카메라 거리와 일치시킵니다.

### 피해야 할 작업
- 지나치게 유쾌한 일상 물건
- 평범한 소품에서 공상과학 패널 언어를 사용하세요.
- 상호작용 가능 항목에 대한 충돌 계획 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 소품 계층 | [소품 계층 및 예산](prop-tiers-ko.md) | 해당 작업 시 |
| 키트배시 라이브러리 | [키트배시 라이브러리 사양](kitbash-library-ko.md) | 해당 작업 시 |
| 매일 소품 체크리스트 | [매일 소품 체크리스트](everyday-prop-checklist-ko.md) | 해당 작업 시 |

## 관련 지침

[blender-modeler](../blender-modeler/guide-ko.md), [hard-surface](../hard-surface/guide-ko.md), [materials](../materials/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md)

검색어 `prop`, `props`, `furniture`, `chair`, `table`, `bottle`, `tool`, `kitbash`, `household`, `everyday object`, `hero prop`, `set prop`.
