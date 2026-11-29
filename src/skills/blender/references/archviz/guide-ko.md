# 건축 시각화

실제 규모, 카메라 구성, PBR 재질 및 MCP를 통한 스틸/animation 전달을 통해 내부/외부를 위한 Blender의 건축 시각화

실제 규모의 아키텍처. 카메라를 청소하세요. 믿을 수 있는 재질. 배달 스틸.

## 적용할 작업

- 실내/외 건축 프리젠테이션
- 부동산 스타일의 스틸과 간단한 연습
- 공간용 재질/lighting 룩 개발

## 작업 순서

```
CAD/scale check → Greybox → Final modeling → Materials
  → Cameras → Lighting (HDRI + practicals) → Render → Comp
```

## 규모 및 모델링

- 사양이 존재하는 경우 밀리미터 단위의 정확도
- 직선 수직; 보이는 가장자리에서 제어되는 베벨
- 별도의 유리, 프레임, 가구 컬렉션

## 카메라

- 수직 수정, 필요할 때 외부로 이동
- 24~35mm 내부 공통; 의도하지 않는 이상 극단적인 넓이는 피하세요.
- 사용 `camera-cinematography`

## 조명

- 외장/창 조명용 HDRI
- 메시 조명과 같은 실용적인 램프
- 소프트 GI; 스타일이 지정되지 않은 한 게임 스타일의 단일 키를 사용하지 마세요.

## 배송

- 고해상도 스틸; 구성 요소에 대한 선택적인 깊이/미스트
- 노출광택용 `compositing`
- 개정을 위해 계층화된 EXR 유지

## 제약 조건

### 필수 작업
- 실제 규모를 조기에 검증
- 경사가 심하기 전에 카메라를 잠그세요
- 유리/IOR를 그럴듯하게 유지

### 피해야 할 작업
- 영웅 건축 시각화 플레이트의 게임 대표성 바로가기
- 과포화 재질

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 건축시각 카메라 | [건축 촬영 카메라](archviz-camera-ko.md) | 해당 작업 시 |
| 건축 시각화 조명 | [건축 시각화 조명](archviz-lighting-ko.md) | 해당 작업 시 |

## 관련 지침

[environment-artist](../environment-artist/guide-ko.md), [materials](../materials/guide-ko.md), [lighting](../lighting/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [rendering](../rendering/guide-ko.md), [compositing](../compositing/guide-ko.md), [lookdev](../lookdev/guide-ko.md)

검색어 `archviz`, `architectural visualization`, `interior render`, `exterior render`, `real estate render`, `architecture viz`.
