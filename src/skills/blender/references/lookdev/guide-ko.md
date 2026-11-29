# 룩 개발

재질, 조명과 카메라를 조절하며 뷰포트 캡처를 비교해 셰이딩을 검증한다.

같은 구도에서 비교를 반복하고 의도한 표면 특성이 보이면 작업을 마친다.

## 적용할 작업

- 내보내기/포트폴리오 전에 에셋 셰이딩 마무리
- 턴테이블/그레이 셰이더 체크
- 재질 참조 일치
- 의도적으로 `materials` 및 `lighting` 브리징

## 작업 순서

```
Clay/grey pass → Base materials → Neutral light rig
  → Beauty light → Screenshot → Gap list → Iterate (≤3–5)
  → Optional grade → QA
```

## 표준 리그

| 리그 | 사용 |
|-----|-----|
| 중립 3점 | 재질를 공정하게 평가하세요 |
| HDRI 스튜디오 | 상품/캐릭터 |
| 현장 장면 조명 | 최종 맥락 |

재사용 가능한 `COL_Lookdev_Lights` + `CAM_Lookdev_*`를 유지하세요.

## 체크리스트

- [ ] 그레이스케일에서 읽은 값
- [ ] 믿을 수 있는 반사 거칠기
- [ ] 가장자리에 빛이 들어오다, 베벨/노멀
- [ ] 방출 제어
- [ ] 양식화되지 않은 경우 순수한 검정색/순백색 트랩이 없습니다.
- [ ] 제공된 경우 참조 팔레트와 일치합니다.

## 반복 규칙

각 패스: 하나의 주요 변수, 재질 OR 조명 OR 카메라를 변경한 다음 스크린샷을 찍습니다.

## 제약 조건

### 필수 작업
- 형태가 불확실할 때 멋진 질감 이전에 회색 통과
- 각 반복마다 스크린샷 캡처
- 배송 전 `qa-review`에 전달

### 피해야 할 작업
- 러프니스 맵에서만 모델링 문제 수정
- 간격 목록이 없는 무한 조정 루프

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 룩 개발 리그 | [룩 개발 리그](lookdev-rig-ko.md) | 해당 작업 시 |
| 룩 개발 체크리스트 | [룩 개발 체크리스트](lookdev-checklist-ko.md) | 해당 작업 시 |

## 관련 지침

[materials](../materials/guide-ko.md), [lighting](../lighting/guide-ko.md), [rendering](../rendering/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [compositing](../compositing/guide-ko.md), [qa-review](../qa-review/guide-ko.md)

검색어 `lookdev`, `look development`, `shading review`, `material lighting loop`, `turntable`, `asset presentation`.
