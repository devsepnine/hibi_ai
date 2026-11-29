# 애니메이션풍

하드 컬러 브레이크, 툰 셰이더, 깔끔한 실루엣, 애니메이션 비율 언어를 갖춘 Blender용 애니메이션 및 셀 셰이딩 아트 디렉션입니다.

색상이 깨지기 쉽습니다. 깔끔한 실루엣. 셀 셰이딩. 애니메이션 비율 언어.

## 적용할 작업

- 애니메이션/셀 음영 문자 및 소품
- 툰 셰이더 룩 개발
- 소프트하지 않은 하드한 그림자 그래픽의 모습 PBR

## 기본 원칙

1. 평평한 톤 영역, 재료당 최대 2~4개의 값 단계
2. 하드 섀도우 터미네이터, 그래픽 모양으로 반사
3. 라인/실루엣 선명도, 자유형 또는 반전 선체 옵션
4. 비율 언어, 눈, 모발 덩어리, 단순화된 해부학
5. 팔레트 규율, 제한된 색상; 액센트를 드물게 사용하다

## 셰이딩 접근 방식

| 방법 | 사용 |
|--------|-----|
| 확산형 셰이더 Toon / ColorRamp | 빠른 Eevee/Cycles 툰 |
| 방출 + 램프 | 그래픽이 꺼진 영역 |
| Freestyle / 그리스 펜슬 라인 | 윤곽 |
| 거꾸로 선체를 굳히다 | 두꺼운 윤곽선 |

## 모델링 노트

- 보조 양식을 단순화합니다. 머리카락이 덩어리로 뭉쳐서
- 색상이 깨지는 부분에 지원이 필요한 주름
- 플랫 셰이딩와 싸우는 시끄러운 마이크로 디테일 방지

## 조명

- 그래픽 섀도우용 단일 클리어 키
- 분리를 위한 림 옵션
- 의도하지 않는 한 무겁고 부드러운 GI 세탁을 피하세요.

## 대 stylized-style

- `stylized-style` = 광범위한 NPR / 손으로 그린
- `anime-style` = 셀 나누기, 애니메이션 비율, 툰 스택

## 제약 조건

### 필수 작업
- 한계값 단계
- 실루엣을 아이코닉하게 유지하세요
- 툰 조명로 조기에 테스트해보세요

### 피해야 할 작업
- 기본 모습으로 전체 PBR 거칠기 노이즈
- 셀 나누기를 녹이는 표면 위

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| Cel 셰이더 설정 | [Cel 셰이더 설정](cel-shader-setup-ko.md) | 해당 작업 시 |
| 애니메이션 비율 | [애니메이션 비율 노트](anime-proportion-ko.md) | 해당 작업 시 |

## 관련 지침

[stylized-style](../stylized-style/guide-ko.md), [materials](../materials/guide-ko.md), [rendering](../rendering/guide-ko.md), [character-artist](../character-artist/guide-ko.md), [compositing](../compositing/guide-ko.md)

검색어 `anime`, `cel shade`, `toon shader`, `anime style`, `hard shadows`, `manga`, `Japanese animation look`.
