# Design

## Context

Builds on `crates/osm_domain` from `add-core-domain`, which must land first.
OpenStreetLifting (`../openstreetlifting/frontend`) provides the Svelte 5 design
system and TypeScript translation files (`src/lib/i18n/{en,fr,de,it,pl}.ts`).
OpenLifter is the reference for navigation and page flow (meet setup,
registration, weigh-ins, flight order, lifting, results: `src/components/`),
not for rules. It persists to browser localStorage (`src/store.ts:29`); this
app writes to disk itself.

## Goals / Non-Goals

**Goals:**

- One process: Tauri window, Rust commands, core in memory.
- The UI never computes rules; it renders what the core returns.

**Non-Goals:**

- LAN server and secondary screens (phase 2). The command layer is shaped so the
  same state can be pushed over a websocket later.

## Decisions

**Tauri 2 over a browser app.** Native atomic writes to a user-chosen path, no
localStorage limits, and a process that can host the phase 2 server.
Alternative: OpenLifter-style static web app; rejected because the browser
cannot guarantee the write before confirming an action.

**Command flow.** The UI sends one command per user action (`declare`, `judge`,
`correct`, ...). The Rust side appends the event, writes the file, then returns
the recomputed view state. The UI shows success only after the write returns,
which gives the "save on every event" requirement.

**Atomic write.** Write `<file>.tmp`, `fsync`, rename over the file, `fsync` the
directory. `rename` replaces atomically on POSIX and, through Rust's
`std::fs::rename`, on Windows (unverified for network drives; document that the
file must be on a local disk).

**File lock.** An exclusive OS lock on a separate `<file>.lock`, held while the
meet is open. The lock cannot be on the competition file: each save renames a new
file over it, so the lock would stay on the replaced file. The OS drops the lock
when the process ends, so a crash leaves at most an unlocked file. Alternative: a
lock file whose mere presence means "open"; rejected, a crash would block the
meet. To study at task 2.5: `std::fs::File::try_lock` on the three systems, and
paths reaching the same file by a link. The lock does not cover a copy opened on
another laptop; the merge refuses the conflicting events.

**Second backup folder.** Copied outside the write path, one copy at a time,
always of the newest backup, so a slow USB stick never delays a judgment.

**Backups.** In the write path, copy to `<name>.backups/<timestamp>.json` when
the newest backup is 5 minutes old or more; prune to 50. No timer: with no new
event, nothing changes and nothing is copied.

**File format.**
`{ "schema_version": N, "meet_id", "platform", "meet", "rules", "entries", "events" }`,
serialized from core types. No database: a meet is a few thousand events, about
a megabyte, so rewriting the whole file per event is cheap, and one JSON file
can be copied to a USB stick, read by hand and merged. Migrations are pure
functions `vN -> vN+1` on `serde_json::Value`, living in the desktop crate.

**Merge.** Refuse a file with another `meet_id`. Union the logs by `EventId`;
an id present on both sides with different content means two laptops shared a
platform number, so refuse the whole merge, name the platform, and leave both
files unchanged.

**Translations.** Copy OpenStreetLifting's i18n module approach (typed TS
dictionaries) and add an `osm` namespace for app strings; core `RuleViolation`
variants map to keys. Sharing through a `packages/ui` workspace package comes
when both projects need it.

**OpenStreetLifting search.** HTTP from the Rust side, short timeout, result
cached per session. Offline is detected by request failure, not by OS network
state. `GET /api/v1/athletes/search` returns the slug, names, gender and country,
with no date of birth.

**Results by email.** OpenStreetLifting takes data only as source files in its
repository, so its maintainer opens the pull request. A `mailto:` link cannot
carry an attachment, so the app opens the draft and shows the zip in its folder.
Alternative: a guided GitHub pull request; rejected, most volunteers do not use
Git.

**Tests.** Many unit tests; integration tests on the Tauri commands in Rust
(save before confirm, merge, migration) and on Svelte components with Vitest
and Testing Library (keyboard judgment, refusal shown, French display). A
command or component test counts as the integration test a spec scenario needs.
No end-to-end driver in v1; task 7.1 checks the whole app by hand.

## Risks / Trade-offs

- [The OpenStreetLifting import format changes] → Task 6.1 checks an export with
  the OpenStreetLifting importer.
- [Users put the file on a synced folder (Dropbox, OneDrive) that rewrites it] →
  Warn when the path is inside a known sync folder.
- [An athlete's attempts recorded on two platforms] → Events replay by platform
  then sequence number, so the higher platform number would win whatever the
  real order. Decide in task 2.4 whether the merge refuses this case.
- [100 ms budget with full recompute] → The budget covers recompute and render,
  not the file write, whose `fsync` can take longer on a USB stick. Benchmark
  with a generated 500-athlete meet in task 5.4 and report the write time
  apart; cache per flight only if the recompute fails the budget.

## Migration Plan

New app; schema version starts at 1.
