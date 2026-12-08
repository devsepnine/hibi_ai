# 조명

삼점 조명, HDRI, 호러 조명, 볼류메트릭과 림 라이트를 사용해 게임이나 영상의 조명을 설계한다. 룩 개발과 장면 분위기를 조정할 때 적용한다.

조명으로 플레이어의 시선을 유도하고 프로젝트의 미술 방향을 뒷받침한다.

## 적용할 작업

- 장면 룩 개발
- 시네마틱 렌더링 및 포트폴리오 사진
- 공포스러운 분위기 설정
- 게임 조명 블록아웃, 베이크한 또는 동적
- HDRI 환경 설정

## 작업 순서

```
Art Direction → Key Light → Fill/Rim → Accent → Environment
    → Volumetrics → Color Grade Prep → Validation Renders
```

## 3점 조명

| 조명 | 목적 | 일반적인 설정 |
|-------|---------|---------------|
| 열쇠 | 1차 조명 | 위 45°, 옆 30° |
| 채우기 | 그림자 연화 | 반대 키, 1/2 ~ 1/4 강도 |
| 림 | 주제 분리 | 피사체 뒤, 밝은 가장자리 |

명명: `LGT_Key_Main`, `LGT_Fill_Soft`, `LGT_Rim_Back`

## 조명 유형

| 유형 | 사용 사례 |
|------|----------|
| 태양 | 옥외 지향성 |
| 면적 | 부드러운 스튜디오, 창문 |
| 스팟 | 손전등, 무대, 공포 |
| 포인트 | 전구, 발광 채우기 |

## 색온도

| 기분 | 켈빈 | RGB 약 |
|------|--------|------------|
| 촛불/따뜻함 | 1800K | 오렌지 |
| 텅스텐 | 3200K | 따뜻한 흰색 |
| 일광 | 5500K | 뉴트럴 화이트 |
| 흐림 | 6500K | 쿨 화이트 |
| 달빛 | 8000K+ | 블루 |

공포: 따뜻한 내부 텅스텐과 차가운 외부 달빛을 혼합합니다.

## HDRI 작업흐름

```
1. Select HDRI matching mood (overcast for horror, clear for hero)
2. Rotate to place brightest area as key
3. Adjust strength (0.5–2.0 typical)
4. Supplement with area lights for subject separation
5. Hide HDRI in background if using solid color/fog
```

## 공포 조명

[horror-style](../horror-style/guide-ko.md)를 참조하세요. 주요 기술:
- 고대비; 깊은 그림자
- 단일 소스 동기 부여, 하나의 가시 램프
- 강도 시 노이즈 모디파이어를 통해 깜박임
- 라이트 샤프트용 체적 포그
- 평평하고 균일한 조명을 피하세요

## 체적

```
World shader → Volume Scatter
Light → Volume contribution enabled
Density: 0.01–0.1 (subtle to heavy fog)
Anisotropy: 0.3–0.8 for visible light shafts
```

## 게임 대 영화

| 측면 | 게임 | 시네마틱 |
|--------|------|-----------|
| 라이트 카운트 | 최소한의 성능 | 무제한 |
| 베이크한 | 라이트맵 공통 | 경로 추적 |
| 동적 | 실시간 그림자 | 광선 추적 |
| 기분 | 게임플레이 가독성 | 예술적 자유 |

## MCP 연동

1. MCP를 통해 명명 규칙에 따라 조명 생성
2. MCP를 통해 색상, 강도, 각도 설정
3. MCP를 통해 세계 HDRI 구성
4. 쿼리 조명 수 및 유형
5. `COL_Lights` 컬렉션으로 구성

## 제약 조건

### 필수 작업
- 모든 광원, 눈에 보이는 설비 또는 논리적 소스에 동기를 부여하세요.
- 이름 조명 `LGT_[Role]_[Descriptor]`
- 게임플레이에 중요한 영역의 가독성 테스트
- 조명를 스타일 가이드, 호러, 현실감 등에 맞춰 매치해보세요.
- 지오메트리에서 조명 컬렉션을 분리합니다.

### 피해야 할 작업
- 방향이 없는 평평한 주변
- 과도한 조명 공포 장면
- 색온도 일관성 무시
- 목적 없이 조명을 배치하다
- 분위기 장면에 대한 볼륨 고려 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 공포 설정 | [공포 조명 설정](horror-lighting-setups-ko.md) | 공포 장면 |
| 시네마틱 리그 | [시네마틱 라이트 리그](cinematic-light-rigs-ko.md) | 포트폴리오 렌더링 |

## 관련 지침

[rendering](../rendering/guide-ko.md), [materials](../materials/guide-ko.md), [realistic-style](../realistic-style/guide-ko.md), [horror-style](../horror-style/guide-ko.md)

검색어 `lighting`, `light`, `HDRI`, `three point`, `rim light`, `volumetric`, `fog`, `mood`, `cinematic`, `horror lighting`.
