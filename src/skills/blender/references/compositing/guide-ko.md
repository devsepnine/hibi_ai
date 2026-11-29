# 합성

Compositor에서 렌더 패스를 조합하고 색 보정, 글레어와 최종 출력을 설정한다.

사용할 패스를 구분해 최종 이미지를 만들고 색 보정 강도를 납품 규격에 맞춘다.

## 적용할 작업

- Cycles/Eevee의 최종 미용 합성물
- 등급, 눈부심, 비네팅, 색채의 미묘함
- 패스재결합, 확산, 광택, 볼륨, 암호화매트
- 샷 전달 플레이트

## 작업 순서

```
Enable passes → Render multilayer EXR (or needed passes)
  → Compositor graph → Grade → FX (glare/fog glow)
  → Output viewer + File Output → Validate exposure
```

## 추천 패스

| 패스 | 사용 |
|------|-----|
| 뷰티 / 복합 | 베이스 |
| DiffCol / DiffDir / DiffInd | 유연성을 다시 조명 |
| GlossDir / GlossCol | 사양관리 |
| 볼륨 | 연기/화재 격리 |
| Cryptomatte 객체/재질 | 격리 |
| 안개 | 깊이 등급 / 안개 |

## 뷰티스택, 기본

```
Combined
  → Exposure / Color Balance (AgX-aware)
  → Glare (fog glow / streaks sparingly)
  → Lens distortion (subtle)
  → Vignette (subtle)
  → Output
```

## 성적 규칙

1. 광고 소재 등급 전 노출 수정
2. 뭉개진 곡선보다 리프트/감마/게인 또는 색상 균형을 선호합니다.
3. 피부/제품 색상을 그럴듯하게 유지하세요.
4. 참조 스틸을 나란히 일치시키세요.

## 출력

- `OUT_Beauty_[Shot]`
- 선택사항: `OUT_Alpha`, `OUT_CryptoID`
- 보관에는 EXR를 선호합니다. 검토용 PNG/JPEG

## 제약 조건

### 필수 작업
- 뷰 변환 인식 파이프라인, AgX에 대한 등급 지정
- 노드 그래프에서 창의적인 FX를 되돌릴 수 있도록 유지
- 문서 노출/모양 설정

### 피해야 할 작업
- 조명 문제를 숨기기 위해 검정색을 분쇄합니다.
- 모든 밝은 픽셀에 눈부심 방지
- 멀티레이어를 유일한 아카이브로 JPEG로 평면화

## 참고 자료

| 주제 | 참고 문서 | 참고할 시점 |
|-------|-----------|----------|
| 패스 스택 | [권장 패스 스택](pass-stack-ko.md) | 해당 작업 시 |
| 등급 사전 설정 | [등급 사전 설정, 시작점](grade-presets-ko.md) | 해당 작업 시 |
| 납품 결과 | [납품 결과](delivery-outputs-ko.md) | 해당 작업 시 |

## 관련 지침

[rendering](../rendering/guide-ko.md), [lighting](../lighting/guide-ko.md), [lookdev](../lookdev/guide-ko.md), [camera-cinematography](../camera-cinematography/guide-ko.md), [vfx-fx](../vfx-fx/guide-ko.md)

검색어 `compositor`, `compositing`, `grade`, `beauty pass`, `render passes`, `cryptomatte`, `glare`, `vignette`, `color correction`, `post`.
