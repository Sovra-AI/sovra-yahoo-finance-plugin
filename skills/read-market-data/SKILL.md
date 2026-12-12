---
name: read-market-data
description: Check whether Yahoo market data is available, or read historical price data from a Yahoo-format CSV the person supplies.
metadata:
  sovra-title: Read saved market prices
  sovra-example: Check the historical prices in my saved Yahoo Finance CSV
---

# Read saved market prices

1. For automatic prices, call `provider_status`. Explain an unavailable result plainly. Never fabricate quotes, call an undocumented Yahoo endpoint, silently substitute practice data or claim live prices work.
2. For a CSV the person supplies, ask only for its symbol and currency if missing. Call `import_yahoo_csv` with those labels and the supplied text. Do not run shell commands or read arbitrary files.
3. Show the covered dates, source and any validation error. Say imported history does not update automatically. Do not claim the supplied symbol/currency was verified by Yahoo.
4. Preserve the supplied data when validation fails. Explain the specific repair rather than filling missing prices with zeroes.
5. Do not place trades or give personalized buy/sell instructions. A charting workspace can display the validated history through the same approved provider tool.
