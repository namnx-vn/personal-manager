# SCR-01 — ui-delta

## Detail

- Default to an Overview dashboard with the screenshot's dark slate/teal workspace shell.
- Keep native window decorations and the current Rust/eframe stack.
- Keep the command-search control visually present but disabled and labeled Planned; no command registry exists.
- Group sidebar navigation by Workspace, Developer, AI & Automation, and Personal. Overview, Network & VPN, Browsers, and Settings are active; proposed screens without code are visibly disabled.
- Show cards for Company VPN, local Proxy diagnostics, and Chrome Dev. VPN state and proxy summary come from existing in-memory application state. Chrome Dev launches through the existing fixed launcher.
- Show the proposed module grid. The three existing capabilities are actionable; all other modules are inert and marked Planned.
- Keep the VPN detail page's health-check warning and show that internal network access is not tested on Overview.
- At narrower widths, reduce the card grid from three columns to two and allow vertical scrolling.

## Reference

[Specification](specification.md)
