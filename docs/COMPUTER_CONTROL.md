# Computer control

## Route order

1. Direct API, file operation or exact command. **M1 uses only this, to open apps.**
2. Browser extension and page structure.
3. Accessibility action.
4. Mouse and keyboard at coordinates, last resort, re-observed immediately before.

## One action

Understand, plan, observe, propose one typed action, policy, act, verify. An action succeeds only when its expected change is observed. Limits: 10 steps in the MVP and never more than 40 or 10 minutes; two failures on a step, then one other route, then ask. User input on mouse or keyboard pauses the agent. Anything that sends, pays, submits or deletes is never retried after an uncertain result.

## Opening an app, M1

| Step | How |
|---|---|
| Resolve | Match the spoken name against apps actually installed, plus aliases in `adapters/system_apps/aliases.toml` |
| Act | `/usr/bin/open -b <bundle id>`, no shell |
| Verify | Ask the system whether that bundle is running and in front, for up to 8 seconds |
| Report | Three honest outcomes: in front, running but not in front, not confirmed |

## macOS 27.3 changes the plan

Released 14 December 2026. [Apple's notes](https://developer.apple.com/documentation/macos-release-notes/macos-27_3-release-notes) split the old permission for controlling other apps:

- **Accessibility** is now meant for assistive technology.
- Reading other apps and sending input moves toward a new **System & App Protection Override**, and toward per-app grants marked "Ask First" or "At Any Time", with a system indicator.
- Existing grants continue.

What this means here:

1. This Mac runs macOS 15.6.1, so **nothing built on it proves behaviour on 27.3**. M2 needs a 27.3 machine.
2. Routes 1 and 2 gain value because they avoid the permission. Adapters should exhaust them first.
3. Onboarding must explain two different permission systems.
4. Not verified: whether the prompt API works in the final release, and whether global hotkeys are affected.

## Limits we will state plainly

| OS | Limit |
|---|---|
| macOS | Permissions follow the code signature. An ad-hoc signature changes every build, so macOS asks again. Keyboard events can be withheld during secure entry; effect on our stop hotkey is **untested**. |
| Windows | [`SendInput`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) cannot reach elevated apps and does not report why. The UAC screen is out of reach. |
| Linux | Wayland needs the [GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) and RemoteDesktop portals, each with consent. Tauri's hotkey plugin is X11 only. GNOME has no layer-shell, so the companion becomes a small normal window there. |
