# Risk register

| # | Risk | Evidence so far | Response | Owner action needed |
|---|---|---|---|---|
| 0 | **macOS 27.3 restricts controlling other apps** to new, narrower permissions | Apple release notes, 14 Dec 2026; see COMPUTER_CONTROL.md | Prefer direct and extension routes; test the permission flow in M2 before designing M4 | A Mac on 27.3 |
| 1 | Hinglish and Hindi commands misheard | Local model confused short Hindi app names in a small synthetic trial | Two readings, grammar choice, ask when unsure; provider benchmark in M2 | Record consented clips |
| 16 | **A misheard name opens the wrong app** | Once, on synthetic speech: an app that is not installed was heard as Finder. The local model's sample commands name Finder, which may pull it that way | Counted separately in the voice benchmark; if real clips show it, ask when the two readings disagree | Record consented clips |
| 2 | No stable signing identity, so macOS may forget permissions on each rebuild | No Xcode, no identity on this Mac | Install Xcode and use one development certificate | Yes |
| 3 | Name not cleared | SOP reports similar products | One-file rename; no public use | Trademark search |
| 4 | Provider terms allow training on audio | Deepgram and Cartesia by default; Sarvam's documents conflict | No user audio to any provider without opt-out or written terms | Accounts and terms |
| 5 | Disk nearly full (about 16 GB free) | Measured | Small models, one build directory, no Docker | Free some space |
| 6 | Cost per active hour | SOP estimate uses old prices | Redo with M2 usage data | No |
| 7 | WhatsApp restricts an account | No supported route for personal accounts | Draft-only | No |
| 8 | Core shares a process with the shell | ADR-0002 | Split before input control | No |
| 9 | Echo triggers the agent on speakers | Not tested; M1 listens only while the key is held | Echo cancellation in M3 | No |
| 10 | One developer carries everything | Plan | Gates, small milestones | Weekly hours |
| 11 | Smart Turn ends Hindi turns early | Vendor benchmark: 8.6% false turn-ends | Separate threshold, longer wait inside numbers | No |
| 12 | System voice licence for commercial use unknown | Not checked | Development only | No |
| 13 | Stop hotkey may not fire while another app uses secure keyboard entry | Apple documents this for event taps, not for our hotkey type | Test directly; offer a menu bar stop | No |
| 15 | Local speech alone exceeds the memory target | 425 MB gateway against 250 MB in total | Decide in M2 with the provider choice; unload the model when idle | No |
| 14 | Transparent overlay raises GPU use | Open Tauri issue 15471 | Measure idle and active; small window, no idle frames | No |
