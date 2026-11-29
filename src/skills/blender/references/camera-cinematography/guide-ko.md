# 카메라와 촬영

Blender에서 프레이밍, 렌즈, 구도, 카메라 애니메이션을 설계한다. 기본 렌더 설정을 넘어 숏의 시각적 의도를 정할 때 사용한다.

렌즈와 카메라 이동을 선택한 이유가 화면에서 드러나도록 한다.

## 적용할 작업

- 목적에 맞는 영화 스틸 및 턴테이블
- 애니메이션 카메라 이동, 돌리, 크레인, 궤도, 휴대용
- 레퍼런스 카메라와 렌즈 느낌이 일치함
- 룩 개발 및 포트폴리오의 샷 레이아웃

## 작업 순서

```
Shot intent → Camera + target empty → Lens/FOV → Composition
  → Focus/DoF → Move (if animated) → Viewport check → Render/comp
```

## 이름 규칙

- `CAM_[Shot]_[Angle]`
- `EMPTY_CamTarget_[Shot]`
- 컬렉션: `COL_Cameras`

## 렌즈 가이드

| 느낌 | 초점, FF 동등 | 메모 |
|------|------------------|-------|
| 폭넓은 구축 | 18~28mm | 왜곡; 시계 가장자리 |
| 스토리/제품 | 35~50mm | 자연적인 |
| 초상화 / 영웅 | 85~135mm | 압축 |
| 텔레드라마 | 150mm+ | 평평한 공간 |

센서 핏과 해상도는 FOV에 영향을 미치며 의도적으로 카메라 센서를 설정합니다.

## 구성 체크리스트

- [ ] 실루엣으로 읽을 수 있는 주제
- [ ] 헤드룸/리드룸 의도적
- [ ] 동기 부여가 없는 한 지평선 수준
- [ ] 전경 / 중간 / 배경 심도
- [ ] 가장자리의 접선 병합 방지

## 카메라 애니메이션

| 이동 | 사용 |
|------|-----|
| 궤도 | 제품/캐릭터 쇼케이스 |
| 돌리 인 | 공개/긴장 |
| 크레인 | 규모/설립 |
| 휴대용 소음 | 다큐멘터리/호러 불안 |
| 잠겨 있음 | Archviz / 제품 순도 |

카메라 애니메이션 + 대상 비어 있음; 느린 이지인/아웃을 선호합니다.

## DoF

- 기본 주제에 초점이 비어 있음
- 스타일을 위한 F-스톱: 영웅을 위한 얕음, 환경을 위한 더 깊은
- Eevee에서 미리보기; 필요한 경우 Cycles에서 최종

## 제약 조건

### 필수 작업
- 카메라 및 대상 이름 지정
- 가로 세로 비율을 게재에 맞게 일치
- 이동 시작, 중간, 끝 부분의 프레이밍 확인

### 피해야 할 작업
- 의도하지 않은 모든 샷의 기본 50mm
- 동기 부여가 없으면 FOV를 격렬하게 애니메이션화하십시오.
- 프레임 밖으로 중요한 실루엣 자르기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 렌즈 및 구성 | [렌즈 및 구성](lens-and-composition-ko.md) | 해당 작업 시 |
| 카메라 이동 라이브러리 | [카메라 이동 라이브러리](camera-move-library-ko.md) | 해당 작업 시 |
| Dof 가이드 | [DoF 가이드](dof-guide-ko.md) | 해당 작업 시 |

## 관련 지침

[rendering](../rendering/guide-ko.md), [lighting](../lighting/guide-ko.md), [animation](../animation/guide-ko.md), [compositing](../compositing/guide-ko.md), [lookdev](../lookdev/guide-ko.md)

검색어 `camera`, `cinematography`, `lens`, `framing`, `composition`, `shot`, `dolly`, `orbit`, `focal length`, `depth of field`, `camera animation`.
