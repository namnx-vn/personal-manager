# SCR-01 — interactions

## Detail

- Overview is the default page; sidebar and top-bar Settings navigation switch among existing pages.
- Company VPN and Proxy Diagnostics open the existing VPN page. No new process or health request is started by Overview.
- Chrome Dev's Open action calls the existing launcher and reports its existing success/failure notice.
- Existing VPN lifecycle events and periodic asynchronous local checks continue to update the cards through the current application state.
- `None` health is shown as Not checked. Failed probes degrade the local-check summary. Neither state claims internal network access or all-proxy traffic is verified.
- Proposed modules without current implementation remain disabled and cannot navigate or execute.
- The command-search placeholder is disabled and labeled Planned; keyboard command shortcuts are not active.

## Reference

[Specification](specification.md)
