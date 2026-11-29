# 복셀

블록 그리드 모델링, 제한된 팔레트, 청크 친화적인 에셋을 갖춘 Blender용 복셀 및 Minecraft 인접 아트 디렉션입니다.

블록 그리드 언어. 제한된 팔레트. 청크 친화적인 형태.

## 적용할 작업

- 마인크래프트 인접/복셀 게임 에셋
- 최종 스타일로서의 블록아웃 미학
- 그리드 스냅 소품 및 문자

## 기본 원칙

1. 그리드 스냅, 명시적인 복셀 크기에 대한 점유, 예: 0.1 / 1.0m
2. 대각선 유기 경사, 큐브 및 계단식 형태 없음
3. 팔레트 아틀라스, 몇 가지 색상; 읽을 수 있는 블록
4. 계단을 통한 실루엣, 부드러운 곡선이 아님
5. 청크 모듈성, 타일 크기에 맞는 조각

## 작업 순서

```
Choose voxel size → Block occupancy → Merge cubes
  → Palette materials → Optional GN instance → Export
```

## 모델링 팁

- 큐브에서 시작하세요. 불리언 합집합 / 거리에 따른 병합
- 캐릭터: 계단식 사지, 클리어 헤드 블록
- 세분화 표면을 피하고 복셀 언어를 깨뜨립니다.
- 부드러운 블록에서 변환하는 경우에만 블록에 다시 메쉬를 적용합니다.

## 재질

- 평면 색상 또는 가장 가까운 이웃 텍스처
- 아틀라스 선호
- 글로우 블록의 방출을 아껴서

## 대 lowpoly-style

- `lowpoly-style`는 불규칙한 낮은 트리스/PS1 바이브를 허용합니다.
- `voxel-style`는 그리드 점유 미학을 강화합니다.

## 제약 조건

### 필수 작업
- 복셀 크기를 간략하게 선언
- 지속적으로 스냅
- 팔레트를 작게 유지

### 피해야 할 작업
- 의도적인 유리가 아닌 이상 블록 가장자리를 숨기는 부드러운 셰이딩
- 유기적인 조각 디테일

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 복셀 그리드 | [복셀 격자 규격](voxel-grid-ko.md) | 해당 작업 시 |
| 복셀 캐릭터 | [복셀 캐릭터](voxel-characters-ko.md) | 해당 작업 시 |

## 관련 지침

[lowpoly-style](../lowpoly-style/guide-ko.md), [environment-artist](../environment-artist/guide-ko.md), [materials](../materials/guide-ko.md), [geometry-nodes](../geometry-nodes/guide-ko.md)

검색어 `voxel`, `Minecraft`, `blocky`, `cube world`, `pixel voxel`, `grid block`, `chunk`.
