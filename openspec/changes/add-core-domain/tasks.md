# Tasks

Each slice delivers one behavior end to end through the public API of
`osm_domain`, touching every module it needs. Work each slice test-first:

1. Write the integration tests in `crates/osm_domain/tests/`, one per spec
   scenario listed, named after the behavior it checks, such as
   `rejects_jump_below_minimum`; run them and watch them fail.
2. Write the code until they pass, adding unit tests in `#[cfg(test)]` modules
   for internal pieces with their own edge cases.
3. Refactor, then run `cargo nextest run --workspace` and
   `cargo clippy --workspace --all-targets -- -D warnings`.
4. Grow the reference competition fixture with the slice's cases.

## 0. Workspace, CI and release

- [x] 0.1 Create the root Cargo workspace (`[workspace.package]` with edition
      2024 and `publish = false`, `[workspace.dependencies]`,
      `[workspace.lints.clippy]` as in OpenStreetLifting) with
      `crates/osm_domain` and `rust-toolchain.toml` pinned to
      OpenStreetLifting's channel; verify `cargo build` succeeds
- [x] 0.2 Add `LICENSE` (AGPLv3); verify `cargo metadata` reports
      `AGPL-3.0-or-later` for `osm_domain`
- [x] 0.3 Add `.github/workflows/ci-rust.yaml` adapted from OpenStreetLifting's
      `ci-backend.yaml` (path filter, format, Clippy, purity check, nextest,
      success gate); verify it passes on a pull request
- [x] 0.4 Add `commitlint.config.mjs`, `.node-version` and
      `.github/workflows/ci-commitlint.yaml` copied from OpenStreetLifting;
      verify a non-conventional PR title fails the check
- [x] 0.5 Add `release-please-config.json`, `.release-please-manifest.json`
      and `.github/workflows/release-please.yaml` adapted from
      OpenStreetLifting, bumping `$.workspace.package.version` in `Cargo.toml`;
      verify a `feat:` commit on `main` opens a release PR that bumps the
      version and updates `Cargo.lock`
- [x] 0.6 Add `renovate.json` (Cargo and GitHub Actions groups) and
      `.github/labels.yml` adapted from OpenStreetLifting; verify Renovate
      opens its onboarding or dependency dashboard

## 1. From declaration to class ranking

- [x] 1.1 Run a minimal full-total meet: `Mass` in integer grams, a first
      `Rules` (format, attempts per lift), `Entry`, the event log and its fold
      (declared, judged, load and judgment corrected), best lifts, totals,
      bomb-outs and class ranking. Scenarios: Total, Three failed dips, Class
      ranking, Bodyweight muscle-up, Undeclared attempt, Undo a judgment,
      Mistyped load, No lift with reason, Edited no lift reasons, Full total,
      Single-lift meet, Pull and dip meet, Format without lifts. Unit tests:
      72.95 kg round-trip, kg to lb display conversion, fold ordering

## 2. Lifting order

- [x] 2.1 Compute the lifting order per day, platform, flight and lift with the
      rules' tie-break criteria and the manual current-lifter
      override. Scenarios: every scenario in `specs/lifting-order` except
      Retake in its round, plus the lifting-order part of Undeclared attempt
      and Three failed dips

## 3. Declaration checks

- [x] 3.1 Validate declarations with typed `RuleViolation` (per-lift opener,
      minimum jump, no decrease, record micro-jumps, change limit) and the
      head-judge override with the official's name and reason. Scenarios:
      Per-lift values, Jump too small, Load going down, Record micro-jump,
      Third squat changed three times, Proposed attempt confirmed, Forced
      declaration, Override without a name, Two meets with different rules, Load
      below the round, Round of another flight, Judged attempt forced
- [x] 3.2 Propose the next attempt and raise identical record attempts from
      the log. Scenarios: After a no lift, Second record attempt bumped, Bump
      undone by a correction, Bump kept once lifted, Record of another category

## 4. Weigh-in and categories

- [x] 4.1 Define entries, classes and divisions with optional age ranges, check
      bodyweight with the upper and optional lower tolerance, and leave
      out-of-class athletes and guests unranked. Scenarios: every scenario in
      `specs/categories`, Guest with best total

## 5. Tie-breaks

- [x] 5.1 Break ranking ties with the rules' criteria (bodyweight, first to
      reach the total from the original judgment, within one platform).
      Scenarios: Lighter wins, First to reach the total, Correction keeps the
      original moment, Different platforms, Shared place

## 6. Jury

- [x] 6.1 Grant retakes and place them in their round, record appeals and
      jury overrides, count appeals left, and flag the next declaration after
      a reversed judgment. Scenarios: Loading error, Retake in its round,
      Successful appeal, Lost appeal, No appeal left, Jury reverses on its
      own, Next attempt kept after a won appeal

## 7. Rule changes after the start

- [x] 7.1 Require a reason and log rule changes once an attempt is judged.
      Scenarios: Change without reason, Change with reason, Accepted
      declaration stands

## 8. Presets

- [x] 8.1 Implement `Preset`, `presets()` and the FinalRep 2027.1 and FNSL
      presets, citing rulebook sections on the preset values. Scenarios:
      Preset and hand-entered rules behave the same, New meet, Apply FinalRep
      preset, Apply FNSL preset, Choices beyond the rulebooks, Preset reasons
      for the dip, Edit after preset

## 9. Ranking across classes

- [x] 9.1 Add `osl_domain` as a git dependency pinned to a revision with
      default features off, and rank by `RawTotal` and by `Ris(RisEdition)`
      through `osl_domain::ris::compute`, refusing RIS for meets without all
      four lifts and skipping Mx athletes. Scenarios: Raw total formula, RIS
      ranking, Single-lift meet (RIS), Partial-total meet, Mx athlete; plus a
      test that a known athlete scores the same as `osl_domain`'s published
      Worlds 2023 fixture
- [x] 9.2 Leave athletes without a bodyweight out of the rankings by class and
      across classes, replacing the test that ranks them last at equal totals.
      Scenarios: Athlete not weighed, Bodyweight entered late

## 10. Loading

- [ ] 10.1 Compute belt and squat-bar plates and the closest makeable lower
      load. Scenarios: every scenario in `specs/loading`

## 11. Reference competition

- [ ] 11.1 Complete the mock competition fixture (two classes, a bomb-out, a
      tie on total and bodyweight, a retake, a record bump, a won and a lost
      appeal, a guest, an out-of-class athlete) with hand-computed places; verify an integration
      test reproduces them
- [ ] 11.2 Check every spec scenario is covered by a test; run
      `cargo nextest run --workspace`,
      `cargo clippy --workspace --all-targets -- -D warnings` and
      `cargo fmt --all -- --check`; verify all pass

## Workflow follow-up

- Archive the change once implemented and reviewed, which creates
  `openspec/specs/` for these capabilities.
