# API Contracts

## Applicability

The current app starts WSL with `std::process::Command` and exchanges child input/output over stdin/stdout/stderr. UI worker results use in-process `std::sync::mpsc` events. This is an observed implementation boundary, not a stable public IPC or CLI contract. No named-pipe/socket IPC or HTTP API operations were found; `api/API_CATALOG.json` is empty.

No database or structured feature-store schema exists. Do not infer an IPC contract or schema from the HTML concepts. Any new persistent feature or external API needs an approved contract and data model first.

Mock: Fixture synthetic chỉ trong test, không fallback production.

## Operations

N/A — see applicability.
