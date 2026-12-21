---
name: coding-standards
description: "Design and review code under project conventions: domain types, mutation, boundaries, tests, and comments. Includes TypeScript and JavaScript examples. 코딩 표준, 도메인 모델링, 불변성, 코드 리뷰."
---

# 코딩 표준 & 모범 사례

범용 코딩 표준. 언어/프레임워크 특화 사항은 자매 skill에 위임한다.

**코드를 작성하기 전에 프로젝트의 개발·코딩 지침과 아키텍처 문서에서 변경 대상에 적용되는 규칙과 예외를 확인한다.** 설계는 그 규칙을 따르고, 선택이 열려 있는 부분에서는 함수형 설계를 기본값으로 삼는다. 리뷰할 때는 변경한 코드를 해당 규칙과 대조한다.

## 핵심 원칙

- **가독성 우선, 코드가 곧 명세다**: 코드는 작성보다 읽히는 일이 많다. *무엇*은 이름·타입·구조가 문서화하고, 주석은 *왜*만 담는다. 아래 주석 섹션을 참조한다.
- **KISS**: 동작하는 가장 단순한 솔루션; 성급한 최적화 금지.
- **DRY**: 공통 로직 추출; 복사-붙여넣기 금지.
- **YAGNI**: 현재 요구를 구현한다. 호출자가 하나인 로직은 그 로직을 맡는 모듈에 둔다. 단계에 이름을 붙이면 흐름이 더 명확해질 때 내부 함수를 추출한다. 현재 호출자들이 같은 계약을 공유하거나 설계에 필요한 경계가 있을 때 공용 추상화를 도입한다.
- **SOLID**: SRP / OCP / LSP / ISP / DIP. 모듈당 변경 이유는 하나.

## 실제 사례 하나로 모델 다듬기

유효한 상태를 명시하고, 가능한 곳에서는 데이터 변환을 순수 함수로 작성하며, 입출력은 경계에 모은다. 이 기본값은 이번 변경 범위 안에서 적용한다.

### 합 타입으로 상태 모델링하기

곱 타입은 여러 값을 함께 담고, 합 타입은 여러 경우 중 하나를 표현한다. 두 타입은 조합할 수 있다. 예를 들어 완료한 작업에는 완료 시각과 결과가 모두 필요하고, 진행 중인 작업에는 둘 다 없다. TypeScript에서는 각 경우에 고유한 `status` 리터럴을 두고 그 경우에 필요한 필드를 함께 선언한다.

### 유니온과 인터페이스 선택하기

새 경우가 생기면 어느 코드를 함께 바꿔야 하는지 묻는다. 취소 상태를 추가할 때 모든 상태 처리기를 검토해야 한다면 판별 유니온을 쓰고 `never`로 빠진 분기를 확인한다. 플러그인이 처리기를 추가할 수 있고 기존 호출자는 공통 연산만 수행하면 된다면 그 연산을 인터페이스로 정의한다.

### 테스트와 사용 예시로 타입 다듬기

실제 호출자 하나에서 시작한다. 테스트에는 호출자가 관찰할 결과를, 사용 예시에는 API의 계약을, 타입에는 허용되는 입력을 표현한다. 예시를 쓸 때 호출할 때마다 같은 주의사항을 설명해야 한다면, 입력 경계에서 그 조건을 한 번 파싱해 타입에 담을 수 있는지 본다. 다음 사례에서 새 조건이 드러나면 모델을 고친다. 예를 들어 조회 결과가 없는 경우와 읽기에 실패한 경우에 호출자의 대응이 다르면 둘을 구분한다.

### 다른 언어에서 같은 조건을 보장하는 방법 찾기

설계를 옮길 때는 각 조건을 대상 언어에서 무엇이 보장하는지 확인한다. TypeScript는 파싱한 유니온을 컴파일 시점에 좁힐 수 있다. JavaScript는 외부 입력을 실행 시점에 파싱해야 한다. Python에서는 타입 힌트를 정적 검사에 쓰고 Pydantic 모델로 실행 중 입력을 파싱할 수 있다. 프로젝트가 이미 스키마 라이브러리를 쓰면 하나의 선언으로 입력을 파싱하고 그 값을 처리 함수에 전달한다. 업무 로직이 파싱된 값만 쓰면 리플렉션과 데코레이터는 어댑터 안에 둔다.

변경 가능성도 같은 방식으로 살핀다. TypeScript에서 한 참조가 `readonly`여도 다른 참조로 같은 객체를 변경할 수 있다. 스냅샷을 외부에 전달한다면 누가 중첩 데이터의 쓰기 참조를 갖고 있는지 확인하고, 값이 유지되어야 하는 부분을 복사하거나 소유권을 넘긴다.

익숙하지 않은 언어로 AI가 작성한 코드를 리뷰할 때는 입력값 하나가 어디서 바뀌고 어떤 결과로 돌아오는지 직접 따라간다. 값이 없거나 다른 호출자가 변경하면 어떻게 될지 예측하고, 컴파일러나 작은 테스트로 확인한다. 예측과 실제가 달랐던 지점을 다음 설계에 반영한다.

## 명명

**값이나 동작을 이름으로 드러낸다.** `processingCurrency`, `fetchPaymentMethod`처럼 프로젝트에서 익숙한 용어와 평범한 동사를 쓴다. 실제 동작이나 값의 차이를 구별할 때 수식어를 붙인다.

```typescript
// Variables: descriptive, intent-revealing
const marketSearchQuery = 'election'   // not q
const isUserAuthenticated = true       // not flag

// Functions: verb-noun
async function fetchMarketData(id: string) {}
function isValidEmail(email: string): boolean {}

// Constants: SCREAMING_SNAKE for magic values
const MAX_RETRIES = 3
const DEBOUNCE_DELAY_MS = 500
```

파일: PascalCase 컴포넌트는 `Button.tsx`, camelCase에 `use` 접두사를 붙인 훅은 `useAuth.ts`, camelCase 유틸은 `formatDate.ts`, `.types` 접미사는 `market.types.ts`.

## TypeScript / JavaScript 패턴

### 공유 상태와 지역 값의 변경

프로젝트의 상태 갱신 계약을 따른다. 공유 스냅샷을 갱신할 때는 변경하는 경로만 복사한다. 함수 안에서 새로 만든 배열이나 빌더는 외부에 전달하기 전까지 직접 채울 수 있다.

```typescript
const updated = { ...user, name: 'New' }

function activeNames(users: readonly { name: string; active: boolean }[]): string[] {
  const names: string[] = []
  for (const user of users) {
    if (user.active) names.push(user.name)
  }
  return names
}
```

### 타입 안전성
판별 유니온은 각 분기에서 읽을 수 있는 필드를 정한다. TypeScript의 구조적 타입 검사에서는 추가 필드가 있는 변수도 전달할 수 있다. 저장이나 전송 시 특정 키가 없어야 하면 경계에서 그 키를 거부하거나 허용한 필드로 새 값을 구성한다.

- **optional 필드 묶음 대신 discriminated union**: `{ completed: boolean; completedAt?: Date }`가 아니라 `{ status: 'done'; completedAt: Date } | { status: 'open' }`.
- 외부 데이터는 **`any`가 아니라 `unknown`**. 내로잉 우선순위: discriminant `switch` > `in` > `typeof`/`instanceof` > type guard. `isX` 같은 guard는 주장을 실제로 검증해야 한다. 거짓 guard는 `as`보다 나쁘다. 안전하다고 말하는 이름 뒤에 버그가 숨기 때문이다.
- **컴파일러를 침묵시키려는 `as` 금지**: 대신 parse하거나 내로잉한다. `satisfies`는 literal을 넓히지 않고 검사한다.
- **exhaustive switch**: `default: { const _exhaustive: never = x; throw new Error(...) }`. 새 variant가 추가되면 컴파일이 실패한다.
- **혼동이 실제 버그가 되는 primitive는 brand**: `type UserId = string & { readonly __brand: 'UserId' }`, 경계에서 한 번 brand한다.
- **다시 선언하지 말고 도출**: 새 interface를 쓰기 전에 권위 있는 schema나 함수에서 `z.infer`, `Pick`/`Omit`/`ReturnType`/`Awaited`로 도출한다.
- 재사용 유틸리티에는 제네릭.

### 경계
요청 body, env, 파일, 서드파티 응답 같은 외부 입력은 들어오는 지점에서 한 번, 이름 있는 도메인 타입으로 parse한다. 그 안쪽에서는 타입을 신뢰한다: 타입상 존재하는 값을 재검증·`?.`·`?? default`로 감싸지 않는다. 이는 shape·타입 검사에만 해당한다. 인가와 출력 인코딩은 그대로 적용한다. `security-review`를 참조한다.

**API가 관리하는 값은 API에서 읽는다.** API가 관리하는 값은 기존 클라이언트나 응답 매핑에서 읽는다. 값이 빠졌으면 계약에 정의된 누락 처리 방식을 따른다. 클라이언트 기본값은 계약이나 합의된 제품 결정에 정의된 경우에 추가한다.

### Async / Await
```typescript
// Parallel when independent
const [a, b, c] = await Promise.all([fetchA(), fetchB(), fetchC()])

// Sequential only when one depends on another
```

### 에러 처리
```typescript
try {
  const res = await fetch(url)
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  return await res.json()
} catch (error) {
  console.error('Fetch failed:', error)
  throw new Error('Failed to fetch data')  // user-facing, no leak
}
```
**잡은 오류 명시적 처리.** 빈 `catch {}`로 조용히 삼키지 말 것. 컨텍스트와 함께 다시 throw하거나 명시적으로 처리한다.

## 코드 스멜

프로젝트가 정한 기준을 먼저 적용한다. 아래 기본 수치를 넘기면 함수의 책임을 검토한다. 소프트 목표와 하드 한도, 예외는 [크기 기준](references/code-thresholds-ko.md)을 따른다.

| Smell | Fix |
|---|---|
| 여러 책임을 가진 긴 함수 | 별도로 이름 붙일 수 있는 책임을 추출한다 |
| 정상 흐름을 읽기 어려운 깊은 중첩 | guard clause나 조기 반환으로 단순화한다 |
| 매직 넘버 | 명명된 상수 |
| 함께 전달하는 관련 파라미터가 많음 | 의미 있는 묶음이면 options 객체를 사용한다 |
| boolean 플래그 수렁 | 별도 함수로 분리; 상태라면 하나의 union 또는 상태 머신. 함께 동기화해야 하는 두 번째 boolean이 신호 |
| 죽은 코드 / 주석 처리된 블록 | 삭제 |

```typescript
// Guard clauses over deep nesting
if (!user) return
if (!user.isAdmin) return
if (!market?.isActive) return
// ... happy path
```

## 주석: 절대 규칙

**코드가 곧 명세다.** *무엇*을 하는지는 이름·타입·구조가 말한다. 주석은 코드가 표현할 수 없는 것, 곧 *왜*인 의도, 제약, 트레이드오프, 불변식, 외부 맥락에만 존재한다. 기본값은 **주석 없음**이며, 모든 주석은 자기 자리를 증명해야 한다. 이 규칙은 모든 코드 편집에 적용된다. 위반은 실패한 테스트와 동일하게 취급하고, 완료 보고 전에 고친다.

**판단 절차, 주석을 쓰기 전에 반드시 거친다:**
1. 코드가 *무엇*을 하는지 설명하려는가? → 쓰지 않는다. 코드가 스스로 말하게 만든다: 이름 변경, 함수/상수 추출, 단순화.
2. 코드가 표현할 수 없는 것, 곧 왜 이 설계인지, 어떤 제약인지, 어떤 트레이드오프인지, 어떤 외부 사실인지를 담는가? → 두괄식으로 쓴다.

**두괄식으로 쓴다, 곧 BLUF.** 첫 줄에 요점을 한 문장으로 못박고, 상세는 필요한 만큼만 뒤에 붙인다. 읽는 사람이 아래 코드를 해석하지 않고 그 한 줄만으로 의도를 파악할 수 있어야 한다.

- **무엇이 아니라 왜**: 비자명한 결정, 트레이드오프, 제약을 남긴다. 코드 나열식 서술 금지: 코드가 이미 말하는 내용을 되풀이하지 않는다.
- **요약 한 줄 → 상세**: 한 문장 먼저, 필요할 때만 다음 줄에 구체 내용을 적는다. 블록 주석은 빈 줄로 분리하고, `//` 연속 주석은 그냥 다음 줄에 이어 쓴다. 장문 서술 금지, 결론을 뒤로 미루는 서술 금지.
- **잡음 제거**: `// i 증가` 같은 자명한 주석, `// 2026-01-02 수정` 같은 변경 이력, 주석 처리된 코드, 이모지 금지.
- **과잉 주석 금지**: 주석 밀도는 품질이 아니다. 줄마다·블록마다 붙는 주석은 정작 중요한 소수의 주석을 묻어버리는 잡음이다. 모든 곳에 주석이 달리면 아무것도 눈에 띄지 않는다.
- **사실과 일치, 같은 편집에서**: 코드를 바꾸는 편집이 그 주석도 고치거나 지운다. 낡은 주석은 권위를 갖고 거짓말하기 때문에 없는 것보다 해롭다. 리팩토링 상황은 아래 *주석 유지보수*를 참조한다.
- **공개 API**: JSDoc/doc 주석에 params, returns, throws, example을 적는다. 구현이 아니라 *계약*, 곧 입력, 출력, 실패 모드를 적는다. 판단 절차의 명시적 예외: 계약은 내부의 '무엇'이 아니라 호출부에서 보이지 않는 인터페이스이므로, 선택이 아니라 필수다.
- **언어**: 파일의 기존 주석 언어를 따른다. 한 파일에 두 언어를 섞지 않는다.

```typescript
// Bad — 코드를 나열하고 요점을 맨 뒤로 미룬다
// retryCount를 받아 2의 거듭제곱을 만들고 1000을 곱하는데, 이 값이 무한히
// 커지므로 Math.min으로 잘라서 API가 과부하되지 않게 한다.
const delay = Math.min(1000 * 2 ** retryCount, 30000)

// Good — 결론 먼저, 이유는 그다음
// 30초 상한의 exponential backoff — 장애 시 API 과부하를 막는다.
const delay = Math.min(1000 * 2 ** retryCount, 30000)
```

주석이 *무엇*을 설명하고 있다면, 해법은 더 나은 주석이 아니라 리팩토링이다:

```typescript
// Bad — 스스로 말하지 못하는 코드를 주석으로 떠받친다
// 사용자가 이 마켓을 수정할 수 있는지 확인
if (user.role === 'admin' || (market.ownerId === user.id && !market.closed)) {

// Good — 이름이 명세를 담는다. 주석이 필요 없다
if (canModifyMarket(user, market)) {
```

모듈/함수 헤더도 같은 규칙이다. 첫 줄이 한 문장 계약이다:

```typescript
/**
 * 마켓 스냅샷을 조회한다. 캐시가 유효하면 캐시에서 반환한다.
 *
 * TTL 5초는 업스트림 피드가 5초 단위로 업데이트를 모아 보내기 때문이다 —
 * 더 짧게 잡으면 데이터는 그대로인데 요청 수만 늘어난다.
 */
```

### 주석 유지보수: 코드를 바꾸는 편집이 그 주석의 주인이다

주석 결함은 처음부터 틀리게 쓰인 것이 아니라 주변 코드가 나중에 바뀌면서 남겨진 것인 경우가 많다. 코드를 이동·이름 변경·동작 변경하는 모든 편집에서 완료 보고 전에 아래 세 가지를 점검한다. 세 경우 모두 삭제가 유효한 결론이다. 근거가 더 이상 성립하지 않는 주석은 고쳐 쓰는 것이 아니라 지운다.

**1. 주석은 자신이 설명하는 코드와 함께 이동한다.** 추출·분리·인라인·순서 변경은 주석을 엉뚱한 대상에 붙여둔 채로 남긴다. 추출 후에는 원래 주석의 각 줄이 이제 어느 쪽에 속하는지 판단한다. 전체를 설명했던 주석이 슬그머니 부분의 doc이 되어서는 안 된다.

```typescript
// Bad — cacheKeyFor를 추출하면서 부모의 doc이 자식 위에 남아,
// 한 선언에 doc 블록이 두 개 쌓이고 자식의 실제 계약이
// 호출자를 설명하는 문장 아래에 묻힌다
/** 마켓 스냅샷을 조회한다. 캐시가 유효하면 캐시에서 반환한다. */
/** 마켓의 캐시 키. 피드 버전으로 네임스페이스를 분리한다. */
function cacheKeyFor(marketId: string): string {

// Good — 각 함수가 자기 계약만 갖는다
/** 마켓의 캐시 키. 피드 버전으로 네임스페이스를 분리한다. */
function cacheKeyFor(marketId: string): string {
```

**2. diff hunk 밖까지 훑는다.** 이름 변경이나 동작 변경은 diff에 전혀 나타나지 않는 주석, 곧 호출부, 모듈 헤더, 형제 파일, 문서의 주석을 무효화한다. 옛 이름과 옛 동작을 트리 전체에서 grep한다. 편집한 hunk는 결함이 시작되는 지점이고, 끝나는 지점이 아니다.

**3. 주장하는 *왜*를 검증한다.** *왜* 주석은 시스템에 대한 사실을 주장하는 것이고, 검증되지 않은 주장은 그럴듯하게 읽히더라도 결함이다. 존재하지 않는 제약을 다음 독자가 찾아 헤매게 만들기 때문이다. 그 주장을 참으로 만드는 코드 경로·설정·외부 근거를 짚는다. 짚을 수 없으면 뒷받침 가능한 더 좁은 주장만 쓴다. "호출자가 non-ASCII 라벨을 넘길 수 있다"는 시그니처에서 확인 가능하다. "사용자 데이터가 처음 도달하는 지점이다"는 모든 호출자를 추적하지 않았다면 추측이다.

## 테스팅: AAA 패턴

```typescript
test('returns empty array when no markets match query', () => {
  // Arrange / Act / Assert
})
```
테스트 이름으로 관찰할 동작을 설명한다. 위험 등급에 맞는 테스트와 커버리지 기준은 `tdd-workflow`를 따른다.

## 코드 변경 후 셀프리뷰

[조건이 맞물리는 동작 검토](references/review-checklist-ko.md#조건이-맞물리는-동작-검토)에 따라 첫 검증 전에 조합을 고른다.

A등급과 B등급 또는 조건이 맞물리는 변경은 [리뷰 근거 검사](references/review-checklist-ko.md#리뷰-근거-검사)에 따라 첫 검증 전에 사례를 생성하고 판정 전에 `scripts/check_review.py`로 각 사례의 근거를 확인한다.

테스트의 단언을 읽기 전에 요청과 호출자의 계약에서 기대 결과를 도출한다. 선택한 경로와 단언이 그 결과를 검증하는지 확인한다. 리뷰 범위와 결과 보고는 [리뷰어 액션](references/review-checklist-ko.md#리뷰어-액션)을 따른다.

수정 뒤 같은 동작 경계에서 결과에 영향을 주는 결함이 다시 확인되면, 다음 수정이나 완료 보고 전에 리뷰어 액션의 **결함이 반복되면 검증 사례를 넓힌다**를 적용한다. 리뷰 세션 간에는 같은 리뷰 기록을 사용한다.

로컬에서 검사를 실행했다면 그 결과를 기록한다. 이번 변경에서 검사가 자동으로 실행된다고 쓰려면 실행 조건이 맞는지, 실행 명령이 해당 검사를 포함하는지 확인한다. CI 통과를 보고하려면 검토 중인 리비전에서 해당 검사가 실행되어 통과한 기록을 확인한다.

완료를 보고하기 전에 리뷰어의 관점에서 diff를 다시 읽고 [셀프리뷰와 PR 리뷰의 실패 경로](references/review-checklist-ko.md#셀프리뷰와-pr-리뷰의-실패-경로)를 적용한다. 동작이 바뀔 때마다 성공에 필요한 가정을 의심하고, 도달 가능한 실패를 호출자, 상태 변경, 오류 처리, 정리까지 추적한다. 실패 시나리오가 적용되지 않으면 이유를 설명한다. 정상 동작 테스트나 커버리지 수치만으로 실패 동작을 입증할 수 없다.

사례 설계에는 `tdd-workflow`, 실행한 검사와 한계 기록에는 `verification-loop`를 쓴다. 확인된 결함과 테스트 누락, 미검증 위험을 구분한다.

## 파일 조직화

파일은 프로젝트의 모듈 경계와 도메인 책임에 맞춰 구성한다. 파일 길이를 검토할 때 [크기 기준](references/code-thresholds-ko.md)을 참고한다.

```
src/
├── app/         # routes / pages
├── components/  # ui, forms, layouts
├── hooks/       # custom hooks (useXxx)
├── lib/         # api clients, utils, constants
├── types/       # shared types
└── styles/
```

## 도메인 특화: 자매 skill 참조

| Concern | Skill |
|---|---|
| React 성능: memo, lazy, bundle, RSC | `react-best-practices` |
| React 컴포지션 / compound components | `composition-patterns` |
| React 폼, 에러 바운더리, a11y, 애니메이션 | `references/react-patterns.md` |
| 전체 코드 리뷰 체크리스트: SOLID, severity, concurrency, cross-platform | `references/review-checklist.md` |
| 공통 TS 패턴: API 응답, 커스텀 훅, repository, 프로젝트 템플릿 | `references/patterns.md` |
| 코드 임계값: 파일/함수 LOC, 복잡도, 파라미터, 중첩 | `references/code-thresholds.md` |
| Zustand 전역 상태 | `zustand` |
| REST/Next.js API 설계, 검증, DB 쿼리 | `backend-patterns` |
| Rust: 소유권, 에러, async | `rust-best-practices` |
| 보안: 인증, 입력 검증, 시크릿 | `security-review` |
| 테스트 우선 워크플로우 + 커버리지 | `tdd-workflow` |
| 빌드/타입/테스트 검증 | `verification-loop` |
| 커밋 & PR 컨벤션 | `commit-rules`, `pull-request` |

**프레임워크 지침은 전용 스킬에서 관리.** 여기에 프레임워크 특화 가이드를 중복하지 말 것. 전용 skill이 있는 주제면 링크한다.
