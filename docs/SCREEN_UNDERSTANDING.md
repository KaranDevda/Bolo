# Screen understanding

**Status: not built (M4).** M1 captures nothing, and the companion says so.

## Rules

1. Active window by default. Full display only for a task that needs it, with permission.
2. Accessibility tree first: role, name, value, state, bounds, actions.
3. Screenshot only to fill gaps, only when the screen changed, at most two per second.
4. Redact on the device before anything leaves: password fields, blocked apps, card numbers, one-time codes, Aadhaar, PAN, and user patterns.
5. Crop and scale to the useful region.
6. Never write screenshots to disk.
7. The screen indicator reflects the capture stream itself. If the stream exists, it is lit.

```mermaid
flowchart LR
  A[Window in scope] --> B{App blocked?}
  B -->|Yes| X[Nothing captured]
  B -->|No| C[Accessibility tree] --> D{Enough?}
  D -->|Yes| R[Redact] --> M[Model, labelled as data]
  D -->|No| S[Screenshot of region] --> R
```

## Platform APIs

| | macOS | Windows | Linux |
|---|---|---|---|
| Capture | ScreenCaptureKit, `SCScreenshotManager` | Windows.Graphics.Capture | PipeWire through the portal |
| Tree | AXUIElement | UI Automation | AT-SPI2 |

macOS notes: since macOS 15 users are asked again from time to time to allow screen recording. Apple's system picker (`SCContentSharingPicker`) is the route it recommends and should be tested first in M4.

## Before building

Prototype in M2: read the front window's tree in Finder, Chrome, VS Code, Terminal and WhatsApp, and record how complete each tree is. Reading the tree is governed by the permission changes described in [COMPUTER_CONTROL.md](COMPUTER_CONTROL.md).
