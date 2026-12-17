# FunClash CLI

The command-line host for the [FunClash workspace](https://github.com/farfarfun/funclash-dev). Each process runs the API, service and FunRoute. An optional static Web directory supplies the Flutter panel.

| Command | Management access |
| --- | --- |
| `funclash-cli serve` | Web and API at the configured HTTP address, loopback by default. Requires a panel. |
| `funclash-cli api` | HTTP API only. |
| `funclash-cli lan 192.168.1.20` | HTTPS API and any installed panel at port 8818. Substitute a private IPv4 address of this host. |
| `funclash-cli managed` | Desktop child process with a private control pipe and an ephemeral loopback address. Exits on stdin EOF. |

Run as an ordinary user. For remote management on a trusted LAN, start `lan` and retrieve the private URL from `funclash-data/panel.link`. Open it in a browser or add it to a native controller. Check the browser's SHA-256 certificate fingerprint against the link before granting trust. Native controllers pin the fingerprint. The listener only accepts private IPv4 peers. Install the matching panel archive into `web/` and restart to add browser access to a CLI-only deployment.

For local management use `http://127.0.0.1:8818/#token=<contents of funclash-data/panel.token>`. Use a trusted HTTPS reverse proxy preserving Host and WebSocket upgrades for external access. Keep HTTP on loopback. The link grants full administrator access. To revoke links, stop the service, remove its token and private link files and restart.

| Variable | Default |
| --- | --- |
| FUNCLASH_LISTEN | 127.0.0.1:8818 for serve and api |
| FUNCLASH_PROXY_PORT | 7890 on loopback |
| FUNCLASH_DATA | funclash-data |
| FUNCLASH_WEB | web |
| FUNCLASH_PANEL_ORIGINS | Same origin. Supply comma-separated exact additional origins such as https://dashboard.example |

Keep the data directory private and outside the Web directory. It contains tokens, TLS keys, proxy credentials and any configured WebDAV credentials.

This revision uses the [MIT License](LICENSE). Prior releases retain their original terms.
