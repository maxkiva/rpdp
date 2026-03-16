# Project Structure Outline

```text
src/
  main.rs                # bootstrap, router wiring
  api/
    mod.rs
    handlers.rs          # load_date, table_data, clear, list_loaded
    dto.rs               # request/response schemas
  storage/
    mod.rs
    delta_source.rs      # wraps azure+delta+polars lazy scan (from azure_polars.rs ideas)
    query_builder.rs     # applies ReportingDate + dynamic filters
  cache/
    mod.rs
    loaded_frames.rs     # in-memory registry of loaded dates -> lazy frame metadata
  service/
    mod.rs
    load_service.rs      # orchestrates loading date slices
    table_service.rs     # reads cached lazy frame, applies filters, returns rows
  config.rs              # env/config parsing (azure account, table uri, auth, limits)
  error.rs               # unified app errors -> HTTP mapping
```

## Responsibilities

- `src/main.rs`:
  Initializes runtime, logging, app state, and router wiring.

- `src/api/mod.rs`:
  API module entry point and exports.

- `src/api/handlers.rs`:
  HTTP handlers for `load_date`, `table_data`, `clear`, and `list_loaded`.

- `src/api/dto.rs`:
  Request/response DTOs used by handlers.

- `src/storage/mod.rs`:
  Storage module entry point and exports.

- `src/storage/delta_source.rs`:
  Azure Delta Lake integration and lazy parquet scanning.

- `src/storage/query_builder.rs`:
  Applies `ReportingDate` and dynamic query filters on `LazyFrame`.

- `src/cache/mod.rs`:
  Cache module entry point and exports.

- `src/cache/loaded_frames.rs`:
  In-memory registry keyed by date with frame metadata (for example row count and loaded timestamp).

- `src/service/mod.rs`:
  Service layer entry point and exports.

- `src/service/load_service.rs`:
  Orchestrates loading date slices from storage into cache.

- `src/service/table_service.rs`:
  Reads cached lazy frames, applies optional filters, and returns data payloads.

- `src/config.rs`:
  Configuration loading and validation from environment variables.

- `src/error.rs`:
  Unified application errors and mapping to HTTP responses.
