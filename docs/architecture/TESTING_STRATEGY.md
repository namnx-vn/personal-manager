# Testing strategy

Test pure state transitions and input/result mapping without WSL, OpenVPN, Tinyproxy, Chrome, credentials, or company endpoints. Use synthetic fixtures only. Keep adapter tests at safe boundaries and inject fakes into application workflows. Do not treat local port/tunnel status as proof of internal network connectivity.

Windows and WSL-dependent acceptance is recorded separately from CI. Never automatically connect to a real VPN or change host routing/firewall in CI. No test may require secrets or a real profile.

Required local gates, where supported:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
.
scripts\architecture\check_architecture.ps1
.
tests\architecture\test_architecture.ps1
```

For this single-package repository `--workspace` is equivalent to checking the one package. Record unavailable toolchains and Windows/WSL manual results explicitly; never claim unrun checks.
