# Contributing to const-bounded-collections

Use Rust 1.100 or newer. The main repository is
[n1xyz/const-bounded-collections](https://github.com/n1xyz/const-bounded-collections).

## Checks

Run `nix run .#check` for formatting, feature combinations, tests, Clippy,
documentation and the release panic checks. Without Nix, install
`cargo-hack` and run the commands in [the CI workflow](.github/workflows/ci.yml).
CI also runs release tests on Linux, macOS and Windows.

## Releasing
When we're ready to release, a project owner should do the following:

- Create(checkout) a release branch (naming convention `release/vX-Y-Z`);
- install or update "cargo release" (via `cargo install cargo-release`);
- `cargo release minor --no-dev-version -vv` if you intend to bump a minor version 
  or change `minor` to `major` to bump a major version, `patch` to bump a patch/hotfix version 
- check the output and run it with `--execute` to actually execute it(make sure that you have api token from `crates.io`, otherwise run `cargo login` first);
- Merge release branch into develop
- Merge release branch into master
- Make a github release

