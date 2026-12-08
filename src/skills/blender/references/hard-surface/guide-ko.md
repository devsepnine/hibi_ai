# 하드 서피스 모델링

Blender에서 기계, 산업용 소품과 SF 에셋의 하드 서피스를 모델링한다. 불리언, 베벨, 패널 분할과 표면 디테일을 관리한다.

제조 방식에 따라 이음새와 큰 형태를 설계하고, 모디파이어 스택을 정리한 상태로 MCP에서 작업한다.

## 적용할 작업

- 공상 과학 콘솔, 우주선, 산업 장비
- 무기, 차량, 로봇 공학, 군사 소품
- 패널, 통풍구, 볼트가 포함된 기계 어셈블리
- 선명한 가장자리, 부울, 모따기가 필요한 모든 에셋

## 디자인 원칙

1. 기본 양식이 먼저 형성되고 실루엣은 멀리서 읽습니다.
2. 제조 논리, 패널 파손은 건설 이음새를 따릅니다.
3. 표면 계층, 1차 > 2차 > 3차 > 마이크로, 그리블
4. 기능적 가독성, 모든 형태는 목적을 암시합니다
5. 가장자리 일관성, 디테일 계층당 균일한 경사 폭

## 작업 순서

```
Reference → Scale Blockout → Primary Volumes → Panel Breaks
    → Boolean Cuts → Bevel Pass → Weighted Normals
    → Greebles (instanced) → UV Planning → Materials
```

## 불리언 작업 순서

```
1. Block primary forms (no booleans yet)
2. Create cutter objects on separate collection COL_Booleans
3. Apply scale on all operands
4. Boolean Difference/Union — keep LIVE
5. Fix intersection artifacts with manual cleanup if needed
6. Bevel AFTER boolean in modifier stack
7. Apply booleans only at export prep
```

부울 규칙:
- `SM_Cutter_[Feature]`라는 커터 개체
- 기계적 작업에는 정확한 솔버를 선호합니다.
- 적절한 토폴로지 없이 곡면에 부울을 사용하지 마세요.
- 백업으로 첫 번째 부울 앞에 메시를 복제합니다.

## 베벨 작업흐름

| 세부 계층 | 베벨 폭 | 세그먼트 |
|-------------|-------------|----------|
| 기본 모서리 | 0.005~0.02m | 2 ~ 3 |
| 패널라인 | 0.001~0.003m | 1 대 2 |
| 마이크로 디테일 | 0.0005~0.001m | 1 |

- 선택적 베벨링을 위해 베벨 웨이트 또는 가장자리 표시를 사용하십시오.
- 베벨 이후 가중 노멀 모디파이어, 날카롭게 유지: 30°
- 복잡한 에셋에서 전체 메시를 균일하게 베벨하지 마십시오.

## 패널라인

비파괴적인 기술을 선호합니다.
1. 삽입된 면 + 약간 안쪽으로 돌출
2. 평면 패널의 칼 절단
3. 얇은 커터 박스가 있는 부울
4. 먼 패널에 대한 노멀 맵 세부 정보

패널 라인 배치 위치:
- 구조적 경계
- 접근 해치, 정비 지점
- 재질 전환
- 제조 솔기 위치

## 그리블

- 인스턴스 작은 세부 사항 메시; 영웅이 아니면 독특한 모델을 만들지 마세요.
- 컬렉션: `COL_Greebles`
- 쉬운 전환을 위해 그리블를 별도의 메시에 유지
- 예산: 그리블는 폴리카운트를 지배해서는 안 됩니다.
- 분산형 그리블에는 배열 + 무작위 변환 사용

## 하드 엣지 관리

```
Sharp edges → Mark Sharp or Bevel Weight = 1.0
Soft transitions → Bevel Weight = 0.0–0.5
Auto Smooth angle: 30°–45° for hard surface
Weighted Normal modifier: Keep Sharp enabled
```

## 제조 참조

| 실제 기능 | 모델링 접근법 |
|--------------------|-------------------|
| 판금 굽힘 | 베벨 + 약간의 삽입 |
| 용접심 | 얇은 융기 스트립 또는 노멀 맵 |
| 볼트 패턴 | 인스턴스화된 원통, 육각형 삽입 |
| 벤트 그릴 | 부울 컷 + 배열 |
| 케이블 라우팅 | 곡선 + 베벨 객체 또는 지리 노드 |
| 고무 가스켓 | 별도의 메시, 약간의 삽입 채널 |

## 차량 / 우주선 세부 사항

> 자동차, 선박, 항공기, 기계를 다루는 [차량 가이드](../vehicle-artist/guide-ko.md)를 참고하세요. 차량이 더 넓은 HS 개요에 따라 주로 표면이 딱딱한 공상 과학 세부 묘사인 경우 이 가이드를 따르세요.

- 중심선 대칭을 조기에 확립, Mirror 모디파이어
- 흐름선은 공기역학적/구조적 논리를 따릅니다.
- 랜딩 기어, 스러스터를 별도의 개체로 사용
- LOD: 베이크 패널 디테일이 거리에서 정상으로 표시됩니다.

## 무기 세부사항

- 핸드 컨택센터의 그립 피벗
- 시선 정렬 확인됨
- 움직이는 부품, 슬라이드, 매거진을 객체로 분리
- 1인칭: 뷰모델의 실루엣 최적화

## MCP 연동

MCP를 통해 실행:
1. 블록아웃 프리미티브 생성
2. 미러/어레이 모디파이어 적용
3. 부울 연산 실행
4. 베벨 및 가중 노멀 적용
5. 인스턴스 그리블 컬렉션
6. 단계당 폴리카운트 쿼리

## 제약 조건

### 필수 작업
- 제조 타당성 유지
- 내보낼 때까지 모디파이어 스택을 비파괴적으로 유지합니다.
- 반복되는 기계적 세부 사항에 인스턴스 사용
- 45° 증분으로 실루엣 확인
- 부울 앞에 스케일 적용

### 피해야 할 작업
- 지원이 없는 분할되지 않은 곡면의 부울
- 전체 복합 메시에서 균일한 베벨
- 모든 볼트를 고유하게 모델링
- 하드 서피스에서 가중 노멀 건너뛰기
- 미세한 디테일로 폴리카운트 예산 초과

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 부울 심층 분석 | [불리언 작업 순서](boolean-workflow-ko.md) | 복잡한 절단 |
| 그리블 라이브러리 | [그리블 패턴](greeble-patterns-ko.md) | 디테일 패스 |
| 파이프라인 | [에셋 제작 공통 절차](../shared/asset-pipeline-ko.md) | 단계 상황 |

## 스타일 적용

| 스타일 | 조정 |
|-------|------------|
| realistic-style | 전체 베벨 + PBR materials |
| lowpoly-style | 마이크로 베벨을 건너뛰세요. 대형 평면 패널 |
| horror-style | 산업용 마모; 비대칭 손상 |
| stylized-style | 과장된 패널 나누기; 굵은 글씨의 베벨 |

## 관련 지침

[blender-modeler](../blender-modeler/guide-ko.md), [materials](../materials/guide-ko.md), [uv-workflow](../uv-workflow/guide-ko.md), [asset-optimization](../asset-optimization/guide-ko.md), [vehicle-artist](../vehicle-artist/guide-ko.md), [prop-artist](../prop-artist/guide-ko.md)

검색어 `hard surface`, `sci-fi`, `industrial`, `military`, `vehicle`, `spaceship`, `weapon`, `robot`, `machinery`, `boolean`, `bevel`, `panel line`, `greeble`, `mechanical`.
