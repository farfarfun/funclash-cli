# FunClash CLI

This is the command line entry point for [FunClash](https://github.com/farfarfun/funclash-dev). The parent workspace pins the API, Flutter client and FunRoute commits and builds the distributions together.

Run `funclash-cli serve` in the extracted bundle to serve the Flutter panel and API. Use `funclash-cli api` for an API-only installation. Run as an ordinary user in a private directory. The default panel link is `http://127.0.0.1:8818/#token=<contents of funclash-data/panel.token>`.

| Variable | Default |
|---|---|
| FUNCLASH_LISTEN | 127.0.0.1:8818 |
| FUNCLASH_PROXY_PORT | 7890 on loopback |
| FUNCLASH_DATA | funclash-data |
| FUNCLASH_WEB | web |
| FUNCLASH_PANEL_ORIGINS | No additional browser origins. Use comma-separated exact origins such as https://dashboard.example |

For remote access use a trusted HTTPS reverse proxy preserving Host and WebSocket upgrades. Each installation generates its own token. Keep it private and keep the data directory outside the web root.
