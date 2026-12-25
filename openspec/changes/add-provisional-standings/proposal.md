# Proposal

## Why

Places exist only for athletes with a complete total, so nobody has one before
the last lift. The speaker, the coaches and the audience want to know who leads
during the meet.

## What Changes

- `osm_domain` ranks athletes during the meet by the good lifts they have so far.
- It also gives a projected total, which assumes that the declared loads are
  lifted. It is only informative and gives no place.

Out of scope: the screens that show them, and the load an athlete needs to take
the lead.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scoring-ranking`: adds provisional standings and projected totals. The
  capability comes from `add-core-domain`, which must be archived first.

## Open Questions

- Should the app also give a provisional RIS ranking, or only standings by class?
  The spec covers classes only.
- Should it compute the load an athlete needs to take the lead?

## Impact

- `osm_domain`: rankings. Builds on the withdrawals and disqualifications of
  `add-withdrawals`.
