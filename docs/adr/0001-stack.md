# ADR-0001: Stack

**Decision:** Tauri 2 shell, Rust core, React and TypeScript UI, Python gateway.

| Option | For | Against |
|---|---|---|
| **Tauri 2** | Core and shell share Rust; small memory footprint; native hotkeys and windows | WebKit on Linux varies; overlay needs macOS private API, which rules out the Mac App Store |
| Electron | Same renderer everywhere | Large idle memory against a 250 MB target; second language for native work |
| Swift, then native per OS | Best macOS feel | Three UIs for one developer |

**Revisit if** the companion cannot float over full-screen apps, or the Linux web view blocks a required behaviour. Measure before switching.

**Consequence:** distribution is a signed, notarised download, not the App Store.
