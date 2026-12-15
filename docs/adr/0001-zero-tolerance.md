# Zero tolerance instead of comment budgets

The checker rejects every comment — line, block, and doc — with no budget and no
in-file suppression. Budget-based linters (fuck-ai-comments being the most developed
example) allow a small quota of comments per owner. We rejected that for this repo's
purpose.

## Considered Options

- **Budgets** (N lines per function/type/file, attestation against drift): permits
  judgment, but the budget itself becomes the workaround surface — agents optimize to
  the quota ("it's within budget") instead of asking whether the comment should exist
  at all.
- **Density target as policy** (~1 comment per 10k lines, per the source ADR): not
  mechanically enforceable as a gate without becoming a budget with extra steps.

## Consequences

- The sanctioned "single-line function summary" from the source ADR is human review
  judgment, not a lint exemption. A mechanical carve-out for "short `//` above an
  item" would be the first loophole agents write to.
- Doc comments are banned too: an invariant written in a doc comment is still a
  workaround. This crate dogfoods the rule — its own source carries no comments;
  help text lives in clap attributes.
- No in-file suppression of any kind. The only configuration is `exclude` (paths for
  generated or upstream-preserved sources), a repo-owner decision an agent cannot
  grant itself mid-task.

The diagnostic is the contract with the AI agent: solve the invariant in code
(type-level guarantee first, runtime check second); if it cannot be solved in code,
bubble the problem up to the user. The checker never files tickets itself.
