# 장면 조립

MCP를 통한 컬렉션, 연결, 재정의, 스트리밍 친화적 구성 및 세트 어셈블리를 갖춘 Blender의 대규모 장면 레이아웃

확장 가능한 레이아웃. 컬렉션을 삭제하세요. 큰 세트에 대한 연결/재정의.

## 적용할 작업

- 레벨, 디오라마, 영화 세트
- 모듈형 키트를 공간에 조립하기
- 라이브러리 연결/컬렉션 인스턴스
- 팀 장면의 아웃라이너 구조

## 작업 순서

```
Block layout (greybox) → Modular assemble → Set dressing
  → Lighting volumes → Cameras → QA pass → Optimize visibility
```

## 컬렉션 구조

```
COL_Layout
COL_Modular_Geo
COL_SetDressing
COL_Lights
COL_Cameras
COL_FX
COL_Collision
COL_Trash / COL_Ref
```

## 연계 전략

| 접근 | 언제 |
|----------|------|
| 컬렉션 인스턴스 | 반복되는 모듈러 조각 |
| 라이브러리 링크 + 재정의 | 장면 전반에 걸쳐 공유 주요 에셋 |
| 추가 | 일회성 소유권 이전 |

반복되는 키트에는 비파괴적인 연결을 선호합니다.

## 레이아웃 규칙

1. 그레이박스 규모 및 탐색 우선
2. 모듈형 키트의 그리드에 스냅
3. 옷을 입는 동안 무거운 컬렉션을 숨기세요
4. 세계 원점을 의미 있게 유지하고 레벨 0을 유지하세요.

## 성능 위생

- 인스턴스 반복 메시
- 보이지 않는 인테리어를 골라보세요
- 게임 중심인 경우 별도의 스트리밍 볼륨
- 모든 중복에서 고유한 높은 재질 방지

## 작업 인계

- 드레싱 → `set-dressing`
- 기분 → `lighting` + 스타일 가이드
- 게이트 → `qa-review`

## 제약 조건

### 필수 작업
- 컬렉션 계층 구조를 조기에 설정
- 최종 드레싱 전 그레이박스
- 카메라 및 조명 그룹 이름 지정

### 피해야 할 작업
- 장면 컬렉션의 모든 것을 덤프합니다.
- 필요 없이 자연스럽게 라이브러리 재정의 적용
- 인스턴스화 대신 영웅 메시 복제

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 컬렉션 템플릿 | [장면 컬렉션 템플릿](collection-template-ko.md) | 해당 작업 시 |
| 재정의 연결 | [연결 및 재정의](linking-overrides-ko.md) | 해당 작업 시 |

## 관련 지침

[environment-artist](../environment-artist/guide-ko.md), [set-dressing](../set-dressing/guide-ko.md), [blender-modeler](../blender-modeler/guide-ko.md), [lighting](../lighting/guide-ko.md), [qa-review](../qa-review/guide-ko.md)

검색어 `scene assembly`, `layout`, `linking`, `library override`, `collection instance`, `level layout`, `set assembly`, `outliner organization`.
