# Lean Contribution Harness

Rust CLI for the workflow specified in `SPEC.md`.

## Build

```bash
cargo build
```

## Create an item

```bash
cargo run -- init <name>
```

## Verify an item

```bash
cargo run -- verify items/<name> --base <commit>
```

Set `LCH_COMPARATOR` to the comparator executable. If it is missing or
exits unsuccessfully, `lch verify` reports an inconclusive or failed result
as described by `SPEC.md`.

Exit codes:

- `0`: pass
- `1`: fail
- `2`: inconclusive or operational error
