# Rule: codify invariants instead of commenting them

Source: extracted from git-server ADR 0003. Apply this rule to any repo an AI agent
writes code in.

## The order

Type-level guarantee first, runtime check second, comment last. A comment adds context
for a reader who already understands the code; it does not explain what the code does,
and it does not explain why wrong code is still allowed to exist.

There is no density target and no allowance: every comment is a violation. The earlier
"roughly one comment per 10k lines" budget was replaced by zero tolerance — budgets are
how corpora grow back.

## What to do with a comment

For every comment, pick exactly one of:

1. **Delete it** — it restates the code, or narrates a design that no longer exists.
2. **Move it** — it carries an externally-sourced fact (how a third-party system behaves);
   relocate to `docs/` or the issue tracker.
3. **Codify it** — it states an invariant ("callers hold the workspace lock",
   "must be one compare-and-swap transaction", "call foo first"). An invariant in prose
   is a defect with a workaround attached: solve it in code — type-level guarantee
   first, runtime check second — and delete the comment.

## When the linter flags a comment

No workarounds are allowed. Do not silence the lint, do not reword the comment to slip
past it, and do not keep the comment with a suppression marker. Solve the invariant in
the same change; if you cannot solve it in code, bubble the problem up to the user —
never write it down in a comment.

## Enforcement

The [`no-comments`](https://github.com/reenl/rust-no-comments) binary enforces this
mechanically: `no-comments check` in CI, exit 1 on any comment.

## Completion criterion

`no-comments check` exits 0; every removed invariant is codified in code or bubbled
up to the user.
