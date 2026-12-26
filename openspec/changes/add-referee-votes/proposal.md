# Proposal

## Why

The app stores one result per attempt: the referees apply the voting rule
themselves and the table enters good lift or no lift. It cannot work out the
result from the votes, show the referees' lights, or check whether an appeal is
admissible.

The voting rule differs between federations, so it must be configurable:

- FinalRep (§4.2b-c): one red gives a no lift, except for shoulder depth in the
  dip, and lockout and depth in the squat, where one red is not enough.
- FNSL (§10.1): two reds give a no lift, except for elbows passing one after the
  other in the muscle-up, the chin not passing the bar in the pull, and missed
  commands, where one fault is enough.

This change waits for the referee devices. Without them, the table would have to
type three votes for every attempt.

## What Changes

- A judgment can hold the votes of the three referees.
- The rules set how many reds give a no lift. A no lift reason can hold its own
  number, so renaming the reason keeps it.
- The result is computed from the votes. The table can still enter a result
  without votes.
- The FinalRep and FNSL presets hold the voting rules above. The FNSL preset gets
  a "Chin height" reason for the pull, which it needs for its exception.

Out of scope: the referee devices, the screens that show the lights, and the
check of appeals against the votes. That check will only warn: the officials
decide whether an appeal is admissible.

## Capabilities

### New Capabilities

- `judging`: the referees' votes, the voting rule and the result they give.

### Modified Capabilities

None.

## Open Questions

- FinalRep: in the squat, is one red for lockout and one red for depth, from two
  referees, a no lift? §4.2b does not say. The spec below counts each reason
  apart, which gives a good lift, because §4.2b compares the judges on "the same
  criteria". To confirm with a FinalRep head judge.

## Impact

- `osm_domain`: judgments, rules and presets.
- Competition files saved before this change hold judgments without votes and
  must still open.
