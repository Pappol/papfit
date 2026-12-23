# Papfit

Single-user, self-hosted diet, weight and exercise tracker. See README.md for commands and layout.

- This repository is public. Never commit personal data: no weights, meals, health details, host names
  or database files, including in tests and examples.
- The project is MIT licensed. Do not copy code from AGPL or GPL projects such as wger or RustiCal.
- There is no login. Tailscale is the only boundary, so the container port stays on 127.0.0.1.
  `src/origin.rs` refuses changes sent by other websites, and must cover every endpoint.
  GET requests must therefore never change data.
- Plans and logs are separate. A planned meal or workout is never counted as done until it is logged.
- AI-written plans apply without approval, so safety limits belong in the server, never only in a prompt.
- Units are kg, cm and kcal.
- Everything the user sees is in Italian, server messages, notifications and AI-written plans included. There
  is no translation layer. Code, API names, logs and documentation are in English. Wording: `web/DESIGN.md`.
