# 모디파이어 스택 참조

## 불리언 작업 순서

```
1. Ensure both operands have applied scale
2. Use exact/overlap solver for mechanical cuts
3. Keep boolean live; duplicate result for backup
4. Apply bevel AFTER boolean (bevel modifier below boolean in stack = wrong)
5. Correct order: Boolean → Bevel → Weighted Normal
```

## 베벨 설정

| 맥락 | 폭 | 세그먼트 | 프로필 |
|---------|-------|----------|---------|
| 하드 서피스 패널 | 0.001~0.005m | 2 ~ 3 | 0.5 |
| 모따기 가장자리 | 0.002~0.01m | 1 대 2 | 0.5 |
| 부드러운 가장자리 | 0.001m | 3 ~ 5 | 0.7 |

제어를 위해 베벨를 표시된 가장자리 또는 중량 그룹으로 제한하십시오.

## 미러 모디파이어

- 절반 모델 워크플로에 이등분 사용
- 중앙 겹침을 방지하기 위해 클립 활성화
- 병합 임계값: 기본값 0.001m
- 중앙 루프가 깨끗한 경우에만 적용하십시오.

## 어레이 모디파이어

- 모듈식 부품에 상수 오프셋 사용
- 맞춤 유형: 알려진 반복 횟수에 대한 고정 횟수
- 원활한 경우 어레이 경계에서 버텍스 병합

## 세분화 표면

- 쿼드 지배적 토폴로지에서만
- 미리보기의 경우 레벨 1, 주요 에셋의 경우 최대 레벨 2
- 단단한 가장자리에 필요한 지지 루프
- 정리 없이 부울 결과를 서브서핑하지 마세요.

## 일반적인 스택 예

모듈형 벽면 패널:
```
Mirror → Solidify → Bevel (weight) → Weighted Normal
```

반복되는 바닥 타일:
```
Array → Bevel → Weighted Normal
```

차단, 일시적:
```
Mirror → Array (no bevel yet)
```
