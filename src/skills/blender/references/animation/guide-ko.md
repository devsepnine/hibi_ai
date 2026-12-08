# 애니메이션

걷기·달리기·대기 루프, 전투 동작, 기계와 카메라 애니메이션을 다룬다. 제약 조건, Graph Editor와 NLA를 사용해 게임용 클립을 준비한다.

키프레임을 정리하고 움직이는 동안 실루엣이 명확한지, 엔진으로 내보낸 클립이 정상인지 확인한다.

## 적용할 작업

- 캐릭터 이동, 걷기, 달리기, 유휴
- 전투 애니메이션
- 기계/소품 애니메이션
- 카메라 애니메이션
- 제약 조건이 있는 객체 애니메이션

## 작업 순서

```
Reference → Blocking → Breakdown → Splining → Polish
    → Cycle Validation → NLA Strip → Export
```

## 운동 Cycles

| 주기 | 주요 포즈 | 프레임, 30fps |
|-------|-----------|----------------|
| 걷기 | 콘택트, 다운, 패스, 업 × 2 | 24~32 |
| 실행 | 접촉, 운전, 비행, 회복 | 16~24 |
| 유휴 | 호흡, 체중 이동, 깜박임 | 60~120루프 |

명명: `AN_[Char]_[Action]_[Variant]`

## 애니메이션 원리, 적용

1. 타이밍, 간격을 통한 가중치
2. 호, 자연적인 사지 경로
3. 오버랩, 보조 모션 오프셋
4. 기대, 행동 전 준비
5. 과장, 스타일에 따라 다름, 스타일 가이드 참조

## 기계 애니메이션

- 본 변형에 대한 제약 조건 사용
- 힌지: 회전 제한 제약
- 피스톤: 늘이기 또는 위치 복사
- 기어: 동기화된 회전을 위한 드라이버
- 문: 빈 피벗 + 회전 키프레임

## 그래프 편집기 작업흐름

```
1. Block stepped keys (Constant interpolation)
2. Splining: Bezier with auto handles
3. Ease: Weighted handles for acceleration
4. Cycle: Copy first/last frame; verify loop seam
5. Clean: Remove redundant keys
```

## 게임 수출용 NLA

```
1. Action created and named per convention
2. Push down to NLA strip
3. Strip set to Repeat for cycles
4. Single strip active for export
5. Scale: 1.0; no NLA time remapping unless intentional
```

## 카메라 애니메이션

- 항상 부드러운 베지어 보간
- 급격한 방향전환을 피하세요
- 피사체 규모에 초점 거리를 맞추세요
- 카메라 흔들림: 현장 소음 모디파이어, 미묘함

## MCP 연동

1. 지원되는 경우 MCP를 통해 키프레임 삽입
2. 쿼리 작업 이름 및 프레임 범위
3. 내보내기 전에 본/객체 애니메이션 데이터가 있는지 확인
4. MCP를 통해 프레임 범위 설정
5. export-pipeline를 통해 리그로 애니메이션 내보내기

## 게임용 요구 사항

- [ ] 문서화된 루트 모션 결정, 내부 대 루트 모션
- [ ] 루프 솔기가 보이지 않음, 걷기/유휴/달리기
- [ ] 본 스케일 키프레임 없음, 엔진 문제
- [ ] 애니메이션 길이가 엔진 상태 머신과 일치합니다.
- [ ] 필요한 경우 별도의 액션 레이어에 있는 얼굴 애니메이션
- [ ] 프레임 속도: 기본값 30fps, 프로젝트 사양 확인

## 제약 조건

### 필수 작업
- 로코모션 참고 영상
- 스플라인 전에 계단식 모드로 차단
- 이름 작업 `AN_` 접두사
- 내보내기 전 테스트 사이클 루프
- 애니메이션 스타일을 아트 디렉션에 맞추세요

### 피해야 할 작업
- 유기적 움직임에 대한 선형 보간
- 리그 본에서 키프레임 크기 조정
- 지나치게 애니메이션적인 유휴 상태, 미묘한 것이 더 좋습니다.
- NLA에 할당된 작업 없이 내보내기
- 루트 모션 문서 건너뛰기

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 걷기 주기 분석 | [걷기 주기 분석](walk-cycle-ko.md) | 운동 |
| 전투 타이밍 | [전투 애니메이션 타이밍](combat-animation-ko.md) | 액션 게임 |

## 관련 지침

[rigging](../rigging/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md), [export-pipeline](../export-pipeline/guide-ko.md)

검색어 `animation`, `animate`, `walk cycle`, `run cycle`, `idle`, `combat`, `NLA`, `graph editor`, `keyframe`.
