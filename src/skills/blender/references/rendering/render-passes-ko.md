# 렌더 패스

## 필수 패스, Cycles

| 패스 | 합성용도 |
|------|-----------------|
| 결합된 | 베이스 플레이트 |
| 직접 확산 | 재조명 확산 |
| 확산 간접 | 바운스 제어 |
| 글로시 다이렉트 | 반사광 |
| 노멀 | 리라이트, 효과 |
| Z, 깊이 | DOF, 안개, 위치 |
| AO | 섀도우 부스트에 문의하세요 |
| Cryptomatte | 객체 격리 |
| 방출광 | 글로우 광고 |

## 합성 스택, 기본

```
Combined
  + AO (multiply, factor 0.3)
  + Glare on Emission pass
  + Color correction (Exposure/Contrast)
```

## Cryptomatte 작업흐름

Cryptomatte 객체 패스 활성화 → 다시 렌더링하지 않고 합성기에서 객체를 분리합니다.

## 다층 EXR

Nuke/After Effects/Fusion 파이프라인용 OpenEXR 다중 레이어를 내보냅니다.

## 게임 대 포트폴리오

게임 에셋: 결합된 패스 턴테이블만 해당.
포트폴리오: 합성 유연성을 위한 전체 패스 세트.

## 노이즈 제거

Combined에서 Denoise 노드를 사용하거나 렌더링 시 OpenImageDenoise에서 노이즈 제거를 사용하세요.
노이즈 제거 후 OIDN에 대해 Normal + Albedo 패스를 유지합니다.
