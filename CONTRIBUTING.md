# Contributing to TraderSDK

You need no exchange account and no API key to work on TraderSDK. The tests run every adapter against a local mock server.

## Where to start

- [Good first issues](https://github.com/suenot/tradersdk/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) name the files, the steps and the commands that show the work is done.
- The issues named "check orders on a real account" need an account on that exchange. If you trade there, your report helps most: which calls worked, and which did not.
- For anything larger, open an issue first and say what you want to change. It saves you a pull request that goes the wrong way.

Write a comment in the issue before you start, so that two people do not do the same work.

## Build and test

Install [Rust](https://rustup.rs), the stable toolchain. Python 3.9 or later is needed as well, because the workspace holds the Python module.

```bash
git clone https://github.com/<your-username>/tradersdk.git
cd tradersdk
cargo test -p tradersdk-bybit   # one crate, while you work
cargo test --workspace          # all of them, before the pull request
```

These checks run on every pull request. Run them before you open it:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings -A dead_code
cargo test --workspace
./scripts/check_schemas.sh
cargo run -p tradersdk-bindgen -- --check
```

## Where things are

| You want to change | Read |
|---|---|
| An exchange adapter, or add a new one | [docs/ADAPTERS.md](docs/ADAPTERS.md) |
| The packages for Python, JavaScript, Go, C#, Java or C | [docs/BINDINGS.md](docs/BINDINGS.md) |
| Prices, volumes, trades and books of an exchange without an adapter: one JSON file | [crates/tradersdk-marketdata](crates/tradersdk-marketdata/README.md) |
| Trade history for backtests | [crates/tradersdk-history](crates/tradersdk-history/README.md) |
| Anything else | [the list of crates](README.md#workspace) |

## Rules

- **No test places an order on a real exchange,** and no test needs a key. Tests with `#[ignore]` read public data only.
- **Never put a key into an issue, a log or a commit.** If it happened, delete the key on the exchange first.
- **Prices and sizes are decimals, times are integer microseconds.**
- **A call the exchange lacks returns `Unsupported`.** It never does nothing and reports success.
- **A lost answer to an order is `OutcomeUnknown`.** The order is looked up by its client id and never sent again.
- **A bug fix comes with a test** that fails without the fix.

## The pull request

- One subject per pull request, with `Closes #N` in the text.
- Write what changes for the user under `## [Unreleased]` in `CHANGELOG.md`.
- Update the README and the docs when they describe what you changed.
- List what you could not check, for example behavior that needs an account.

## Working with an AI agent

You may use one. Issues with the labels `ai-ready` and `agent-ready` are written for it: they hold the files, the limits and the check commands. Read the whole diff yourself before you open the pull request. You answer for it, not the agent.

## Security

Do not describe a security hole in a public issue. Open an issue that says only that you found one, and a maintainer will open a private advisory with you.
