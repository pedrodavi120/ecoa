# Contributing

Ecoa is early-stage. Start with an issue describing the field workflow or file-format case, then propose a small change with a clear acceptance condition.

All participation follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Local checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Keep the CLI deterministic, preserve the no-network default, and do not add real recordings, GPS coordinates, or sensitive site names to fixtures. Test audio bytes should be generated in unit tests. Document format and privacy implications for new metadata fields.

## Pull requests

- Explain the user problem and the behavior change.
- Include a regression test for parser behavior.
- Update `docs/architecture.md` when a boundary or invariant changes.
- Do not claim identification accuracy without a reproducible evaluation protocol and an appropriate labeled dataset.
