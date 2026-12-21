# Definition of done

A task is complete when its implementation conforms to [ARCHITECTURE.md](ARCHITECTURE.md), preserves approved behavior, passes architecture validation, formatting, clippy, and applicable tests, satisfies [SECURITY_RULES.md](SECURITY_RULES.md), updates relevant docs and `CONTEXT.md`, and records actual evidence and remaining limits.

Windows/WSL runtime acceptance is separate from portable tests. No unverified VPN, proxy, Chrome, routing, or kill-switch claim is acceptable. Do not commit, push, deploy, change permissions, install dependencies, or change live network/firewall state without the required authorization.

The Windows CI job is named `Quality gates / windows`. If repository branch protection is available, maintainers should require that status check. Branch protection and repository permissions have not been changed.
