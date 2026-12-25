# Proposal

## Why

Once an athlete declares a load, nothing can take them out of the lifting order
except a judgment. An athlete who skips their 3rd squat, leaves injured or is
disqualified stays next in line, and the table has to enter a no lift that never
happened. Results also need to tell a disqualification from a bomb-out.

## What Changes

- The table can pass an attempt. It leaves the lifting order and gets no
  proposed load, unlike an attempt not declared yet.
- The table can withdraw an athlete from the meet, and undo it. The athlete keeps
  their results, and their place if their total is complete.
- The officials can disqualify an athlete, and reverse it, with a name and a
  reason. The athlete keeps their attempts but holds no total and no place.
- Each of these is an event in the log.

Out of scope: athletes who never show up, the screens for these actions, the
declaration timer, and athletes without a bodyweight.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `attempts`: adds passed attempts, withdrawal and disqualification. The
  capability comes from `add-core-domain`, which must be archived first.

## Open Questions

- Does declaring again after a pass count as a change of the attempt? The design
  says yes, so an athlete with no change left needs the head judge.
- Is an athlete who never shows up a withdrawal, or a state of its own?
  OpenStreetLifting has a separate `no_show` status.

## Impact

- `osm_domain`: events, attempt table, declaration checks, proposed load,
  lifting order, totals and rankings.
- `add-desktop-poc`: the scoring table needs these actions, and the results page
  needs to mark disqualified athletes. That change is updated separately.
