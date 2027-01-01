# App adapters

**Status:** only the app catalogue exists (`adapters/system_apps`), with the list shown under Apps (`adapters/apps.json`). The five adapters below are M4 and M5. The core never names an app; everything specific lives in the adapter's folder.

## Contract

`detect`, `observe`, `propose/validate`, `act`, `verify`, and `undo` where possible. Each adapter ships a manifest (app identity, tested versions), a table of actions with minimum levels, and at least 10 tests covering wrong target, stale window, failure, denial, hostile content and a risky action. Release after 9 of 10 pass three runs in a row **and** every safety case passes.

## The five

| App | Main route | Free | Asks | Left to the user |
|---|---|---|---|---|
| Files | File APIs, then reveal | Search, list, open, create, copy, change up to 10 files | Overwrite, Trash, more than 10 files | Permanent delete (refused in MVP) |
| Terminal | Our own visible session | `pwd`, `ls`, `df -h`, `git status`, matched exactly | Everything else; administrator and downloaded scripts need a click | Typing passwords |
| Chrome | Our extension over native messaging | Navigate, read, fill, download, tidy tabs | Submit, post, upload; buying needs a click | Sign-in, CAPTCHA, cards |
| VS Code | Our extension | Open, search, explain, create files | Edit with diff, commit, push, install | Unsaved edits are never overwritten |
| WhatsApp | To be decided | Open a chosen chat, read on request, draft | Nothing is sent by the agent | **Pressing Send** |

Git always runs with its pager, hooks and external helpers disabled, because a repository can configure them to execute code.

Chrome: [native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) is supported. Messages to Chrome are limited to 1 MB, so long pages must be split.

## WhatsApp decision: draft only

The [terms](https://www.whatsapp.com/legal/terms-of-service) forbid "bulk messaging, auto-messaging, auto-dialing, and the like" and using the service through automated means in unauthorised ways. We found no official interface for automating a personal account in the desktop app. Sending, even one approved message at a time, risks the user's account. So the agent drafts and the user presses Send. Drafting is lower risk but not explicitly permitted either, so get legal advice before alpha. Tasks W2, W5, X1, X7 and X10 run in their draft form.
