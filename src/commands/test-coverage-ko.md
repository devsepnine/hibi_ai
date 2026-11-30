---
description: Analyze test coverage and generate tests for under-covered files. Apply coverage thresholds and waivers from tdd-workflow.
allowed-tools: Bash, Read, Write, Edit
model: haiku
effort: low
---

# 테스트 커버리지

대상 파일마다 `tdd-workflow`의 등급과 민감 경로 기준을 확인한다. 면제가 적용되면 사유, 대체 검사, 기대 결과와 관찰 결과를 기록한다. 대체 검사가 실패하면 해당 동작을 미충족으로 보고한다. 모든 대상이 면제되면 대체 검사 결과로 보고를 마친다.

커버리지가 필요한 파일에는 프로젝트의 커버리지 명령을 실행하고, 실행되지 않은 새 파일도 수집 대상에 포함한다. 파일별 결과를 해당 기준과 대조하고, 미달한 파일에서 누락된 요구 동작의 결과를 검증하는 테스트를 추가한다. 같은 명령으로 다시 측정해 테스트 결과와 측정한 파일의 전후 수치를 보고한다. 필요한 측정값을 얻을 수 없으면 파일과 원인을 명시한다.
