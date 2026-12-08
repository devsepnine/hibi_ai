---
name: superset
description: "Apache Superset via MCP: dashboards, charts, datasets, metrics, calculated columns, filters, SQL Lab. Use when working in Superset. 슈퍼셋, 대시보드 생성, 차트 수정, 데이터셋 메트릭, BI 분석."
---

# Apache Superset via MCP

Apache Superset의 대시보드, 차트, 데이터셋, SQL Lab을 MCP 도구인 `mcp__superset__*`로 관리하는 실전 패턴.

## When to Use

MCP 도구가 연결된 환경에서 다음 작업을 할 때 바로 사용:
- 대시보드/차트/데이터셋 탐색 및 감사
- 차트 신규 생성, 기존 차트 파라미터/필터 변경
- 데이터셋 컬럼·메트릭·계산된 컬럼 추가/수정
- SQL Lab에서 쿼리 검증 또는 가상 데이터셋 하나의 SQL 수정
- 대시보드에 차트 붙이기/떼기, 설정 편집

**MCP로 ID와 스키마 확인.** 정확한 ID나 스키마가 필요한 작업에는 항상 MCP를 사용한다.

**확인된 Superset 화면 정보 사용.** 기억에 의존해 Superset 웹 UI를 재현하거나 스크린샷을 보고 추측하지 않는다.

## 필수 호출 순서: Discovery → Read → Write

Superset은 ID 기반 API이므로, 모든 변경 작업은 다음 3단계를 지켜야 안전합니다:

1. **Discovery**: `list_*` 로 대상 후보를 찾는다.
2. **Read**: `get_*` 로 현재 상태를 읽고 스키마를 검증한다.
3. **Write**: `create_*` / `update_*` / `set_*` 호출.

```
ex) 차트 필터 변경
  list_charts({filters: [{col: "slice_name", opr: "eq", value: "user_funnel"}]}) → chart_id 확정
  get_chart_filters(chart_id) → 현재 필터 구조 파악
  set_chart_filters(chart_id, new_filters)
```

> 중간 단계를 건너뛰면 존재하지 않는 컬럼/메트릭으로 차트를 깨뜨리기 쉽다. **현재 상태를 먼저 읽어라.**

## Core Workflows

### 1. 대시보드 탐색

전체 목록은 `page=0`부터 시작해 반환된 대시보드를 누적한다. 반환 총수에 도달하거나 빈 페이지를 받으면 멈추고, 그전에는 페이지 번호를 1씩 올린다.

```
list_dashboards({page: 0, page_size: 50, order_column: "id", order_direction: "asc"})
get_dashboard_config(dashboard_id)       # 대시보드 메타 + 레이아웃
get_dashboard_charts(dashboard_id)       # 속한 차트 목록
get_dashboard_filters(dashboard_id)      # 네이티브 필터
get_dashboard_chart_query_context(...)   # 각 차트의 실제 쿼리 컨텍스트
```

**패턴: "이 대시보드는 어떤 테이블을 쓰는지 알려줘"**

```
1) get_dashboard_charts(id) → chart ids
2) 각 chart_id에 대해 get_current_chart_config({chart_id}) → datasource_id 수집
3) get_dashboard_filters와 get_dashboard_config에서 네이티브 필터와 표시 컨트롤의 대상 데이터셋 ID를 읽는다. 사용하는 차트가 없어도 포함한다.
4) 이 ID와 차트의 datasource_id를 합쳐 중복을 제거하고 ID마다 get_dataset을 호출한다.
5) 물리 데이터셋은 데이터베이스, 스키마, 테이블을 기록한다. 가상 데이터셋은 SQL에서 별칭, CTE, 하위 쿼리를 따라 FROM과 JOIN의 실제 원본을 확인한다.
6) 해석되지 않은 템플릿 분기, 정의를 볼 수 없는 뷰, 접근할 수 없는 원본은 미확인으로 표시한다.
```

### 2. 차트 생성 / 수정

**신규 차트 만들기, 표준 흐름:**

```
1) list_datasets({filters: [{col: "table_name", opr: "eq", value: table_name}]})  # 대상 데이터셋 찾기
2) get_dataset_columns(dataset_id)        # 사용 가능한 컬럼 확인
3) get_dataset_metrics(dataset_id)        # 사용 가능한 메트릭 확인
4) get_chart_params({viz_type})
5) create_chart({
     slice_name,
     viz_type,
     datasource_id,
     datasource_type: "table",
     params: JSON.stringify(chart_params)  # viz_type에 맞는 params
   })
6) 배치를 요청한 경우: add_chart_to_dashboard({chart_id, dashboard_id})
```

**기존 차트 수정:**

```
get_current_chart_config({chart_id})   # 항상 먼저 현재 config를 읽고
→ 필요한 필드만 덮어쓰기
get_chart_params({viz_type})
update_chart({chart_id, params: merged_params})
```

> `update_chart`는 머지가 아니라 덮어쓰기에 가깝다. 반드시 현재 config를 먼저 읽고 수정 필드만 바꿔서 전체를 다시 보내라.

### 3. 차트 필터 제어

```
get_chart_filters(chart_id)               # 현재 필터 dict 확인
set_chart_filters(chart_id, filters)      # 필터 덮어쓰기
```

필터 구조는 차트마다 `adhoc_filters` / `filters` / `time_range` 형태가 섞여 있으므로 반드시 **get으로 먼저 모양을 확인**한다.

### 4. 데이터셋 관리

```
list_datasets({filters: [{col: "table_name", opr: "eq", value: table_name}]})
get_dataset({id: dataset_id})
get_dataset_columns(dataset_id)
get_dataset_metrics(dataset_id)
refresh_dataset_schema(dataset_id)        # 원천 테이블 변경 후 재동기화
```

**데이터셋 스키마가 바뀌었을 때:**

```
1) refresh_dataset_schema(dataset_id)
2) get_dataset_columns(dataset_id) 로 결과 확인
3) 컬럼 메타데이터 변경을 요청받으면 해당 컬럼 종류와 필드를 지원하는 도구가 있는지 확인한다. 지원하면 변경 후 다시 조회한다. 지원하지 않으면 변경할 수 없는 필드를 알린다.
```

### 5. 메트릭 & 계산된 컬럼

```
create_dataset_metric({dataset_id, metrics: [{
  metric_name: "total_gmv",
  expression: "SUM(gmv)",
  verbose_name: "Total GMV",
  d3format: ",.2f"
}]})

create_calculated_column({dataset_id, columns: [{
  column_name: "order_month",
  expression: "DATE_TRUNC('month', created_at)",
  type: "TIMESTAMP"
}]})
```

**삭제 전 의존성 조사.** 대상 데이터셋의 차트를 마지막 페이지까지 읽는다. 설치 버전과 도구가 네이티브 필터와 표시 컨트롤의 대상까지 포함하는 의존성 조회를 지원하면 그 결과에서 영향받는 대시보드를 찾는다. 그렇지 않으면 접근 가능한 대시보드의 모든 페이지를 읽고 각각의 차트, 네이티브 필터, 표시 컨트롤을 확인한다. 해당 데이터셋으로 만든 차트가 없어도 대시보드에서 참조할 수 있다.

메트릭이나 컬럼을 삭제할 때는 이 데이터셋의 차트 설정과 필터·표시 컨트롤이 사용하는 필드까지 확인한다. 삭제 승인을 요청하기 전에 확인된 참조와 권한 또는 메타데이터 부족으로 확인할 수 없었던 범위를 알린다. 이 조사에는 Superset 조회 도구를 사용한다.

### 6. SQL Lab

```
execute_sql(database_id, sql, schema?)    # 조회/검증용 SELECT
```

가상 데이터셋 하나의 SQL 치환을 요청받으면 해당 SQL을 읽고 검색 문자열이 나타나는 모든 위치를 확인한 뒤 수정한다. 저장 후 같은 데이터셋을 다시 읽어 결과를 검증한다. 저장된 쿼리를 수정할 때는 저장 쿼리 전용 도구의 지원 여부를 확인한다.

```
get_dataset({id: dataset_id})
find_and_replace_in_sql({dataset_id, find_string, replace_string})
get_dataset({id: dataset_id})
```

`execute_sql` 은 **읽기 전용 검증**용으로만 쓴다. DDL/DML은 원천 DB 관리 파이프라인을 거쳐야 한다.

## 일관된 작업 템플릿

### Template A: 신규 차트를 대시보드에 붙이기

```
1. list_datasets → dataset_id
2. get_dataset_columns / get_dataset_metrics → 사용할 필드 확정
3. get_chart_params({viz_type}) → create_chart({slice_name, viz_type, datasource_id, datasource_type: "table", params: JSON.stringify(chart_params)}) → chart_id
4. get_current_chart_config({chart_id}) → 제대로 저장됐는지 검증
5. list_dashboards → dashboard_id
6. add_chart_to_dashboard({chart_id, dashboard_id})
7. get_dashboard_charts(dashboard_id) → 포함됐는지 확인
```

### Template B: 차트 필터 업데이트, 안전판

```
1. get_current_chart_config({chart_id})      # 현재 전체 config 스냅샷
2. get_chart_filters(chart_id)             # 현재 필터
3. 사용자가 원하는 변경사항 반영한 new_filters 계산
4. set_chart_filters(chart_id, new_filters)
5. get_chart_filters(chart_id) 로 반영 재확인
```

### Template C: 데이터셋에 메트릭 추가 + 차트에 반영

```
1. get_dataset_metrics(dataset_id)         # 중복 금지 — 이미 있는지 체크
2. create_dataset_metric({dataset_id, metrics: [metric]})
3. list_charts({filters: [{col: "slice_name", opr: "eq", value: chart_name}]}) # 메트릭이 들어갈 차트 탐색
4. 대상 차트마다:
     get_current_chart_config({chart_id}) → datasource_id가 대상 dataset_id와 같은지 확인
     get_chart_params({viz_type}) → params 수정 → update_chart({chart_id, params: merged_params})
5. get_current_chart_config({chart_id}) 로 메트릭이 실제로 사용 중인지 확인
```

## 시각화 파라미터

차트를 만들거나 파라미터를 바꾸기 전에 `get_chart_params({viz_type})`로 해당 유형의 스키마를 읽는다. 같은 유형의 기존 차트에서 예시 값이 필요하면 `get_current_chart_config({chart_id})`로 확인한다. 컬럼과 메트릭이 대상 데이터셋에 있는지 대조한다. 도구가 지원하지 않는 시각화 유형이면 쓰기 전에 스키마를 확인할 수 없는 이유를 알린다.

## Dashboard Config 편집

```
get_dashboard_config(dashboard_id)
→ position_json / json_metadata / css 등 구조 이해
→ 필요한 필드만 덮어써서 update_dashboard_config
```

`position_json` 은 트리 구조이므로 손으로 만들지 말고 **기존 구조 위에서 최소 수정**한다. 새 차트 추가가 목적이라면 `add_chart_to_dashboard` 로 충분한 경우가 많다. config 직접 편집은 레이아웃/탭 재구성 같은 고급 작업에만.

## 실수하기 쉬운 것들

1. **ID 직접 추측 금지**
   - 항상 `list_*` 로 얻은 ID만 사용. 이전 세션 ID를 기억해 재사용하지 말 것.

2. **update 시 params 전체 유실**
   - `update_chart({chart_id, params: {metric: "x"}})` 로 호출하면 기존 params 가 날아간다.
   - 반드시 `get_current_chart_config` → spread → 변경 → 전체 params 송신.

3. **데이터셋 새로고침 없이 차트 생성**
   - 원천 테이블에 컬럼이 추가됐는데 `refresh_dataset_schema`를 안 하면 Superset은 그 컬럼을 모른다.

4. **필터 타입 혼동**
   - adhoc_filters, 즉 차트 내부 필터 vs 네이티브 대시보드 필터 vs `time_range` 는 서로 다른 필드. get으로 모양 확인 후 수정.

5. **execute_sql 남용**
   - 분석용 쿼리만. 메타데이터 수정이나 DDL은 금지. 메트릭/컬럼 변경은 전용 MCP 도구로 한다.

6. **삭제 전 영향도 확인 생략**
   - `delete_dataset` / `delete_dataset_metric` / `delete_calculated_column` 는 차트, 네이티브 필터, 표시 컨트롤에 영향을 줄 수 있다.
   - 의존성 조사 결과와 확인할 수 없었던 범위를 알리고 사용자에게 승인을 받는다.

## 검증 체크리스트

작업 완료 전에 항상 다음을 MCP 도구로 재확인:

- [ ] 대상 ID가 `list_*` 결과와 일치하는가
- [ ] 변경 전 상태를 `get_*` 로 스냅샷 잡았는가
- [ ] 변경 후 `get_*` 재호출로 반영 결과를 확인했는가
- [ ] 삭제 승인 전에 차트, 네이티브 필터, 표시 컨트롤의 참조와 확인 범위를 알렸는가
- [ ] 대시보드 배치를 요청한 경우 `get_dashboard_charts`에서 해당 대시보드에 새 차트가 표시되는가

## Quick Reference: 주요 MCP 도구

| 영역        | 도구                                                                                     |
|-------------|------------------------------------------------------------------------------------------|
| Database    | `list_databases`                                                                         |
| Dashboard   | `list_dashboards`, `get_dashboard_config`, `get_dashboard_charts`, `get_dashboard_filters`, `get_dashboard_chart_query_context`, `update_dashboard_config`, `add_chart_to_dashboard`, `remove_chart_from_dashboard` |
| Chart       | `list_charts`, `create_chart`, `update_chart`, `get_current_chart_config`, `get_chart_params`, `get_chart_filters`, `set_chart_filters` |
| Dataset     | `list_datasets`, `create_dataset`, `update_dataset`, `delete_dataset`, `get_dataset`, `get_dataset_columns`, `get_dataset_metrics`, `refresh_dataset_schema` |
| Metric      | `create_dataset_metric`, `update_dataset_metric`, `delete_dataset_metric`                |
| Calc Column | `create_calculated_column`, `update_calculated_column`, `delete_calculated_column`       |
| SQL Lab     | `execute_sql` |
| 가상 데이터셋 SQL | `find_and_replace_in_sql`                                                 |

**Remember:** Superset 작업은 읽기→확인→쓰기. MCP 도구로 정확한 ID·스키마를 확보한 뒤에만 변경한다. 추측 금지, 샘플 복제 권장.
