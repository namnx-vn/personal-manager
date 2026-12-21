# Browser feature

## Purpose and interface

Own the existing opt-in Chrome Dev launcher contract. The fixed Windows executable and isolated development profile are implemented by `ChromeDevLauncher`.

## Dependencies and security

Use the platform process boundary and structured arguments. Do not add shell execution, normal-browser profile management, proxy-routing claims, or automatic launch without an approved task. Preserve the visible warning that `--disable-web-security` is enabled.

## Testing

Test the fixed argument policy without launching Chrome. Manual launch acceptance is separate and must be recorded accurately.

Follow root `AGENTS.md` and `docs/architecture/ARCHITECTURE.md`; this scoped file does not weaken them.
