# no-comments

Zero-tolerance comment linter for Rust. Every comment — `//`, `/* */`, `///`, `//!` —
is an error. Invariants get codified in code; if they can't, the problem bubbles up to
the user. Never a comment, never a workaround.

Rule: [`no-comments.md`](no-comments.md) · Why zero-tolerance:
[ADR 0001](docs/adr/0001-zero-tolerance.md)

## Install

```sh
cargo install --git https://github.com/reenl/rust-no-comments
```

## Quick start

```sh
cd your-rust-repo
no-comments check              # scan the current directory
no-comments check src tests    # or specific paths
```

Violations look like this:

```
error[no-comments]: src/foo.rs:42
  // callers hold the workspace lock

No workarounds — these comments must not exist. Solve them in code: type-level
guarantee first, runtime check second. If you cannot solve them in code, bubble
the problem up to the user.
```

Exit codes: `0` clean · `1` violations · `2` analysis could not run (bad file,
invalid UTF-8, invalid config).

## Exclude generated or upstream sources

`no-comments.toml` in the repo root (or pass `--config`):

```toml
exclude = ["generated/**", "vendor/**"]
```

Gitignore-style patterns. That's the only knob — no budgets, no suppression
comments, by design.

## Wire into CI

```sh
no-comments check || exit 1
```

Comment-like text inside string/raw/byte/char literals never false-positives;
the scanner uses rustc's own lexer.
