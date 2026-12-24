# Papfit

A self-hosted tracker for diet, weight, exercise and sleep, made for one person and a Raspberry Pi. It is
one small Rust server with a SQLite database and a web app that installs on the phone's Home Screen.

Papfit is at an early stage. So far it has a weekly meal plan with meal swaps, a shopping list and a food
log with calories of 22,000 foods, a light training plan that follows the seasons, weight tracking with a smoothed trend, a goal and
milestones, a sleep log with charts, a weekly report, patterns such as extras after short nights, and
reminders. An AI model can review the progress and adjust both plans.

> [!WARNING]
> Papfit has no login. Run it on a private network such as [Tailscale](https://tailscale.com), and never
> make it public, for example with Tailscale Funnel or a router port forward.

## Install

Follow [Set up Papfit on a Raspberry Pi](docs/raspberry-pi.md).

## Try it with example data

Under **Impostazioni**, open **Dati di esempio** and turn it on to fill every screen with twelve weeks of
made-up data. It is kept in memory, apart from your own data, and is gone when you turn it off or the server
restarts.

## Review with Claude Code

Every week or month, open [Claude Code](https://claude.com/claude-code) in a copy of this repository, on a
computer that can open Papfit:

```sh
export PAPFIT_URL=https://<your Papfit address>
claude "/papfit-review"
```

It reads your progress, asks how things went, and sends new plans that apply at once. Papfit refuses
unsafe ones, shows why a plan changed, and can bring back the one before. Your data goes to Anthropic
during a review, and stays out of this repository. The instructions are in
[SKILL.md](.claude/skills/papfit-review/SKILL.md), and other tools can use the same API.

## Develop

You need [Rust](https://rustup.rs) and Node.js 22.17 or later.

```sh
cargo run -- serve               # API on http://127.0.0.1:8080, data in ./data
cd web && npm ci && npm run dev  # web app on http://localhost:5173, using that API
```

Before you commit:

```sh
cargo fmt && cargo clippy --all-targets && cargo test
cd web && npm run format && npm run check
```

The API description is at `/api/openapi.json`. `cargo run -- --help` lists the other commands.

| Path | Contents |
|---|---|
| `src/` | Server: API, database and backups |
| `foods/` | Calories of common foods, with their sources and licences |
| `migrations/` | Database changes, applied when the server starts |
| `web/` | Web app, built with SvelteKit and embedded in the server |
| `deploy/` | Update scripts for the Raspberry Pi |

## Release

Set the new version in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and merge that to `main`.
GitHub Actions then tests it, publishes an arm64 image to `ghcr.io/pappol/papfit`, and creates the tag
and the GitHub release. A Raspberry Pi with automatic updates installs it within about 10 minutes. Don't
create the release by hand, because an existing tag stops the image from being published.

## Licence

[MIT](LICENSE), except for the food data, which has [its own licences](foods/README.md).
