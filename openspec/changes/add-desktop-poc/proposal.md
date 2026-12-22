# Proposal

## Why

The `osm_domain` crate (change `add-core-domain`) computes everything but cannot run a
meet: volunteers need a window to set up the competition, register and weigh
athletes, run the scoring table and export results, with no internet and no data
loss. This change delivers phase 1 of the roadmap: a single-platform meet run
end to end on one laptop.

## What Changes

- Tauri desktop app `apps/desktop` (Rust commands + Svelte 5 UI with the
  OpenStreetLifting design system), for Windows, macOS and Linux.
- One competition file per meet: versioned JSON, written atomically on every
  event, with timestamped backups and migrations on open.
- Pages: meet setup (preset, rules, classes, divisions, plates, platform
  number), registration (manual, CSV import, OpenStreetLifting search when
  online), weigh-in (bodyweight, openers,
  setup heights, flights), scoring table, results.
- Merge of another platform's competition file by event log, refused on a
  platform number clash or a different meet.
- Results export as CSV in the OpenStreetLifting import format.
- i18n in en, fr, de, it, pl; kg or lb display (values stay entered and stored
  in kg).

Out of scope: LAN server, loader and attempt-board pages, OBS overlay, attempt
timers, referee devices, pound plates, end-to-end UI test driver.

## Capabilities

### New Capabilities

- `competition-file`: how a meet is saved, backed up, migrated and merged.
- `registration`: adding athletes by hand, from CSV, or from OpenStreetLifting.
- `weigh-in`: recording bodyweight and pre-lift data, assigning flights.
- `scoring-table`: the screen that declares and judges attempts, and records
  appeals and jury overrides, during the meet.
- `results-export`: results output for OpenStreetLifting.
- `localization`: languages and units shown to users.

### Modified Capabilities

None.

## Impact

- New `apps/desktop` (Tauri 2, Svelte 5) depending on `crates/osm_domain`.
- Reuses OpenStreetLifting translations (`frontend/src/lib/i18n/*.ts`) and
  design system; a shared `packages/ui` may follow.
- Depends on the OpenStreetLifting athlete search API and CSV import format;
  both must be documented before tasks 3.4 and 6.1.
