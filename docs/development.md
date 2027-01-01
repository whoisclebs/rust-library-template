# Development guide

## Set up

You need [Rust](https://rustup.rs/) stable.

```sh
cargo test
```

## Checks

| Command | What it does |
| --- | --- |
| `cargo test` | Tests, including the examples in the documentation |
| `cargo fmt` | Format |
| `cargo clippy --all-targets -- -D warnings` | Lint |
| `cargo deny check` | Licenses and known vulnerabilities, with [cargo-deny](https://embarkstudios.github.io/cargo-deny/) |

Before opening a pull request, run them all:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Layout

| Path | What it is |
| --- | --- |
| `src/lib.rs` | The public API and its tests |
| `deny.toml` | Accepted licenses and sources |

## Releases

Maintainers do not edit versions by hand. After each merge, [Release Please](https://github.com/googleapis/release-please) updates a release pull request with the next version and the [changelog](../CHANGELOG.md), from the titles of the merged pull requests. Merging that pull request creates the tag and the GitHub release.

GitHub does not start CI by itself on a pull request opened by a workflow. When the release pull request asks for it, review the changes and choose **Approve workflows to run**.

The release goes to crates.io through [trusted publishing](https://crates.io/docs/trusted-publishing), without a token. crates.io asks for the crate to exist first, so for the first version:

1. Run `cargo publish` on your machine.
2. In the settings of the crate, add this repository and `release.yml` as a trusted publisher.
3. Create the repository variable `PUBLISH` with the value `true`.
