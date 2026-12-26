# Proposal

## Why

Referees show cards that the table reads and types. With a device each, their
votes reach the table directly, stay secret until everyone has voted, and give the
reason of each red.

## What Changes

- Three phones or tablets join as left, front and right referee.
- Each referee votes white, or red with a reason. Votes stay hidden until all
  three are in.
- The app works out the result with the voting rule of the meet, and the table
  confirms it with one key before it is recorded and shown.
- The table can always judge by hand.
- When the votes make an appeal inadmissible, the app warns and the officials
  decide.

Out of scope: dedicated hardware buttons, jury devices, video replay.

## Capabilities

### New Capabilities

- `referee-devices`: voting from three devices, and confirming the result.

### Modified Capabilities

None.

## Open Questions

- Do the lights show only after the table confirms, or as soon as the three votes
  are in? The spec says after the table confirms, which avoids showing a wrong
  result but adds a short delay.
- Can the jury vote from devices too?
- If a FinalRep head judge says that one red for depth and one for lockout is a no
  lift, the voting rule of `add-referee-votes` changes.

## Impact

- Depends on `add-referee-votes`, which holds the votes and the voting rule, and
  on `add-lan-server`.
- The audience view, the speaker view and the overlay show the three votes.
