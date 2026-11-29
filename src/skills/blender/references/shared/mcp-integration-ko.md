# Blender MCP 연동 규칙

Blender MCP를 사용할 수 있는 경우 수동 UI 단계를 설명하는 대신 MCP를 통해 작업을 실행하세요.

클라이언트에 맞춰 서버를 설정한다. Cursor는 `.cursor/mcp.json`, Claude Code는 `.mcp.json`을 사용한다. [Blender MCP 연결 방법](blender-mcp-setup-ko.md)

도구별 기능과 `bpy` 대체 방법은 [Blender MCP 도구 목록](mcp-tools-ko.md)에서 확인한다.

## 우선순위

1. Blender 작업 전에 MCP 도구 설명자를 확인하세요.
2. 필수 매개변수에 대한 도구 스키마 읽기
3. MCP 도구를 통해 실행
4. MCP 장면 쿼리를 통해 결과 검증
5. MCP에 기능이 부족한 경우에만 UI 지침으로 대체

## MCP 우선 작업

| 작업 | MCP 접근 방식 |
|------|--------------|
| 객체 생성 | MCP 오브젝트 생성 도구 사용 |
| 지오메트리 수정 | MCP 메시 편집 도구 사용 |
| 모디파이어 적용 | MCP 모디파이어 도구 사용 |
| UV 작업 | 지원되는 경우 MCP UV 도구 사용 |
| 재질 | MCP를 통해 재질 생성/할당 |
| 컬렉션 | MCP로 장면 계층 정리 |
| 내보내기 | MCP 내보내기 도구 사용 |
| 검증 | MCP로 장면 통계 조회 |

## 실행 프로토콜

```
1. List available MCP tools for Blender server
2. Read schema for each tool before calling
3. If reference image attached → reference-analysis-template-ko.md BEFORE step 4
4. Plan operation sequence (non-destructive first)
5. Execute step-by-step with validation between steps
6. get_viewport_screenshot after camera, materials, lighting phases
7. Report object names, counts, and metrics after each phase
```

## 참조 이미지 MCP 루프

사진을 일치시키는 경우:

| 단계 | MCP 도구 |
|------|----------|
| 기준선 | `get_viewport_screenshot` |
| 장면 점검 | `execute_blender_code`, 경계, 재질, 컬렉션 |
| 카메라 / 지오메트리 / 재질 / 조명 | `execute_blender_code` |
| 패스 비교 | `get_viewport_screenshot` 또는 bpy를 통해 스틸 렌더링 |
| 저장 | `execute_blender_code` → `bpy.ops.wm.save_mainfile` |

전체 작업 흐름 및 안티 패턴은 [레퍼런스 이미지 재현 절차](reference-image-match-ko.md)를 참조하세요.

## MCP를 통한 장면 구성

에셋을 생성할 때 즉시 다음을 설정하십시오.

```
Scene Root
├── COL_Reference
├── COL_Blockout
├── COL_HighPoly
├── COL_LowPoly
├── COL_Collision
├── COL_Lights
└── COL_Export
```

접두사 명명: [명명 규칙](naming-conventions-ko.md) 참조

## 비파괴적 기본값

- 파괴적인 작업 전에 복제본 생성
- 백업 컬렉션을 삭제하지 않고 숨긴 상태로 유지하세요
- 다운스트림 작업에 필요한 경우가 아니면 내보내기 단계에서만 모디파이어를 적용하십시오.
- 계획 출력에 모디파이어 스택 문서화

## 검증 쿼리

주요 단계 후에 MCP를 통해 쿼리합니다.

- 개체 수 및 이름
- 객체당 다각형/삼각형 수
- 재질 수
- 컬렉션 멤버십
- 원점/피벗 위치
- 신청 상태 변환

## 오류 처리

MCP 호출이 실패하는 경우:
1. 오류 메시지를 완전히 읽으십시오
2. Blender가 실행 중이고 MCP가 연결되어 있는지 확인하십시오.
3. 객체/메시 이름이 장면 상태와 일치하는지 확인
4. 수정된 매개변수로 다시 시도하세요.
5. 실패한 작업을 자동으로 건너뛰지 마세요.

## 안티 패턴

- ❌ "Tab을 눌러 편집 모드로 들어간 다음..."
- ❌ MCP를 실행할 수 있는 경우 긴 UI 연습
- ❌ 쿼리 없이 장면 상태 가정
- ❌ 백업 없이 파괴적 적용
- ❌ 유효성 검사 없이 내보내기

## 폴백 모드

Blender MCP를 사용할 수 없는 경우:
- 간결한 기획 및 사양 제공
- 사용자가 실행할 수 있는 Python `bpy` 스크립트 출력
- 수동 검증을 위한 검증 체크리스트 포함
- 완전 자동화를 위해 MCP가 필요한 단계에 유의하세요.
