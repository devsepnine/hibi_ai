# 공포 연출

Silent Hill, Resident Evil, Chilla's Art, Fear to Fathom 및 Iron Lung에서 영감을 받은 Blender 에셋의 심리적 공포 아트 디렉션입니다. 희박한 산업 환경, 아날로그 미학, 장력 중심 조명에 사용됩니다.

점프 겁에 대한 심리적 긴장. 환경 스토리텔링. 세부 사항이 적습니다. 산업 붕괴.

## 적용할 작업

- 공포 게임 환경과 소품
- 심리적 긴장 장면
- 아날로그/리미널 미학 에셋
- 산업 붕괴 설정
- 제한된 가시성 구성

## 디자인 철학

영감을 받은 작품: Fear to Fathom, Chilla's Art, Puppet Combo, Silent Hill, Resident Evil, Iron Lung

핵심 원칙:
1. 적을수록 많아지고, 부재는 긴장감을 조성한다
2. 익숙한 것이 틀리게, 미묘한 엉뚱함으로 인식되는 공간
3. 적처럼 빛이, 어둠이 숨어 있습니다. 빛이 불편하게 드러난다
4. 산업용 아날로그, CRT 스크린, 형광성 잡음, 콘크리트, 녹
5. 환경 서사, 전시가 아닌 사물을 통해 전달되는 이야기

## 시각적 언어

| 요소 | 공포치료 |
|---------|------------------|
| 건축 | 잔혹한, 제도적인, 반복적인 |
| 재질 | 얼룩진 콘크리트, 벗겨진 페인트, 녹, 누렇게 변한 플라스틱 |
| 조명 | 단일 소스, 깜박임, 저온 형광등 |
| 디테일 밀도 | 전경이 희박하고, 중간이 비어 있고, 배경이 가려져 있습니다. |
| 색상 | 채도가 낮고 약한 녹색, 차가운 블루스, 혈액 악센트가 적음 |
| 스케일 | 약간 잘못된 비율, 낮은 천장, 좁은 복도 |

## 모델링 지침

- 복도: 좁음, 밀실공포증이 있는 경우 1.2~1.5m
- 천장: 낮음, 2.2~2.4m 기관
- 문: 약간 크거나 작거나, 기괴함
- 세부 사항: 영웅의 상호작용 개체에 집중하세요. 벽은 대부분 맨손으로
- 손상: 물 얼룩 > 총알 구멍; 방치 > 파괴
- 기술: 80~90년대 아날로그, CRT 모니터, 테이프 레코더, 로터리 전화기

## 희소 세부 규칙

```
Foreground: 1–2 narrative objects (key, note, blood stain)
Midground: Architectural structure only
Background: Fog/darkness obscures incomplete geometry
```

어둠 속에서만 보이는 배경을 과도하게 모델링하지 마십시오.

## 조명, 공포

[lighting](../lighting/guide-ko.md)에 따라 다음 항목을 설정합니다.
- 높은 명암비, 최소 8:1 키:필
- 가시광선 메시, 전구, 형광등
- 깊이에 대한 체적 안개 필수
- 색온도 충돌: 따뜻한 내부 vs 차가운 외부
- 1~2개의 조명에서만 애니메이션을 깜박입니다.

## 시청각 동기화 포인트

디자인 지오메트리 지원:
- 길고 텅 빈 복도, 발자국 소리가 울려퍼진다
- 문이 천천히 열리는 여유 공간
- 코너 사각지대
- 거울/반사 배치

## 재질 팔레트

| 재질 | 매개변수 |
|----------|------------|
| 스테인드 콘크리트 | Roughness 0.9, 불포화 회색-녹색 |
| 페인트 벗겨짐 | 버텍스 컬러 마스크, 노출 콘크리트 아래 |
| 녹 금속 | Roughness 0.85, 진한 주황색-갈색 |
| 누렇게 변한 플라스틱 | 표면 약간, 따뜻한 노란색 |
| CRT 화면 | 방출: 녹색/인광체, 낮은 강도 |
| 피를 아껴서 | 진한 건조 적색, 거칠기 0.7 |

## 참조 무드 보드 목표

- 퇴근 후 텅 빈 학교 복도
- 버려진 의료시설
- 잠수함 내부, Iron Lung
- 가로등 하나뿐인 안개로 뒤덮인 거리
- TV 빛으로 빛나는 방 1개를 갖춘 아파트

## 폴리카운트 접근법

lowpoly-style 효율성으로 인한 공포의 이점:
- 단순한 지오메트리 + 강력한 조명 = 효과적인 공포
- 예산 조정은 lowpoly-style를 참조하세요.
- 지역에 절약된 예산 → lighting/volumetrics에 지출

## MCP 연동

1. MCP를 통해 희소 환경 레이아웃 구축
2. MCP를 통해 단일 소스 조명 배치
3. MCP를 통해 채도가 낮은 재질 할당
4. 카메라 MCP를 통해 시선과 사각지대 확인
5. 배경 컬렉션 로우 폴리 유지/안개 속에 숨겨짐

## 제약 조건

### 필수 작업
- 디테일보다 분위기를 우선시하라
- 불안정한 대안을 사용하여 읽기 쉬운 경로 디자인
- 환경 스토리텔링 개체를 아껴서 사용하세요.
- [lighting](../lighting/guide-ko.md)를 참고해 조명을 설정하세요.
- 플레이어 눈 높이 1.6m의 테스트 장면

### 피해야 할 작업
- 모든 표면을 지나치게 자세하게 묘사
- 조명도 밝음
- 도처에 점프 겁이 나는 곳
- 시대착오적인 의도가 아닌 이상 최신 스마트폰/기술
- 울창한 초목, 숲의 공포가 아닌 이상 제도적 분위기를 깨뜨림

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 환경 레이아웃 | [공포 레이아웃](horror-layouts-ko.md) | 레벨 블록아웃 |
| 아날로그 소품 | [아날로그 소품, 공포](analog-props-ko.md) | 소품 목록 |

## 관련 호러 팩
- `psx-horror-style`, `cosmic-eldritch-horror`, `body-horror-style`, `analog-found-footage-horror`
- `liminal-space-style`, `folk-horror-style`, `mascot-puppet-horror`, `dream-weirdcore-style`
- `indie-horror-aesthetics`

## 관련 지침

[lighting](../lighting/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [lowpoly-style](../lowpoly-style/guide-ko.md), [materials](../materials/guide-ko.md)

검색어 `horror`, `psychological horror`, `scary`, `Silent Hill`, `Resident Evil`, `Chilla's Art`, `Fear to Fathom`, `Iron Lung`, `creepy`, `unsettling`.
