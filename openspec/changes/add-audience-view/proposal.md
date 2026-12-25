# Proposal

## Why

The scoring table screen is made for the officials: it shows buttons, history and
refusals. The audience, the athletes and the coaches need a screen they can read
from the back of the room.

## What Changes

- A second window shows the audience view on a projector or TV plugged into the
  laptop. It needs no network.
- It shows the current lifter, the next lifters, the result of the attempt and
  the provisional standings.
- The table can replace it with a break screen.

Out of scope: opening the view from another device (`add-lan-server`), the stream
overlay (`add-stream-overlay`), logos and themes.

## Capabilities

### New Capabilities

- `audience-view`: what the audience sees, and how the table controls it.

### Modified Capabilities

None.

## Open Questions

- How long does a result stay on screen before the next lifter? To choose in a
  rehearsal; 5 seconds is a starting point.
- Should the audience see athletes' bodyweights? The spec shows only the class.

## Impact

- `apps/desktop`: a second window. Depends on `add-desktop-poc` and
  `add-provisional-standings`.
