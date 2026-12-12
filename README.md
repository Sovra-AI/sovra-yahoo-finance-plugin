# Sovra Yahoo Finance plugin

A separate, read-only Sovra plugin for checking market-data availability and validating historical Yahoo-format CSV data you supply. It can be installed automatically as a declared dependency of a Sovra workspace, subject to that host's dependency and permission checks.

**Automatic Yahoo prices are not available in this release.** No licensed Yahoo feed has been configured. This plugin makes no network requests, never invents prices and never substitutes example prices for a failed request. It is not affiliated with or endorsed by Yahoo.

## Use in Sovra

Add `Sovra-AI/sovra-yahoo-finance-plugin` from **Plugins**, review its code permission and turn it on. Open **Skills → Read saved market prices** and choose **Try in chat** to insert the installed shortcut. Supply a CSV you have permission to use, its symbol and its currency. Historical data remains labelled historical; the plugin cannot infer a symbol or currency from Yahoo's CSV columns.

An interactive workspace can call the provider tools through Sovra's dependency bridge. The workspace must separately offer any file picker or paste control; this provider does not read local files itself. Paired phones use the same approved host tools.

## Tools

| Tool | Arguments | Result |
| --- | --- | --- |
| `provider_status` | `{}` | `unavailable` with `provider_access_required` |
| `market_history` | `symbol`, `range` (`1mo`, `3mo`, `6mo`, `1y`) | Validated request and honest unavailable result |
| `import_yahoo_csv` | `symbol`, `currency`, `csv` | Validated daily OHLCV bars, adjustment, source and last timestamp |

See [the tool contract](docs/contract.md) and [data-access findings](docs/data-access.md). Version 1.0.0 uses Sovra's API 2 WebAssembly bundle (`sovra-plugin.json` and `plugin.wasm`) and no network permissions.

## Checks and build

Use Rust 1.99.1 and Node 22 or newer:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/sovra_yahoo_finance_plugin.wasm plugin.wasm
node --test tests/wasm.mjs
```

The GitHub workflow runs these checks and publishes the exact module as an artifact. The committed module is checked against a clean build before release. Test fixtures are invented test values, never presented as Yahoo prices.
