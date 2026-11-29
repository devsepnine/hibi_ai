# 아이소메트릭

전략 게임과 디오라마에 사용할 등각 카메라를 설정하고, 실제 게임 화면에서 타일의 실루엣을 확인한다.

## 적용할 작업

- 전략 / 시뮬레이션 / 도시 건설 에셋
- 아이소메트릭 디오라마 렌더링
- 직교 카메라로 에셋을 보여 주는 대표 렌더

## 카메라 설정

```
Camera type: Orthographic
Euler XYZ: X = 54.7356°, Y = 0°, Z = 45°
Scale: frame subject with padding for UI
CAM_Iso_[Shot]
```

프로젝트에서 이각 투영을 지정했다면 그 각도를 사용한다. 같은 키트의 모든 에셋에 카메라 각도를 일관되게 적용한다.

## 에셋 규칙

1. ISO 각도에서 먼저 읽을 수 있으며 원근감 있는 영웅 카메라가 아닙니다.
2. 타일 풋프린트, 문서 셀 크기, 예: 1×1, 2×2
3. 높이 선명도, 혼동 없는 수직 읽기
4. 가장자리 대비, 접지면과 분리됨
5. 조밀한 맵을 위한 LOD, 원거리 타일이 더 저렴함

## 모델링

- 지상 FPS 보기에서만 보이는 세부 사항을 피하십시오.
- 강력한 상단/측면 평면
- 키트 표준에 따라 타일 모서리 또는 중앙에 앵커 피벗

## 프리젠테이션

- 디오라마 공통 소프트 키 + 쿨 필
- 약간의 AO / 리프트용 그라운드 섀도우
- 포트폴리오용 `compositing` 등급 옵션

## 제약 조건

### 필수 작업
- 세트의 카메라 각도 잠금
- 문서 타일 크기 및 피벗 규칙
- 게임 직교 스케일에서 가독성 확인

### 피해야 할 작업
- ISO에서는 세부적인 밑면이 보이지 않습니다.
- 이유 없이 투시 카메라를 ISO 키트에 혼합

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| ISO 카메라 | [ISO 카메라](iso-camera-ko.md) | 해당 작업 시 |
| 타일 발자국 | [타일 발자국](tile-footprints-ko.md) | 해당 작업 시 |

## 관련 지침

[camera-cinematography](../camera-cinematography/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [lowpoly-style](../lowpoly-style/guide-ko.md), [scene-assembly](../scene-assembly/guide-ko.md), [rendering](../rendering/guide-ko.md)

검색어 `isometric`, `iso camera`, `diorama`, `strategy game`, `tile asset`, `orthographic iso`, `city builder view`.
