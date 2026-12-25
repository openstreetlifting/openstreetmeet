# Tasks

## 1. App skeleton

- [ ] 1.1 Create `apps/desktop` with Tauri 2 and Svelte 5 depending on
      `crates/osm_domain`, with Vitest and Testing Library set up; verify
      `cargo tauri dev` opens a window on macOS and a sample component test
      passes
- [ ] 1.2 Set up CI builds for Windows, macOS and Linux, extending
      `ci-rust.yaml` and adding `tauri.conf.json` and `package.json` to
      release-please `extra-files`; verify the three bundles are produced and
      a release PR bumps all versions
- [ ] 1.3 Port the OpenStreetLifting i18n module and design system tokens;
      verify a test page renders in all five languages

## 2. Competition file

- [ ] 2.1 Implement new/open/save with meet id, platform number, atomic writes
      and save-before-confirm; verify a test that kills the process mid-write
      leaves a readable file, and the second-platform scenario
- [ ] 2.2 Implement backups in the write path (5 minutes since the newest one)
      with pruning and "open backup"; verify tests for the 5-minute interval,
      no backup without a new event, and the 50-file limit
- [ ] 2.3 Implement schema version check and the migration runner; verify tests
      for an old file (migrated, original kept) and a newer file (refused)
- [ ] 2.4 Implement merge of another platform's file, after deciding how to
      handle an athlete recorded on two platforms; verify the two-platform,
      same-platform-number and different-meet scenarios
- [ ] 2.5 Lock the open file, after studying the lock on the three systems;
      verify the file-already-open, open-still-refused-after-a-save and
      reopen-after-a-crash scenarios on Windows, macOS and Linux
- [ ] 2.6 Copy backups to a second folder; verify the laptop-lost and
      USB-stick-unplugged scenarios

## 3. Setup and registration

- [ ] 3.1 Build the meet setup page (preset picker, contested lifts, rules
      editor including tolerances, appeals per athlete and no lift reasons,
      classes, divisions with age ranges, plates, unit, platform number); verify
      applying each preset fills the form, and the preset-and-custom-reasons
      scenario
- [ ] 3.2 Split the entry name into first and last name in `osm_domain`, then
      build manual registration with duplicate warning; verify the add,
      too-old-for-the-division and duplicate scenarios
- [ ] 3.3 Document the CSV template, then build CSV import with per-row errors;
      verify the unknown-class scenario
- [ ] 3.4 Build the OpenStreetLifting search and link flow with offline
      message; verify both scenarios with a mocked server

## 4. Weigh-in

- [ ] 4.1 Build the weigh-in page (bodyweight, openers, setup heights,
      out-of-class flag); verify the over-the-limit scenario
- [ ] 4.2 Build manual flights; verify the move scenario

## 5. Scoring table

- [ ] 5.1 Build the scoring table (current lifter, plates, next lifters,
      keyboard declare and judge, no lift reasons); verify the
      after-judgment, keyboard and typed-reason scenarios
- [ ] 5.2 Show refusals with the translated rule and the head-judge override
      with name and reason; verify the refused-jump scenario
- [ ] 5.3 Add corrections, retakes, appeals with appeals left, jury overrides,
      the review mark, record flag and event history; verify the
      fix-a-judgment, appeal-with-none-left, review-after-a-won-appeal and
      micro-jump scenarios
- [ ] 5.4 Benchmark with a generated 500-athlete meet; verify every action
      recomputes and renders within 100 ms, and report the file write time
      apart

- [ ] 5.5 Show the next flight; verify the flight-B-warming-up and
      no-next-flight scenarios

## 6. Results

- [ ] 6.1 Build the results page, the consent and the zip for OpenStreetLifting;
      verify the no-consent, failed-bodyweight-attempt and missing-country
      scenarios, and that an exported meet imports into a local
      OpenStreetLifting instance
- [ ] 6.2 Add the kg/lb display toggle; verify the pounds scenario
- [ ] 6.3 Open the email draft and show the zip; verify the send-after-the-meet
      and no-mail-program scenarios

## 7. Dry run

- [ ] 7.1 Run the reference mock competition end to end on Windows with the
      network off; verify results match the `osm_domain` reference fixture

## Workflow follow-up

- Archive after `add-core-domain` is archived.
