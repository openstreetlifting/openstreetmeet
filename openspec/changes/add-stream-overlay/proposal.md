# Proposal

## Why

Meets are streamed with OBS, and someone retypes the lifter, the load and the
result by hand on top of the video.

## What Changes

- The laptop serves a transparent page that OBS adds as a browser source.
- The page has parts that can each be shown or hidden: current attempt, result,
  standings, next lifters.
- OBS opens it with a link made in the app, since it cannot type a join code.

Out of scope: controlling OBS, video replay, sending the stream, sponsor logos.

## Capabilities

### New Capabilities

- `stream-overlay`: the page shown on top of the stream.

### Modified Capabilities

None.

## Open Questions

- Is one neutral style enough, or must organizers choose colors and add a logo?
- Does the overlay need a delay, to match a delayed video?

## Impact

- Depends on `add-lan-server`. OBS can run on the laptop or on another computer of
  the network.
