# Yahoo data-access findings

Reviewed 12 December 2026. These are implementation constraints, not a legal opinion.

- [Yahoo's Terms of Service](https://legal.yahoo.com/us/en/yahoo/terms/otos/index.html) require prior express permission for automated collection. An undocumented JSON endpoint being reachable does not establish that permission.
- [Yahoo's exchange and data-provider help](https://uk.help.yahoo.com/kb/exchanges-markets-covered-yahoo-finance-sln2310.html) restricts redistribution of displayed/provided data.
- [Yahoo's historical-download help](https://ca.help.yahoo.com/kb/SLN2311.html) documents CSV downloads with Finance Gold and notes that licensing restrictions limit some instruments.

No official, generally available Finance API authorization was established for this project. Consequently this plugin does not scrape Yahoo, harvest browser cookies, acquire crumbs, impersonate a browser or work around blocked endpoints. It does not claim Gold grants API or redistribution rights.

CSV import only validates bytes explicitly provided to the tool. People remain responsible for their data rights. It never fetches, reads credentials, stores a cache or sends imported data to any network host. A future automatic adapter needs documented source permission, permitted display scope, freshness/delay semantics, bounded transport and new tests. Introducing network hosts requires normal Sovra permission review. Historical import is not automatic access.
