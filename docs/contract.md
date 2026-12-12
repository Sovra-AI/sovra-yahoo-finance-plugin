# Provider contract 1

Plugin identity: `io.github.sovra-ai.sovra-yahoo-finance-plugin`.
Repository: `Sovra-AI/sovra-yahoo-finance-plugin`.
Code service: `plugin:io.github.sovra-ai.sovra-yahoo-finance-plugin`.

The host invokes tools through Sovra's API 2 ABI. Success is `{"text":"<JSON>"}`; invalid input is `{"error":"plain-language explanation"}`. Unknown or extra arguments are rejected in code, independently of JSON Schema.

`provider_status {}` and `market_history {"symbol":"AAPL","range":"1mo"}` return:

```json
{"schema_version":1,"provider":"yahoo-finance","status":"unavailable","reason":"provider_access_required","message":"Automatic Yahoo Finance prices are unavailable. Authorized provider access is required. You can use historical CSV data you already have permission to use.","bars":[]}
```

`market_history` also echoes the validated symbol/range. Consumers must not draw zero-price candles, invent a last price, label this response live, retry in a loop or silently switch to sample data.

`import_yahoo_csv` requires `symbol`, three-letter uppercase `currency`, and UTF-8 `csv` up to 128 KiB. It accepts exactly `Date,Open,High,Low,Close,Adj Close,Volume`, LF or CRLF, optional BOM, 1–366 chronological unique daily rows. Prices must be finite, positive and consistent with high/low; whole nonnegative volume must fit JavaScript's exact integer range. Missing/null cells are errors, not zeroes. Only unquoted numeric Yahoo-format CSV is accepted. Symbol/currency are user labels, not verified source metadata.

Success has `schema_version:1`, `provider:"yahoo-finance"`, `status:"historical"`, `source:"user_import"`, `symbol`, `currency`, `as_of` (last bar's UTC Unix seconds), `bars`, and `message`. Each bar has `time`, `open`, `high`, `low`, `close`, `adjusted_close`, `volume`. Close remains unadjusted; do not mix adjusted close with unadjusted OHLC in a candle. `as_of` is the final historical date, never a fresh retrieval timestamp. No quotes, last-trade clock, network, trading actions or persistent storage are provided.
