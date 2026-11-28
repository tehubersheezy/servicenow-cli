<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn scores

Performance Analytics scorecard operations.

**Commands**

- [`sn scores list`](#sn-scores-list): List scorecards (GET /api/now/pa/scorecards).
- [`sn scores favorite`](#sn-scores-favorite): Mark a scorecard as a favorite (POST /api/now/pa/scorecards).
- [`sn scores unfavorite`](#sn-scores-unfavorite): Remove a scorecard from favorites (DELETE /api/now/pa/scorecards).

## sn scores list

List scorecards (GET /api/now/pa/scorecards).

```text
sn scores list [--uuid UUID] [--breakdown BREAKDOWN] \
    [--breakdown-relation BREAKDOWN_RELATION] \
    [--elements-filter ELEMENTS_FILTER] [--favorites] [--key] [--target] \
    [--contains CONTAINS] [--tags TAGS] [--per-page PER_PAGE] [--page PAGE] \
    [--sort-by SORT_BY] [--sort-dir SORT_DIR] [--display-value DISPLAY_VALUE] \
    [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Flags**

- `--uuid UUID`: Comma-separated scorecard UUIDs. Also spelled `--sysparm-uuid`.
- `--breakdown BREAKDOWN`: Breakdown sys_id. Also spelled `--sysparm-breakdown`.
- `--breakdown-relation BREAKDOWN_RELATION`: Breakdown relation sys_id. Also spelled `--sysparm-breakdown-relation`.
- `--elements-filter ELEMENTS_FILTER`: Elements filter sys_id. Also spelled `--sysparm-elements-filter`.
- `--favorites`: Return only favorites. Also spelled `--sysparm-favorites`.
- `--key`: Return only key indicators. Also spelled `--sysparm-key`.
- `--target`: Return only indicators with a target. Also spelled `--sysparm-target`.
- `--contains CONTAINS`: Comma-separated substrings to search for. Also spelled `--sysparm-contains`.
- `--tags TAGS`: Comma-separated tag sys_ids to filter by. Also spelled `--sysparm-tags`.
- `--per-page PER_PAGE`: Number of results per page (default 10, max 100). Also spelled `--sysparm-per-page`. Default: `10`.
- `--page PAGE`: Page number (default 1). Also spelled `--sysparm-page`. Default: `1`.
- `--sort-by SORT_BY`: Field to sort by. Also spelled `--sysparm-sortby`. Values: `VALUE`, `CHANGE`, `CHANGEPERC`, `GAP`, `GAPPERC`, `NAME`, `ORDER`, `DEFAULT`, `INDICATOR_GROUP`, `FREQUENCY`, `TARGET`, `DATE`, `DIRECTION`.
- `--sort-dir SORT_DIR`: Sort direction. Also spelled `--sysparm-sortdir`. Values: `ASC`, `DESC`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--display DISPLAY`: Display value: true, false, or all. Also spelled `--sysparm-display`. Values: `true`, `false`, `all`.
- `--exclude-reference-link`: Exclude reference link URLs from the response. Also spelled `--sysparm-exclude-reference-link`.
- `--include-scores`: Include historical score data. Also spelled `--sysparm-include-scores`.
- `--from FROM`: Start of score date range (ISO-8601). Also spelled `--sysparm-from`.
- `--to TO`: End of score date range (ISO-8601). Also spelled `--sysparm-to`.
- `--step STEP`: Step between scores. Also spelled `--sysparm-step`.
- `--limit LIMIT`: Maximum number of scores to return (-1 = all). Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`.
- `--include-available-breakdowns`: Include available breakdowns in the response. Also spelled `--sysparm-include-available-breakdowns`.
- `--include-available-aggregates`: Include available aggregates in the response. Also spelled `--sysparm-include-available-aggregates`.
- `--include-realtime`: Include real-time score data. Also spelled `--sysparm-include-realtime`.
- `--include-target-color-scheme`: Include target color scheme. Also spelled `--sysparm-include-target-color-scheme`.
- `--include-forecast-scores`: Include forecast scores. Also spelled `--sysparm-include-forecast-scores`.
- `--include-trendline-scores`: Include trendline scores. Also spelled `--sysparm-include-trendline-scores`.
- `--include-prediction-interval`: Include prediction interval data. Also spelled `--sysparm-include-prediction-interval`.

## sn scores favorite

Mark a scorecard as a favorite (POST /api/now/pa/scorecards).

```text
sn scores favorite UUID [GLOBAL_FLAG ...]
```

**Arguments**

- `UUID`: Scorecard UUID.

## sn scores unfavorite

Remove a scorecard from favorites (DELETE /api/now/pa/scorecards).

```text
sn scores unfavorite UUID [GLOBAL_FLAG ...]
```

**Arguments**

- `UUID`: Scorecard UUID.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
