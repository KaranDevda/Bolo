# ADR-0002: Process boundaries

**Context:** the source SOP wants core, overlay and executor in separate processes so that a frozen overlay cannot block stop.

**Decision for M1:** two boundaries that exist today, and one that waits.

- The renderer is already separate: WebKit runs page content in its own process, so a frozen page does not freeze the Rust process holding the hotkey.
- The gateway is a child process reached over loopback.
- Core and executor stay in the app process, as separate crates with no dependency on Tauri.

**Why wait:** M1 can only open apps. A daemon adds IPC authentication, launch and permission-identity problems that deserve their own milestone.

**Commitment:** before the executor gains input control (M4), core and executor move out of the app process. That is a gate for M4, not an option.
