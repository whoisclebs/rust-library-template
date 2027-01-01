<p align="center">
  <a href="https://whoisclebs.com/en/"><picture>
    <source media="(prefers-color-scheme: dark)" srcset=".template/logo-dark.svg">
    <img src=".template/logo-light.svg" width="260" alt="whoisclebs">
  </picture></a>
</p>

<h1 align="center">Rust library template</h1>

<p align="center"><strong>Start a Rust crate with tested documentation, a minimum Rust version and checked licenses.</strong></p>

<p align="center">
  <a href="https://github.com/whoisclebs/rust-library-template/actions/workflows/ci.yml"><img src="https://github.com/whoisclebs/rust-library-template/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2256A5" alt="MIT license"></a>
</p>

<p align="center">
  <a href="https://github.com/new?template_owner=whoisclebs&template_name=rust-library-template"><strong>Use this template</strong></a> · <a href="#start">Start</a> · <a href="#what-you-get">What you get</a> · <a href=".template/GUIDE.md">Guide</a> · <a href="https://github.com/whoisclebs/open-source-templates">Other stacks</a>
</p>

## Start

You need [Rust](https://rustup.rs/) stable. Create the repository with the button above or with the [GitHub CLI](https://cli.github.com/):

```sh
gh repo create my-app --public --clone --template whoisclebs/rust-library-template
cd my-app
sh scripts/setup.sh
```

The [setup script](scripts/setup.sh) renames the example, replaces this README with one for your project and deletes itself. On Windows, run it in Git Bash. Then try the project:

```sh
cargo test
```

Commit, push and run `sh scripts/github-settings.sh` to turn on the GitHub settings that a template cannot copy.

## What you get

- **No dependencies**, and `unsafe` is forbidden until you decide otherwise.
- **The examples in the documentation are tests.**
- **The minimum Rust version is checked** in CI, from `rust-version`.
- **cargo-deny** reviews licenses and vulnerabilities.
- **Published from CI without a token.**

## Ready for contributors

- **A clear way in:** [contribution guide](CONTRIBUTING.md), [development guide](docs/development.md), forms for bugs, ideas and questions, and a welcome on the first pull request.
- **Clear rules:** [governance](GOVERNANCE.md), [roadmap](ROADMAP.md), [code of conduct](CODE_OF_CONDUCT.md) and [private security reports](SECURITY.md).
- **Less work for you:** [Release Please](https://github.com/googleapis/release-please) writes the version and the changelog from the pull request titles, Dependabot groups the updates and `main` is protected.
- **Instructions for coding agents** in [AGENTS.md](AGENTS.md).

The [guide](.template/GUIDE.md) explains each workflow and the choices you may want to change.

## Layout

| Path | What it is |
| --- | --- |
| `src/lib.rs` | The public API and its tests |
| `deny.toml` | Accepted licenses and sources |

## Contribute

Found a better default? [Open an issue](https://github.com/whoisclebs/rust-library-template/issues/new/choose) or read the [contribution guide](CONTRIBUTING.md). Files shared by every stack live in [open-source-templates](https://github.com/whoisclebs/open-source-templates).

## License

[MIT](LICENSE). Projects created from this template can use any license.
