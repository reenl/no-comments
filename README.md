# no-comments

Zero-tolerance comment linter for Rust source. Every comment — line, block, and doc —
is an error. The rule behind it: **codify invariants instead of commenting them**
(extracted from [git-server ADR 0003](https://github.com/reenl/git-server)); see
[`no-comments.md`](no-comments.md) and [`docs/adr/0001-zero-tolerance.md`](docs/adr/0001-zero-tolerance.md).

The diagnostic is addressed to the AI agent doing the work: no workarounds, solve the
invariant in code, and if it can't be solved in code, bubble the problem up to the
user — never write it down in a comment.

## Install

Private repo, so no crates.io:

```sh
cargo install --git https://github.com/reenl/rust-no-comments
```

## Use

```sh
no-comments check            # scan the current directory
no-comments check src tests  # scan specific paths
no-comments check --config policy/no-comments.toml
```

The scanner is literal-aware (rustc's own lexer via `ra-ap-rustc_lexer`), so
comment-like text inside string, raw-string, byte-string, and char literals never
false-positives. Nested and unterminated block comments are handled correctly.

Exit codes: `0` clean, `1` findings, `2` the analysis could not be trusted
(unreadable file, invalid UTF-8, invalid config).

## Configuration

One knob, `no-comments.toml` in the working directory (or `--config`):

```toml
exclude = ["generated/**", "vendor/**"]
```

Gitignore-style patterns, matched relative to each scanned root. Use it for
generated or upstream-preserved sources only. There are no budgets, no categories,
and no in-file suppression — by design (see the ADR).

## Dogfooding

This repo passes its own check (`no-comments check` exits 0 with only
`tests/fixtures/**` excluded — fixture data, not source). Help text lives in clap
attributes, not doc comments.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
