---
name: clickhouse-io
description: ClickHouse query optimization, analytics schema, and data-engineering patterns for analytical workloads. Use when querying or tuning ClickHouse. 클릭하우스 쿼리, ClickHouse 최적화, 분석 데이터, 데이터 엔지니어링.
---

# ClickHouse 분석 패턴

대용량 데이터셋에서 빠른 분석 쿼리에 최적화된 컬럼 지향 OLAP DBMS. 강점: 압축, 병렬/분산 실행, 실시간 집계.

문서: https://clickhouse.com/docs

## 엔진 선택

| Engine | Use Case | Key Trait |
|---|---|---|
| `MergeTree` | 기본 분석 테이블 | Partition + ORDER BY 인덱스 |
| `ReplacingMergeTree` | 키별 중복 제거, 다중 소스 인입에 사용 | version/insert order 기준 최신 유지 |
| `AggregatingMergeTree` | 사전 집계 메트릭 | `*State` 집계 함수 저장 |
| `SummingMergeTree` | 키별 숫자 합계 | merge 시 자동 합산 |

공통 스켈레톤:

```sql
CREATE TABLE t (
    date Date, key String, value UInt64
) ENGINE = MergeTree()
PARTITION BY toYYYYMM(date)
ORDER BY (date, key)
SETTINGS index_granularity = 8192;
```

`AggregatingMergeTree` 읽기는 finalize를 위해 `*Merge`를 사용한다: `sumMerge(volume)`, `uniqMerge(users)`, `countMerge(trades)`. 쓰기는 보통 materialized view를 통해 `*State`를 발행한다: `sumState(amount)`, `uniqState(user_id)`.

문서: https://clickhouse.com/docs/en/engines/table-engines/mergetree-family

## 쿼리 최적화

**인덱스가 줄이는 읽기 범위를 확인한다.** 파티션 키와 정렬 키의 접두사에 맞는 필터를 사용하고 `EXPLAIN indexes = 1`에서 선택된 파트와 granule 수를 확인한다.

```sql
-- Good: hits partition + sort key
SELECT * FROM t
WHERE date >= '2025-01-01' AND key = 'k1' AND value > 1000
ORDER BY date DESC LIMIT 100;
```

**집계:** ClickHouse 네이티브 함수를 선호한다.

| Goal | Function |
|---|---|
| Distinct count | [`uniq(col)`](https://clickhouse.com/docs/reference/functions/aggregate-functions/uniq)는 적응형 표본 추출로 추정한다. 정확한 개수는 `uniqExact`로 구한다. |
| Percentile | `quantile(0.95)(col)` |
| 조건을 만족하는 행 수 | `countIf(cond)` |
| 조건을 만족하는 값의 합계 | `sumIf(col, cond)` |
| Time bucket | `toStartOfHour/Day/Month(ts)` |

**윈도우 함수**는 표준 SQL 문법과 동작한다. 예: `OVER (PARTITION BY ... ORDER BY ...)`.

문서: https://clickhouse.com/docs/en/sql-reference/aggregate-functions

## Materialized Views: 실시간 집계

```sql
CREATE MATERIALIZED VIEW stats_hourly_mv TO stats_hourly AS
SELECT toStartOfHour(timestamp) AS hour, market_id,
       sumState(amount) AS total_volume,
       uniqState(user_id) AS unique_users
FROM trades GROUP BY hour, market_id;
```

타깃 테이블에 대해 `*Merge`로 읽는다. MV는 소스로의 INSERT에서 트리거되므로 소스 스키마는 쓰기 처리량 위주, MV 타깃은 읽기 패턴 위주로 설계한다.

문서: https://clickhouse.com/docs/en/sql-reference/statements/create/view#materialized-view

## 인입 패턴

**일괄 처리하라, 단일 INSERT를 반복하지 말 것.** ClickHouse는 백그라운드에서 part를 머지한다. 각 INSERT가 part를 만들기 때문에, 행 단위 INSERT는 머지 압박을 유발한다.

```typescript
// Batch insert (recommended)
await clickhouse.insert({
  table: 'trades',
  values: tradesBatch,        // array of rows
  format: 'JSONEachRow',
})

// Streaming for continuous ingest: use HTTP POST with chunked body
// or the async_insert engine setting for high-frequency producers.
```

문자열 보간 인젝션 방지를 위해 매개변수화된 쿼리인 `{var:Type}` 를 사용한다. 매우 고빈도 쓰기에는 클라이언트 배칭 대신 서버 측에서 `async_insert=1`을 활성화한다.

문서: https://clickhouse.com/docs/en/optimize/asynchronous-inserts

## 성능 모니터링

```sql
-- Slow queries (last hour)
SELECT query_id, query_duration_ms, read_rows, memory_usage, query
FROM system.query_log
WHERE type = 'QueryFinish' AND event_time >= now() - INTERVAL 1 HOUR
  AND query_duration_ms > 1000
ORDER BY query_duration_ms DESC LIMIT 10;

-- Table sizes
SELECT database, table, formatReadableSize(sum(bytes)) size, sum(rows) rows
FROM system.parts WHERE active GROUP BY database, table ORDER BY sum(bytes) DESC;
```

기타 유용한 시스템 테이블: `system.merges`, `system.mutations`, `system.parts_columns`, `system.processes`.

문서: https://clickhouse.com/docs/en/operations/system-tables

## 분석 레시피

```sql
-- Daily active users
SELECT toDate(timestamp) day, uniq(user_id) dau
FROM events WHERE timestamp >= today() - 30 GROUP BY day ORDER BY day;

-- 세션별 단계 이벤트 수
SELECT session_id, countIf(step='view') v, countIf(step='click') c, countIf(step='buy') b
FROM events WHERE event_date = today() GROUP BY session_id;

-- Cohort retention by signup month
SELECT toStartOfMonth(signup_date) cohort,
       dateDiff('month', cohort, toStartOfMonth(activity_date)) months,
       uniq(user_id) active
FROM user_activity GROUP BY cohort, months ORDER BY cohort, months;
```

### 변경 이력과 현재 상태 구분

`ReplacingMergeTree(version)`에서 같은 정렬 키의 여러 버전은 병합 전까지 함께 존재한다. 예를 들어 `ORDER BY account_id`인 잔액 테이블에서 현재 잔액 합계를 구할 때는 키별 최신 버전을 먼저 선택하고 삭제된 계좌를 제외한다.

```sql
SELECT sum(amount) FROM account_balances FINAL WHERE is_deleted = 0;
```

모든 변경 이벤트를 세는 지표에는 별도의 추가 전용 이력 테이블을 사용한다. [ClickHouse CDC 조회 예시](https://clickhouse.com/blog/clickhouse-postgresql-change-data-capture-cdc-part-1)

## 파이프라인 패턴

- **ETL**: 스케줄에 맞춰 Postgres/MySQL 같은 OLTP에서 추출, 분석 스키마로 변환, 일괄 INSERT.
- 모든 변경을 보관해야 하면 다시 읽을 수 있는 변경 로그를 ClickHouse 이력 테이블에 적재한다. PostgreSQL의 `NOTIFY`는 저장된 변경을 확인하라는 신호로 쓸 수 있다. 같은 트랜잭션의 동일한 알림은 합쳐질 수 있고, 수신하려면 해당 채널을 구독 중이어야 한다. [PostgreSQL NOTIFY](https://www.postgresql.org/docs/current/sql-notify.html)
- 분석에는 비정규화된 테이블을 선호한다; 대용량 테이블 간의 무거운 JOIN은 피한다. 저카디널리티 룩업에는 dictionary인 `dictGet`을 사용한다.

문서: https://clickhouse.com/docs/en/sql-reference/dictionaries

## 모범 사례

| Area | Do | Avoid |
|---|---|---|
| Partition | 월별/일별, 적은 개수 | 시간별 또는 사용자별 파티션 |
| ORDER BY | 자주 필터링되는 컬럼 우선, 카디널리티 고려 | 임의의 컬럼 순서 |
| Types | `UInt32` 같은 가장 작은 타입, `LowCardinality(String)`, `Enum` | 무조건 `String`, 회피 가능한 `Nullable` |
| Reads | 필요한 컬럼을 명시하고 현재 상태 집계 전에 버전을 정리 | 불필요한 `SELECT *`와 다수의 JOIN |
| Writes | 일괄 / async_insert | 행 단위 INSERT 루프 |
| Ops | 느린 쿼리, 머지, 디스크 사용량 추적 | `system.query_log` 무시 |

ClickHouse는 쿼리 패턴에 맞춰 튜닝된 스키마 설계에 보상한다: 핫 쿼리가 최소 granule만 스캔하도록 partitioning + ordering을 선택하고, 집계는 materialized view로 밀어 넣고, 쓰기는 일괄 처리한다.
