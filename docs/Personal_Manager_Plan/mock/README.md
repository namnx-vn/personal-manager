# Mock implementation plan

## Policy

Synthetic fixtures chỉ test.

## Adapter

Reuse existing dev/test transport; keep logical operations isolated, fail closed on unmatched calls in mock mode, no production fallback, fixtures synthetic. Verify production build and real API separately.

## Scenarios

| ID | Operation | Case | Expected |
| --- | --- | --- | --- |

## Examples

[Examples](examples.json) are proposed, not executed; runnable reference only if separately supplied and tested.
