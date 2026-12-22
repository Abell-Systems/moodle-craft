# moodle-craft

Desktop app (and command line) for teachers. From a course data file (TOML) it validates consistency (points, learning outcomes, sources), generates the question bank in Moodle XML, and produces an audit report that traces every question back to its source.

It makes no network calls and no calls to AI services. It is written in Rust (`crates/`): the window `moodle-craft` and the command line `craft`. Install notes: `docs/INSTALL.md`. Design: `docs/superpowers/specs/`.

## Tests
```
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Docs
- [Spec format](docs/SPEC-FORMAT.md)
- [Workflow: adding a question](docs/WORKFLOW.md)
- [Design](docs/DESIGN.md)
- [Install](docs/INSTALL.md)
- [Rust status](docs/RUST-STATUS.md)
- [Plans](docs/superpowers/plans/) (the first plan, `docs/PLAN.md`, is the retired Python tool's)
