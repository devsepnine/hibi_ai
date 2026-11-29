# 렌더링

Cycles와 Eevee의 샘플링, 디노이징, 카메라, 렌더 패스와 색상 관리를 설정한다. 최종 결과나 룩 검증이 필요할 때 적용한다.

목적에 맞는 렌더 엔진과 패스를 선택하고 출력 품질과 시간을 조절한다.

## 적용할 작업

- 최종 포트폴리오/영화 렌더링
- 개발 검증 보기
- 합성에 대한 렌더 패스 출력
- 게임 에셋 미리보기 렌더링, 턴테이블
- 스타일 검증, 사실적 vs 양식화

## 엔진 선택

| 엔진 | 사용 시기 |
|--------|----------|
| Cycles | 최종 품질, 현실성, 포트폴리오 |
| Eevee | 실시간 미리보기, 스타일화된 게임 룩 개발 |
| Eevee 다음 | 향상된 실시간 품질, Blender 4+ |

## 작업 순서

```
Camera Setup → Render Settings → Sample Tests → Full Render
    → Pass Output → Color Management → Delivery
```

## 카메라 설정

명명: `CAM_[Shot]_[Number]`
- 초점 거리: 35mm, 환경, 85mm, 히어로 디테일, 24mm, 와이드 호러
- 피사계 심도: 피사체 거리에 초점을 맞췄습니다.
- 구성: 삼등분의 법칙; 선두 라인
- 턴테이블: 에셋 미리보기를 위해 360° 회전하는 빈 상위

## Cycles 설정

| 설정 | 미리보기 | 생산 |
|---------|---------|------------|
| 샘플 | 64~128 | 512~2048 |
| 노이즈 제거 | OpenImageDenoise | OpenImageDenoise |
| 최대 바운스 | 8 | 12 |
| 화선 | 끄기, 기본값 | 유리/물 영웅이라면 켜짐 |

## Eevee 설정

| 설정 | 가치 |
|---------|-------|
| 스크린 공간 반사 | 금속에 대해서는 켜짐 |
| 앰비언트 오클루전 | 켜짐 |
| 블룸 | 스타일화된/발광 장면 |
| 그림자 해상도 | 2048+ |
| 접촉 그림자 | 접지 접점 |

## 렌더 패스

| 패스 | 사용 |
|------|-----|
| 결합된 | 최종 합성 |
| 직접/간접 확산 | 재조명 |
| 광택 | 반사 제어 |
| 노멀 | 합성 효과 |
| AO | 컨택트 섀도우 강화 |
| Z, 깊이 | DOF, 구성품의 안개 |
| Cryptomatte | 객체 마스킹 |
| 방출광 | 화면 발광 효과 |

## 색상 관리

```
View Transform: AgX (Blender 4+) or Filmic
Look: Medium Contrast (default) or High Contrast (dramatic)
Exposure: Adjust in compositor, not by blowing lights
```

## 렌더링 최적화

- 테스트 자르기를 위해 렌더링 영역 사용
- 적응형 샘플링, Cycles
- 렌더링 레이어에서 보이지 않는 객체를 비활성화합니다.
- GPU 렌더링 사용 가능한 경우 기본값
- 애니메이션 시퀀스에 대한 영구 데이터

## 에셋 턴테이블 템플릿

```
1. CAM_Turntable at 3/4 height, 45° angle
2. Empty at asset origin → rotate animation 0–360° (120 frames)
3. 3-point lighting rig
4. Render 1280×1280 or project-specified resolution
5. Output PNG sequence or MP4
```

## 참조 이미지 검증

사진/콘셉트 매칭 시 [레퍼런스 이미지 재현 절차](../shared/reference-image-match-ko.md):

| 설정 | 참조 일치 |
|---------|-----------------|
| 히어로 카메라 | 정지 작업 전 참조 각도 일치 |
| AgX 봐 | 기본 대비 기본값; 참조가 효과적인 경우 고대비 |
| 노출 | 0.15 ~ 0.45 일반; 선체는 흰색 클립이 아닌 판독해야 합니다. |
| 미리보기 재생 | EEVEE, 모션 블러 끄기, `taa_samples` 1 ~ 8 |
| 최종 스틸 | 영웅으로 렌더링 `CAM_*`, 참조와 비교 |
| 비교 도구 | `get_viewport_screenshot` 또는 bpy 렌더링 스틸 |

배송 전에 [시각적 일치 체크리스트](../shared/visual-match-checklist-ko.md)를 실행하십시오.

## MCP 연동

1. MCP를 통해 렌더링 엔진 설정 구성
2. MCP를 통해 카메라 설정
3. 지원되는 경우 MCP를 통해 테스트 렌더링 트리거
4. 쿼리 렌더링 설정 유효성 검사
5. MCP를 통해 출력 경로 설정

## 제약 조건

### 필수 작업
- 프로젝트 스타일에 렌더 엔진 일치
- 참조 이미지가 제공되었을 때의 스크린샷 또는 렌더링 비교
- Cycles 프로덕션 렌더에 노이즈 제거 사용
- 최종 렌더링 전 색상 관리 설정
- Hero 에셋용 렌더링 검증 턴테이블
- `COL_Cameras`에서 카메라 구성

### 피해야 할 작업
- 샘플 테스트 없이 프로덕션 렌더링
- 색상 관리 무시, sRGB 대 선형
- 목적 없이 과도한 해상도로 렌더링
- 합성가 계획된 경우 렌더 패스 건너뛰기
- 실시간 게임 미리보기가 필요한 경우 Cycles를 사용하세요.

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|-----------|
| 합성 통과 | [렌더 패스](render-passes-ko.md) | 멀티패스 출력 |
| NPR/스타일화된 렌더링 | [NPR 렌더링](npr-rendering-ko.md) | 스타일화된 스타일 프로젝트 |
| 참조 이미지 일치 | [레퍼런스 이미지 재현 절차](../shared/reference-image-match-ko.md) | 사진/콘셉트 첨부 |
| 시각적 일치 검증 | [시각적 일치 체크리스트](../shared/visual-match-checklist-ko.md) | 배송 전 |

## 관련 지침

[lighting](../lighting/guide-ko.md), [materials](../materials/guide-ko.md), [realistic-style](../realistic-style/guide-ko.md), [stylized-style](../stylized-style/guide-ko.md)

검색어 `render`, `Cycles`, `Eevee`, `sampling`, `denoise`, `camera`, `render pass`, `color management`, `output`.
