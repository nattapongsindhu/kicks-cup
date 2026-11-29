# Kicks Cup

[![CI](https://github.com/nattapongsindhu/kicks-cup/actions/workflows/ci.yml/badge.svg)](https://github.com/nattapongsindhu/kicks-cup/actions/workflows/ci.yml)
[![Live website](https://img.shields.io/website?url=https%3A%2F%2Fkicks-cup.onrender.com&label=live%20website)](https://kicks-cup.onrender.com)
[![Deploy on Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy)

Live website: **[kicks-cup.onrender.com](https://kicks-cup.onrender.com)**

Kicks Cup is a lightweight, read-only catalogue of international youth football cups, teams, official sources, and available knockout results.

Standalone Rust web app for studying youth football tournament data.

This repository is independent from `thailand-football`. It has its own GitHub repository, Render service, and Neon database. It must never share code paths, credentials, database URLs, deployment hooks, or production data with that project.

## Scope

The first local snapshot covers eight international youth tournaments:

- Dallas Cup (USA)
- Dana Cup (Denmark)
- Donosti Cup (Spain)
- Gothia Cup (Sweden)
- Helsinki Cup (Finland)
- MICFootball (Spain)
- Norway Cup (Norway)
- Target Cup (USA)

Only the latest available edition captured in `data/seed.json` is shown. Each record keeps an official source URL and retrieval date. Missing match results remain empty instead of being invented.

The local team registry contains the merged 2026 team entries and preserves each division/category. Norway Cup and Gothia Cup retain their official exports; the other cups show the verified names currently available from official or clearly identified alternative sources. Missing full rosters are not invented.

## Stack

- Rust
- Axum and Askama
- PostgreSQL through SQLx (Neon Free tier when configured)
- GitHub repository: `nattapongsindhu/kicks-cup`
- Render Free tier
- Neon Free tier when PostgreSQL mode is configured

## Local run

```powershell
$env:KC_SEED_PATH = "data/seed.json"
cargo run
```

The app uses local seed data when `DATABASE_URL` is not set. Do not put secrets in the repository. Render supplies `PORT`; Neon supplies `DATABASE_URL` when PostgreSQL mode is enabled.

## Official sources

- [Dallas Cup](https://www.dallascup.org)
- [Dana Cup](https://www.danacup.dk/en)
- [Donosti Cup](https://www.donosticup.com/en)
- [Gothia Cup](https://gothiacup.se)
- [Helsinki Cup](https://helsinkicup.fi/en/frontpage)
- [MIC Football Cup](https://micfootball.com)
- [Norway Cup](https://norwaycup.no/en)
- [Target USA Cup](https://usacup.org)
