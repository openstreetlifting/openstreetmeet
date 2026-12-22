# Proposal

## Why

OpenStreetMeet is the software volunteers use on competition day to run a
Streetlifting meet without internet: set up the meet, weigh athletes, run the
scoring table, and if they want, send results to OpenStreetLifting.

The closest existing tool, OpenLifter, is built for powerlifting. OpenStreetMeet
takes it as a reference for navigation and screen flow only; every rule is
specified on its own in this change's specs.

On competition day, every screen answers the same questions: who lifts next, is
this declared load legal, what is the total, who wins. A wrong answer changes a
podium, and the answers depend on rule values that differ between federations
and between meets. So the answers must come from one place, tested before any
screen exists. That is why this first change builds no app: only a Rust
library that computes them from the meet's rules and the attempts entered so
far, with no files, network or UI. The library is called `osm_domain`, like
OpenStreetLifting's `osl_*` crates. The desktop app (`add-desktop-poc`) then
only displays what the library returns. Later, OpenStreetLifting can reuse the
library too.

The organizer controls the rule values as data. The FinalRep 2027.1 and FNSL
March 2026 rulebooks are references: they show which rules a meet needs and
supply preset values. The library does not depend on either.

The repository is empty, so this change also sets up the Cargo workspace, CI
and releases, reusing OpenStreetLifting's setup so both projects work the same
way.

## What Changes

- New Cargo workspace with the crate `crates/osm_domain`: domain types, rules
  configuration, rule presets, attempt event log, attempt validation, lifting
  order, totals, rankings and loading calculation.
- Rules are data. A preset is a named set of rule values that fills a `Rules`
  value the organizer can edit; the core never checks which preset was applied.
  v1 ships a FinalRep 2027.1 preset (default) and an FNSL preset, because FNSL
  differs on values the rules hold.
- Attempts are an append-only event log (declared, judged, corrected, retake
  granted, appeal, jury override, rule change). The current state is computed from the
  log.
- Added load is `Option<kg>`; 0 kg is a valid bodyweight attempt.
- Built in vertical slices, test-first: every spec scenario has an integration
  test, internals have unit tests, and a reference mock competition with
  hand-computed results grows with each slice.
- Repository tooling adapted from OpenStreetLifting: Rust CI, commitlint,
  release-please and Renovate.

Out of scope: file I/O, Tauri, Svelte UI, CSV import and export,
OpenStreetLifting search, the LAN server, attempt timers, appeal deadlines and
fees, meets loaded with pound plates.

## Capabilities

### New Capabilities

- `competition-rules`: the rules configuration of a meet, its presets, and how
  rule changes after the start are recorded.
- `categories`: what an entry holds, sexes, weight classes and divisions (with
  an optional age range), and how an athlete is placed in them after weigh-in.
- `attempts`: declaring, judging and correcting attempts as events, validating
  them against the rules, retakes, record attempts, appeals and jury overrides.
- `lifting-order`: the computed order in which athletes lift within a flight.
- `scoring-ranking`: best lifts, totals, bomb-outs, rankings and tie-breaks.
- `loading`: the load inventory and what to hang on the belt or bar for a given
  added load.

### Modified Capabilities

None.

## Impact

- New crate `crates/osm_domain`, no dependency on Tauri or any I/O. Dependencies:
  `serde`, `thiserror`, and `osl_domain` from OpenStreetLifting (git dependency)
  for the RIS formula, plus test crates.
- Shares scoring knowledge with OpenStreetLifting: a RIS constants refit lands
  in `osl_domain` and reaches OpenStreetMeet with a dependency bump.
- AGPLv3. No rule logic is ported from OpenLifter; it is a reference for
  navigation and UX only.
- The desktop app (next change) and later OpenStreetLifting consume this crate;
  it must stay compilable to WebAssembly.
- New GitHub workflows and repository files: `ci-rust.yaml`,
  `ci-commitlint.yaml`, `release-please.yaml`, `release-please-config.json`,
  `renovate.json`. Release-please needs the `RELEASE_PLEASE_APP_ID` and
  `RELEASE_PLEASE_PRIVATE_KEY` secrets on this repository.
