# Design

## Context

`osm_domain` is the part of OpenStreetMeet that knows the sport. It takes a
meet's setup (rules, categories, entries, plate inventory) and the log of
attempt events, and returns what the screens show: the attempt table, the
lifting order, whether a declaration is legal and why not, totals, places and
the plates to load. It reads no files, opens no network and keeps no state
between calls, so every caller gets the same answers from the same inputs: the
desktop app first, later a LAN server.

```
Meet setup ─┐
            ├─► osm_domain ─► attempt table, lifting order, validation,
Event log ──┘                 totals, rankings, plate lists
```

The specs in this change define the behavior; this document picks the data
model and the techniques that keep those answers exact and reproducible.

## Goals / Non-Goals

**Goals:**

- A pure crate: no file, network or clock access. Callers pass timestamps in.
- Every computed result is a function of the meet: its initial rules, entries
  and events.

**Non-Goals:**

- Persistence format and migrations (desktop change).
- Performance tuning beyond full recompute: 500 athletes × 4 lifts × 3 attempts
  is a few thousand events.

## Decisions

**Mass as integer grams.** `struct Mass(i32)` in grams, serialized as a decimal
kg number. Lifting order, tie-breaks and jump checks compare loads for equality
(50.5 − 50 = 0.5 must hold exactly); bodyweights like 72.95 kg are not exact in
`f64`. Pounds exist only at display: loads, plates and rule values are entered
and stored in kg, because lb plates do not sum to whole grams (2 × 45 lb is
40,823 g, not 2 × 20,412 g). Meets with lb plates are out of scope.
Alternative `f64` with an epsilon: rejected, every comparison would need it.

**Added load is `Option<Mass>`.** `None` = not declared, `Some(Mass(0))` =
bodyweight attempt. Required by the attempts spec; 0 kg muscle-ups appear in
real DCSV results.

**Event sourcing with full recompute.** Events are appended; a `fold` builds the
attempt table; lifting order and rankings are computed from it on every call. No
cached state to invalidate. Alternative: mutable attempt table plus an audit
log, as OpenLifter does with Redux; rejected because corrections and platform
merge would need two sources of truth.

**Event ids without a UUID dependency.** `EventId { platform: u16, seq: u32 }`,
`seq` increasing per platform. The platform number is chosen at meet setup.
Merging two platform logs is a union by id. Events replay in id order, never by
timestamp: a laptop clock that jumps back must not replay a correction before
the judgment it fixes. Two events with the same id and the same content are one
event; the same id with different content means two laptops used one platform
number, and the merge is refused rather than dropping an event.

**"Reached the total first" from the log.** The tie-break uses the position in
its platform's log of the original `judged` event of the good attempt that last
raised each athlete's total, so nothing has to be reconstructed from lift and
attempt numbers. A correction does not move it: the athlete lifted at the
original moment. Positions are compared only within one platform, because each
platform numbers its own events and laptop clocks may drift; athletes on
different platforms tie on this criterion.

**Tie-breaks as ordered criteria lists.**
`lifting_order_tie_breaks: Vec<OrderTieBreak>` with
`enum OrderTieBreak { Bodyweight, PreviousOrder }` (no lot: neither FinalRep
nor FNSL defines a draw), and
`ranking_tie_breaks: Vec<RankTieBreak>` with
`enum RankTieBreak { Bodyweight, FirstToReachTotal }`. The comparator folds the
list in order; name closes the lifting order so it stays deterministic. Closed
enums for the same reason as `RankingFormula`: they serialize and a new
criterion needs code anyway.

**Format as a set of lifts.** `Format` holds one or more lifts, sorted in
competition order without duplicates, so pull and dip meets need no special
case. `Format::new` returns `None` for an empty set. Alternative: an enum of
full total or single lift; rejected, real meets contest other combinations.

**No lift reasons as text.** `Rules` holds the reasons offered per lift, filled
by the presets and edited by the organizer. A no lift stores the text of its
reason, not a reference to the list, so editing the list never changes a past
result. Alternative: a closed enum per lift; rejected, it hardcodes the
rulebooks.

**Derived values stay derived.** The record raise (identical record attempts),
the appeals left and the "review this declaration" flag after a reversed
judgment are computed by the fold, never stored as events, so a correction
upstream updates them. A raised attempt keeps its load once judged, since that
is what was on the belt or bar. Validation runs at declaration time against the
rules in force then; a rule change never re-validates accepted declarations. A
`RulesChanged` event holds the complete new rules, and the fold applies each
judgment under the rules in force at that point, so a later change never alters
a lift already taken.

**`Meet` owns the rules, entries, inventory and log.** Replaying needs the
initial rules and validation needs the current ones, so `Meet` keeps the initial
rules private and returns only the current ones. It refuses to replace the rules
once the meet has started. Alternative: a type state (`Meet<Setup>`,
`Meet<Started>`); rejected because a saved file only tells at runtime whether the
meet has started. The inventory describes the venue, not the competition, so it
can change at any time without an event.

**Weigh-in and divisions as data.** `Rules` holds `upper_tolerance: Mass` and
`lower_tolerance: Option<Mass>` (`None` = lower bound not checked). A division
is `{ name, age: Option<AgeRange> }` with `AgeRange { min, max: Option<u8> }`,
min included and max excluded. Age is counted on the meet date. Dates are
`chrono::NaiveDate`, as in OpenStreetLifting. There is no separate age-group
axis: "Elite Open" and "Elite Master" are two divisions. OpenStreetLifting would
need the same model to import these results; that is a change in that
repository.

**Appeals and jury overrides are two events.** `Appeal` (athlete-initiated,
uses one of `rules.appeals_per_athlete`, given back when the jury reverses) and
`JuryOverride` (jury acts on its own, free). No deadline and no fee are tracked.

**Validation returns typed reasons.**
`validate_declaration(&[Entry], &AttemptTable, &Rules, Declaration) -> Result<(), RuleViolation>`,
with one `RuleViolation` variant per rule, each carrying the values involved.
The UI translates variants through i18n; the core holds no strings.

**Presets are data, kept apart from the rules logic.**
`struct Preset { name, reference: Option<String>, rules: Rules }`, listed by
`presets() -> Vec<Preset>` in `presets.rs`, with `default_preset()` for a new
meet. Validation, lifting order and
ranking read only `Rules`; no other module names a federation, so adding or
dropping a preset touches one file. A preset may be built from another by
overriding fields. Rulebook citations sit as comments on the preset values,
never in the rule logic. `Preset` derives serde so the desktop app can later
store organizer-made presets. Alternative: constructors on `Rules`
(`Rules::fnsl_2026()`); rejected, it ties the rules type to federations.
Alternative: presets as JSON files loaded at runtime; deferred, the core does
no I/O.

**Formula as a closed enum.** `enum RankingFormula { RawTotal, Ris(RisEdition) }`
with `match`. A new formula is a code change anyway, and an enum serializes
cleanly in the competition file. Alternative: trait objects; rejected, they do
not serialize.

**RIS from `osl_domain`.** The core calls
`osl_domain::ris::compute(bodyweight, total, gender, edition)`
(OpenStreetLifting `backend/crates/osl_domain/src/ris.rs:124`) instead of
carrying its own copy. One implementation means meet-day scores match the public
rankings, and the yearly constant refit (`ris.rs:4-5`) lands once. `osl_domain`
is `publish = false`, so it comes as a git dependency pinned to a revision:
`osl_domain = { git = "https://github.com/openstreetlifting/openstreetlifting", rev = "..." }`
(https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-dependencies-from-git-repositories),
without its optional `sql` and `utoipa` features. The core converts `Mass` to
`rust_decimal::Decimal` at the call and never passes `Gender::Mx`, for which
`constants()` panics (`ris.rs:95-101`). The rules store the edition, so a meet
keeps its scale after a new edition ships. Alternative: copy `ris.rs`; rejected,
two copies would drift every year.

**Workspace shaped like OpenStreetLifting's.** A root `Cargo.toml` with
`[workspace.package]` (edition 2024, `publish = false`, the release version),
`[workspace.dependencies]` and `[workspace.lints.clippy]` with `all`,
`pedantic`, `nursery` and `cargo` at warn, as in
`openstreetlifting/backend/Cargo.toml:16-28`. `rust-toolchain.toml` pins the
same channel as OpenStreetLifting (`backend/rust-toolchain.toml`). The desktop
app joins as a second member in the next change. The crate is `osm_domain`: `core` collides with Rust's
built-in `core` library (Cargo warns on `cargo new core`), and a bare `domain`
next to `osl_domain` hides which project owns it.

**Plate search over reachable loads.** Going from the lightest plate to the
heaviest, `loading.rs` records which loads the plates can make, then walks back
from the declared load, taking as many of the heaviest plates as it can. The
closest lower load is the largest one recorded. Alternative: always take the
largest plate that fits; rejected, with one 25 kg plate and two 20 kg plates it
refuses 40 kg.

**Vertical slices, test-first.** Tasks are ordered by behavior, not by module:
each slice runs one capability end to end through the public API and grows
every module it needs. Each slice starts with failing integration tests in
`crates/osm_domain/tests/`, which compile as a separate crate and see only the
public API (https://doc.rust-lang.org/book/ch11-03-test-organization.html).
Each spec scenario is covered by at least one test. Tests are named after the
behavior they check, as in OpenStreetLifting: `rejects_jump_below_minimum`.
Internal pieces with their own edge cases (mass conversion, fold ordering, plate
search) get unit tests in `#[cfg(test)]` modules.
Alternative: build modules bottom-up and test at the end; rejected, nothing
runs end to end until the last task and gaps in the specs surface late.

**CI and release adapted from OpenStreetLifting.**

- `ci-rust.yaml` from `ci-backend.yaml`: path filter, `cargo fmt --check`,
  Clippy with `-D warnings`, `cargo nextest run`, and a `ci-success` gate for
  branch protection. The Postgres, sqlx and importer jobs are dropped. The
  purity check keeps its shape: `cargo tree -p osm_domain` must hold no
  `tauri`, `tokio`, `sqlx` or `osl_db`.
- `ci-commitlint.yaml` and `commitlint.config.mjs` copied as is.
- `release-please` with the `simple` release type and one root package,
  bumping `$.workspace.package.version` in `Cargo.toml`, the same changelog
  sections, and the `Cargo.lock` refresh step on the release PR. The
  desktop change adds its `tauri.conf.json` and `package.json` to
  `extra-files`. The manifest starts at `0.0.0`, which release-please reads as
  "never released", so `initial-version` sets the first release to 0.1.0;
  without it the first release would be 1.0.0.
- `renovate.json` keeps the Cargo groups and adds GitHub Actions; the npm,
  Docker and Helm rules wait for the desktop change or are dropped.

**Crate layout.**

```
Cargo.toml       workspace: package, dependencies, clippy lints
rust-toolchain.toml
crates/osm_domain/src/
  mass.rs        Mass, unit conversion
  rules.rs       Rules, Format, Lift
  presets.rs     Preset, presets()
  meet.rs        Meet, Entry, categories
  event.rs       Event, EventId, fold, best lifts, totals
  validate.rs    declaration checks
  order.rs       lifting order
  ranking.rs     places, tie-breaks
  loading.rs     plate calculation
crates/osm_domain/tests/
  fixtures/      reference mock competition
  *.rs           one file per capability, one test per scenario
```

## Open Questions

None. The preset values were checked against both rulebooks. Neither defines
lots, a lifting-order tie-break, how to count age or the age at a shared
bound; FinalRep does not forbid a lighter next attempt (§5b covers the bar
within a round) and has no age groups; FNSL's "± 0,1 kg" (§6) is read as
applying to the lower bound too. The presets fill these gaps by choice, as the
"Preset choices beyond the rulebooks" requirement states. Appeal admissibility
(FR §4.1f, FNSL §10.2) is left to the officials, since the core records one
result per attempt, not each referee's vote.

## Risks / Trade-offs

- [Rulebooks change every year] → Rules are data; a new rulebook is a new preset
  value, old competition files keep their stored rules.
- [`osl_domain` changes its API] → Pin a revision; a bump is a deliberate
  change that CI builds and tests.
- [`rust_decimal` and `unicode-normalization` come in through `osl_domain`] →
  Accepted; both are pure Rust.
- [Integer grams overflow] → `i32` holds ±2,147,483 kg; enough for any added load or
  bodyweight.
