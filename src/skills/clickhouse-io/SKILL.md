---
name: clickhouse-io
description: ClickHouse query optimization, analytics schema, and data-engineering patterns for analytical workloads. Use when querying or tuning ClickHouse. 클릭하우스 쿼리, ClickHouse 최적화, 분석 데이터, 데이터 엔지니어링.
---

# ClickHouse Analytics Patterns

Column-oriented OLAP DBMS optimized for fast analytical queries on large datasets. Strengths: compression, parallel/distributed execution, real-time aggregation.

Docs: https://clickhouse.com/docs

## Engine Selection

| Engine | Use Case | Key Trait |
|---|---|---|
| `MergeTree` | Default analytical tables | Partition + ORDER BY index |
| `ReplacingMergeTree` | Dedup by key for multi-source ingest | Keeps latest by version/insert order |
| `AggregatingMergeTree` | Pre-aggregated metrics | Stores `*State` aggregate functions |
| `SummingMergeTree` | Numeric sums by key | Auto-sums on merge |

Common skeleton:

```sql
CREATE TABLE t (
    date Date, key String, value UInt64
) ENGINE = MergeTree()
PARTITION BY toYYYYMM(date)
ORDER BY (date, key)
SETTINGS index_granularity = 8192;
```

`AggregatingMergeTree` reads use `*Merge` to finalize: `sumMerge(volume)`, `uniqMerge(users)`, `countMerge(trades)`. Writes, typically via materialized view, emit `*State`: `sumState(amount)`, `uniqState(user_id)`.

Docs: https://clickhouse.com/docs/en/engines/table-engines/mergetree-family

## Query Optimization

**Check index pruning.** Filter on the partition key and the sorting key prefix where applicable. Use `EXPLAIN indexes = 1` to inspect the selected parts and granules.

```sql
-- Good: hits partition + sort key
SELECT * FROM t
WHERE date >= '2025-01-01' AND key = 'k1' AND value > 1000
ORDER BY date DESC LIMIT 100;
```

**Aggregations:** prefer ClickHouse-native functions.

| Goal | Function |
|---|---|
| Distinct count | [`uniq(col)`](https://clickhouse.com/docs/reference/functions/aggregate-functions/uniq) uses adaptive sampling for an estimate. Use `uniqExact` for an exact count. |
| Percentile | `quantile(0.95)(col)` |
| Conditional row count | `countIf(cond)` |
| Conditional sum | `sumIf(col, cond)` |
| Time bucket | `toStartOfHour/Day/Month(ts)` |

**Window functions** work with standard SQL syntax, for example `OVER (PARTITION BY ... ORDER BY ...)`.

Docs: https://clickhouse.com/docs/en/sql-reference/aggregate-functions

## Materialized Views: Real-time Aggregation

```sql
CREATE MATERIALIZED VIEW stats_hourly_mv TO stats_hourly AS
SELECT toStartOfHour(timestamp) AS hour, market_id,
       sumState(amount) AS total_volume,
       uniqState(user_id) AS unique_users
FROM trades GROUP BY hour, market_id;
```

Read with `*Merge` against the target table. MVs trigger on INSERT into the source, so design source schema for write throughput, MV target for read patterns.

Docs: https://clickhouse.com/docs/en/sql-reference/statements/create/view#materialized-view

## Insertion Patterns

**Batch, do not loop single inserts.** ClickHouse merges parts in background; each INSERT creates a part, so one-row inserts cause merge pressure.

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

Use parameterized queries such as `{var:Type}` to avoid string interpolation injection. For very high-frequency writes, enable `async_insert=1` server-side rather than batching on the client.

Docs: https://clickhouse.com/docs/en/optimize/asynchronous-inserts

## Performance Monitoring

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

Other useful system tables: `system.merges`, `system.mutations`, `system.parts_columns`, `system.processes`.

Docs: https://clickhouse.com/docs/en/operations/system-tables

## Common Analytics Recipes

```sql
-- Daily active users
SELECT toDate(timestamp) day, uniq(user_id) dau
FROM events WHERE timestamp >= today() - 30 GROUP BY day ORDER BY day;

-- Event counts by step for each session
SELECT session_id, countIf(step='view') v, countIf(step='click') c, countIf(step='buy') b
FROM events WHERE event_date = today() GROUP BY session_id;

-- Cohort retention by signup month
SELECT toStartOfMonth(signup_date) cohort,
       dateDiff('month', cohort, toStartOfMonth(activity_date)) months,
       uniq(user_id) active
FROM user_activity GROUP BY cohort, months ORDER BY cohort, months;
```

### Distinguish change history from current state

A `ReplacingMergeTree(version)` table can hold several versions of one sorting key until a merge. For a balance table with `ORDER BY account_id`, resolve the latest version per account and exclude deleted accounts before summing current balances.

```sql
SELECT sum(amount) FROM account_balances FINAL WHERE is_deleted = 0;
```

For a metric that counts every change event, read a separate append only history table. [ClickHouse CDC query examples](https://clickhouse.com/blog/clickhouse-postgresql-change-data-capture-cdc-part-1)

## Pipeline Patterns

- **ETL**: extract from OLTP sources such as Postgres/MySQL on schedule, transform to analytical schema, batch insert.
- For CDC that must retain every change, feed the ClickHouse history table from a replayable change log. PostgreSQL `NOTIFY` can wake a consumer to read stored changes. Delivery requires an active listener, and identical notifications can be folded within a transaction. [PostgreSQL NOTIFY](https://www.postgresql.org/docs/current/sql-notify.html)
- Prefer denormalized tables for analytics; avoid heavy JOINs across large tables. Use dictionaries via `dictGet` for low-cardinality lookups.

Docs: https://clickhouse.com/docs/en/sql-reference/dictionaries

## Best Practices

| Area | Do | Avoid |
|---|---|---|
| Partition | By month/day, low count | Per-hour or per-user partitions |
| ORDER BY | Frequent filter columns first, consider cardinality | Random column order |
| Types | Smallest fit such as `UInt32`, `LowCardinality(String)`, `Enum` | Always-`String`, `Nullable` when avoidable |
| Reads | Select required columns and resolve versions before aggregating current state | Unnecessary `SELECT *` and joins |
| Writes | Batch / async_insert | Per-row INSERT loops |
| Ops | Track slow queries, merges, disk usage | Ignoring `system.query_log` |

ClickHouse rewards schema design tuned to query patterns: pick partitioning + ordering to make hot queries scan minimal granules, push aggregation to materialized views, and batch writes.
