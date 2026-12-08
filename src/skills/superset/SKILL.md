---
name: superset
description: "Apache Superset via MCP: dashboards, charts, datasets, metrics, calculated columns, filters, SQL Lab. Use when working in Superset. 슈퍼셋, 대시보드 생성, 차트 수정, 데이터셋 메트릭, BI 분석."
---

# Apache Superset via MCP

Practical patterns for managing Apache Superset dashboards, charts, datasets, and SQL Lab through MCP tools such as `mcp__superset__*`.

## When to Use

Use immediately when the MCP tools are connected and the task is one of:
- Exploring or auditing dashboards / charts / datasets
- Creating new charts or changing params/filters on existing charts
- Adding or modifying dataset columns, metrics, calculated columns
- Validating queries in SQL Lab or editing one virtual dataset's SQL
- Attaching/detaching charts to dashboards or editing dashboard config

**Resolve IDs and schemas through MCP.** Always use MCP for anything that requires precise IDs or schemas.

**Use verified Superset UI information.** Do not reproduce the Superset web UI from memory or guess from screenshots.

## Required call order: Discovery → Read → Write

Superset is an ID-based API, so every mutating operation must follow three steps:

1. **Discovery**: find candidate targets with `list_*`.
2. **Read**: fetch current state with `get_*` and validate the schema.
3. **Write**: call `create_*` / `update_*` / `set_*`.

```
ex) Change chart filters
  list_charts({filters: [{col: "slice_name", opr: "eq", value: "user_funnel"}]}) → resolve chart_id
  get_chart_filters(chart_id) → understand current filter shape
  set_chart_filters(chart_id, new_filters)
```

> Skipping the middle step makes it easy to break a chart with non-existent columns/metrics. **Read current state first.**

## Core Workflows

### 1. Dashboard exploration

For a full inventory, start at `page=0` and collect each page of dashboards. Increment the page until the collected count reaches the returned total or a page is empty.

```
list_dashboards({page: 0, page_size: 50, order_column: "id", order_direction: "asc"})
get_dashboard_config(dashboard_id)       # metadata + layout
get_dashboard_charts(dashboard_id)       # charts contained
get_dashboard_filters(dashboard_id)      # native filters
get_dashboard_chart_query_context(...)   # actual query context per chart
```

**Pattern: "tell me which tables this dashboard uses"**

```
1) get_dashboard_charts(id) → chart ids
2) for each chart_id call get_current_chart_config({chart_id}) → collect datasource_id
3) Read get_dashboard_filters and get_dashboard_config. Collect the target dataset IDs from native filters and display controls, including targets with no chart.
4) Merge those IDs with chart datasource IDs and call get_dataset once for each distinct dataset.
5) For a physical dataset, record database, schema and table. For a virtual dataset, inspect its SQL and trace FROM and JOIN sources through aliases, CTEs and subqueries.
6) Mark unresolved template branches, views without definitions and inaccessible sources as unverified.
```

### 2. Chart create / update

**Create a new chart, standard flow:**

```
1) list_datasets({filters: [{col: "table_name", opr: "eq", value: table_name}]})  # find target dataset
2) get_dataset_columns(dataset_id)        # available columns
3) get_dataset_metrics(dataset_id)        # available metrics
4) get_chart_params({viz_type})
5) create_chart({
     slice_name,
     viz_type,
     datasource_id,
     datasource_type: "table",
     params: JSON.stringify(chart_params)  # params required by viz_type
   })
6) If placement was requested: add_chart_to_dashboard({chart_id, dashboard_id})
```

**Modify an existing chart:**

```
get_current_chart_config({chart_id})   # always read current config first
→ overwrite only the fields you need
get_chart_params({viz_type})
update_chart({chart_id, params: merged_params})
```

> `update_chart` is closer to overwrite than merge. Always read the current config first, change only the target fields, and send the whole thing back.

### 3. Chart filter control

```
get_chart_filters(chart_id)               # current filter dict
set_chart_filters(chart_id, filters)      # overwrite filters
```

Filter shape varies by chart, with `adhoc_filters` / `filters` / `time_range` mixed, so always **inspect the current shape with `get`** before you mutate.

### 4. Dataset management

```
list_datasets({filters: [{col: "table_name", opr: "eq", value: table_name}]})
get_dataset({id: dataset_id})
get_dataset_columns(dataset_id)
get_dataset_metrics(dataset_id)
refresh_dataset_schema(dataset_id)        # resync after upstream table changes
```

**When the dataset schema has changed:**

```
1) refresh_dataset_schema(dataset_id)
2) get_dataset_columns(dataset_id) to verify
3) For a requested column metadata edit, check which tool supports that column kind and field. Apply supported edits and read back the column. Report any field the available tools cannot edit.
```

### 5. Metrics & calculated columns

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

**Check dependencies before deletion.** For a dataset, list every page of its charts. Identify affected dashboards with a dependency lookup if the installed version and available tool include native filter and display control targets. Otherwise page through every accessible dashboard and inspect its charts, native filters and display controls. A dashboard can reference the dataset without having a chart on it.

For a metric or column, inspect the chart configurations and the fields used by filters and display controls on that dataset. Report confirmed references and anything hidden by permissions or missing metadata before requesting deletion approval. Use the Superset read tools for this investigation.

### 6. SQL Lab

```
execute_sql(database_id, sql, schema?)    # SELECT-only validation
```

For a requested SQL replacement in one virtual dataset, read its SQL and check every occurrence of the exact search text before updating it. Read the dataset again to verify the result. For a saved query, use a tool that explicitly targets saved queries if one is available.

```
get_dataset({id: dataset_id})
find_and_replace_in_sql({dataset_id, find_string, replace_string})
get_dataset({id: dataset_id})
```

`execute_sql` is for **read-only validation** only. DDL/DML must go through the source DB management pipeline.

## Consistent task templates

### Template A: attach a new chart to a dashboard

```
1. list_datasets → dataset_id
2. get_dataset_columns / get_dataset_metrics → finalize fields
3. get_chart_params({viz_type}) → create_chart({slice_name, viz_type, datasource_id, datasource_type: "table", params: JSON.stringify(chart_params)}) → chart_id
4. get_current_chart_config({chart_id}) → verify it saved correctly
5. list_dashboards → dashboard_id
6. add_chart_to_dashboard({chart_id, dashboard_id})
7. get_dashboard_charts(dashboard_id) → confirm inclusion
```

### Template B: update chart filters, safe variant

```
1. get_current_chart_config({chart_id})      # snapshot full config
2. get_chart_filters(chart_id)             # current filters
3. compute new_filters from the user's request
4. set_chart_filters(chart_id, new_filters)
5. get_chart_filters(chart_id) to verify
```

### Template C: add a metric to a dataset and apply it to charts

```
1. get_dataset_metrics(dataset_id)         # avoid duplicates
2. create_dataset_metric({dataset_id, metrics: [metric]})
3. list_charts({filters: [{col: "slice_name", opr: "eq", value: chart_name}]}) # find target charts
4. for each target chart:
     get_current_chart_config({chart_id}) → confirm datasource_id matches dataset_id
     get_chart_params({viz_type}) → edit params → update_chart({chart_id, params: merged_params})
5. get_current_chart_config({chart_id}) to verify the metric is in use
```

## Visualization parameters

Read the schema for the selected visualization with `get_chart_params({viz_type})` before creating or editing its parameters. A saved chart of the same type can supply example values via `get_current_chart_config({chart_id})`. Verify columns and metrics against the target dataset. For an unsupported visualization type, report the schema limitation before writing.

## Dashboard config edits

```
get_dashboard_config(dashboard_id)
→ understand position_json / json_metadata / css
→ overwrite only required fields via update_dashboard_config
```

`position_json` is a tree, so don't hand-craft it; **make minimal edits on top of the existing structure**. If your goal is just to add a chart, `add_chart_to_dashboard` is usually enough. Direct config edits are for advanced layout/tab restructuring.

## Common mistakes

1. **Don't guess IDs**
   - Use only IDs returned from `list_*`. Don't reuse IDs from a previous session.

2. **Update wiping out params**
   - `update_chart({chart_id, params: {metric: "x"}})` will drop the rest of params.
   - Always do `get_current_chart_config` → spread → modify → send the full params.

3. **Creating a chart without refreshing the dataset**
   - If the upstream table added a column and `refresh_dataset_schema` wasn't called, Superset doesn't know about it.

4. **Filter type confusion**
   - adhoc_filters, which are chart-internal, vs native dashboard filter vs `time_range` are different fields. Inspect via `get` first.

5. **Abusing execute_sql**
   - Analysis queries only. No metadata edits or DDL. Metric/column changes go through the dedicated MCP tools.

6. **Skipping impact analysis before delete**
   - `delete_dataset` / `delete_dataset_metric` / `delete_calculated_column` can affect charts, native filters and display controls.
   - Report the dependency check and its visibility limits before obtaining user approval.

## Verification checklist

Always re-verify with MCP tools before declaring done:

- [ ] Target ID matches the `list_*` result
- [ ] Pre-change state captured via `get_*`
- [ ] Post-change state confirmed by re-calling `get_*`
- [ ] For deletes, chart, native filter and display control references and visibility limits were reported before approval
- [ ] If dashboard placement was requested, `get_dashboard_charts` lists the new chart on the requested dashboard

## Quick Reference: key MCP tools

| Area        | Tools                                                                                     |
|-------------|------------------------------------------------------------------------------------------|
| Database    | `list_databases`                                                                         |
| Dashboard   | `list_dashboards`, `get_dashboard_config`, `get_dashboard_charts`, `get_dashboard_filters`, `get_dashboard_chart_query_context`, `update_dashboard_config`, `add_chart_to_dashboard`, `remove_chart_from_dashboard` |
| Chart       | `list_charts`, `create_chart`, `update_chart`, `get_current_chart_config`, `get_chart_params`, `get_chart_filters`, `set_chart_filters` |
| Dataset     | `list_datasets`, `create_dataset`, `update_dataset`, `delete_dataset`, `get_dataset`, `get_dataset_columns`, `get_dataset_metrics`, `refresh_dataset_schema` |
| Metric      | `create_dataset_metric`, `update_dataset_metric`, `delete_dataset_metric`                |
| Calc Column | `create_calculated_column`, `update_calculated_column`, `delete_calculated_column`       |
| SQL Lab     | `execute_sql` |
| Virtual dataset SQL | `find_and_replace_in_sql`                                                 |

**Remember:** Superset work is read → verify → write. Always nail down accurate IDs/schemas via MCP before mutating. No guessing, prefer sample cloning.
