# Dashi

A desktop client that shows the analytics of a self-hosted [Umami](https://umami.is) server. It
connects with the URL of the server and an API key, and it only reads: it never changes anything
on the server.

Dashi needs Umami v3.4.0 or later, the first version with API keys. It is in development and has
no release yet.

## Development

You need [rustup](https://rustup.rs), which installs the Rust version of `rust-toolchain.toml` by
itself, and Docker for the local Umami.

| Command | What it does |
| --- | --- |
| `make umami` | Starts Umami v3.5.1 with sample data on http://localhost:3300 and prints an API key to connect with. Run it again to refresh the data. |
| `make umami-stop` | Stops it and deletes its data. |
| `make run` | Starts Dashi. |
| `make check` | Checks the format, the types, the lints and the tests: `make fmt`, `make typecheck`, `make lint` and `make test`. |
| `make screenshots` | Draws every screen, in the light and the dark theme, to `target/screenshots`, without opening a window. Needs a GPU. |

The code is a Cargo workspace:

- `crates/umami`: a read-only client for the API of Umami.
- `crates/dashi`: the app, built with [gpui-kit](https://gpui-kit.com). Its tests start the whole
  app in a window that is never shown, against a simulated Umami.

The vocabulary is in [GLOSSARY.md](GLOSSARY.md) and the decisions are in [docs/adr](docs/adr).

## License

[MIT](LICENSE). The fonts in `crates/dashi/assets/fonts` are under the SIL Open Font License, next
to them.
