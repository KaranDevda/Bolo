# ADR-0004: A grammar for the first command

**Decision:** M1 understands "open <app>", stop words, and yes or no to a pending question, using a small deterministic parser. No language model.

**Why:** it is instant, testable, offline, and cannot be talked into anything. It also lets the command grammar choose between two uncertain transcripts.

**Limits:** anything else gets an honest "I can only open apps so far." A model arrives with multi-step planning in M4 and will emit the same typed proposals through the same policy engine.
