# Contributing to sadi

sadi is firmware, a host library and tutorials for the SADI data-acquisition
board. It is a Rust workspace (`crates/sadi-fw`, `crates/sadi-proto`), tracked
with [frob](https://github.com/lognd/frob) tickets.

## With a board

The project needs measurements more than code. Pick a row from the
[hardware checklist](docs/hardware-verification.md), read its safety notes, run
`hwprobe`, and send the capture files with your board revision, firmware image
and operating system. Failed rows are as useful as passing ones.

## Evidence first

Every hardware or protocol claim names its source: a vendor document and page,
a firmware or DLL address, a test vector, or a capture. Mark what is inferred
or unverified. A change to behaviour updates
[protocol.md](docs/protocol.md) and the vectors in the same change.

Do not commit vendor binaries, or copy the text of vendor or course documents;
link to the source, or cite the class.
Keep your copies in `sadi-ref/`, which git ignores, and record a file's hash in
[sources.md](docs/sources.md).

## Gates

Run these from the repository root before opening a pull request:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI (`.github/workflows/ci.yml`) also builds the docs with warnings denied and runs
`typos`, `zizmor`, `actionlint`, `cargo deny` and `cargo shear`; pull requests need
`ci required` to pass. With frob installed, `frob check` is the full local gate.

## Rules every change follows

- One logical change per commit, `<type>(<scope>): <imperative summary>`.
- No attribution trailers in commits.
- A changelog fragment in `changelog.d/` for each change.
- Keep `frob:` comments intact.
- `unsafe` is forbidden and public items have doc comments.
- No new dependencies without discussion.

## License

Contributions are licensed under the [MIT license](LICENSE).
