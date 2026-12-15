# rust-no-comments

A reusable rule for AI agents: **codify invariants instead of commenting them**, and
when a comment can't survive, file an issue — no workarounds.

Extracted from [git-server ADR 0003](https://github.com/reenl/git-server) and packaged
so it can be dropped into any repo.

## Re-use

1. Copy [`no-comments.md`](no-comments.md) into the target repo (e.g. `docs/no-comments.md`).
2. Add one line to that repo's `AGENTS.md`:

   ```markdown
   Comments: follow docs/no-comments.md — invariants become issues, not comments.
   ```

   The pointer line is what makes agents reach for the rule; word it so "comment" is
   the trigger.
3. If the repo has a linter or review agent, point its comment rule at `no-comments.md`
   so its violation message carries the "no workarounds, file an issue" instruction.
