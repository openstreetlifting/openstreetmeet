# Proposal

## Why

Officials time the start of each attempt, the declarations and the rest between
attempts by hand. The durations differ between federations and local meets, so
they must be configurable.

## What Changes

- The rules hold four durations, each optional: time to start an attempt, time to
  declare the next one, rest between attempts, and rest between lifts.
- The app runs the timers and shows when one has ended. A timer never judges an
  attempt and never declares a load by itself.
- When the time to declare ends, the table accepts the proposed load with one key.
- The FinalRep and FNSL presets hold their durations.

Out of scope: the deadline to change an opener before the flight, and the time to
leave the platform.

## Capabilities

### New Capabilities

- `timers`: the configurable durations and what happens when they end.

### Modified Capabilities

None.

## Open Questions

- Who starts the start timer: the table, or the front referee's device?
  The spec says the table.
- Should the audience see the start timer?
- The rest between lifts counts from the athlete's last judged attempt. Should it
  count from the end of the flight instead?

## Impact

- `osm_domain`: rules and presets. The crate reads no clock: the app gives it the
  time.
- `apps/desktop`: scoring table and audience view.
- Competition files saved before this change hold no durations and must still
  open, with every timer off.
