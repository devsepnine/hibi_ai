---
name: blender
description: "3D 모델링·렌더링"
---

# Blender

단일 작업은 [전문 지침 목록](references/index-ko.md)에서 해당 문서를 연다. 예를 들어 뼈대를 만들 때는 [리깅](references/rigging/guide-ko.md), 기존 에셋을 Godot로 옮길 때는 [Godot 내보내기](references/godot-export/guide-ko.md)를 읽는다. 여러 분야가 필요한 새 에셋은 [제작 디렉터 지침](references/blender-director/guide-ko.md)에서 작업 순서와 전문 지침을 선택한다.

1. 이미지를 재현할 때는 실루엣, 비율, 카메라 각도와 조명을 기록한다. 카메라를 맞춘 뒤 표면 디테일을 추가한다. [레퍼런스 이미지 재현 절차](references/shared/reference-image-match-ko.md)
2. 편집 전에 현재 장면과 사용 가능한 Blender MCP 도구를 확인한다. 되돌리기 어려운 모디파이어를 적용하기 전에는 원본 메시를 보존한다. 연결할 수 없으면 요청에 맞는 계획이나 실행 가능한 `bpy` 스크립트를 제공하고 Blender에서 수행할 단계를 명시한다. [MCP 작업 절차](references/shared/mcp-integration-ko.md) · [연결 방법](references/shared/blender-mcp-setup-ko.md)
3. 장면에서 결과를 확인한다. 뷰포트 캡처나 렌더 결과를 레퍼런스와 비교한다. 엔진용 에셋은 대상 엔진 지침에 따라 크기, 축, 재질과 애니메이션을 확인하고 실제로 수행한 임포트 검사를 보고한다. [납품 전 검수](references/shared/validation-checklist-ko.md)

Blender Skills v1.3.0을 바탕으로 구성했다. [가져온 원본 버전](https://github.com/arjun988/blender-skills/tree/904f095d8f36a6e72adaebb08d07f884a074743d) · [MIT 라이선스](assets/LICENSE)
