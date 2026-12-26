# Proposal

## Why

After each attempt, athletes queue at the table to give their next load, and the
table types it while running the platform. A shared tablet near the platform lets
athletes enter it themselves.

## What Changes

- A tablet joins with a new athlete tablet role, approved by the table.
- An athlete picks their name, types their personal code and declares, changes or
  passes their next attempt.
- The same checks as at the table apply. Only the table can force a refused load.

Out of scope: athletes' own phones, which would open the network to everyone;
scanning a QR code with the tablet, which browsers allow only on encrypted pages;
changing openers.

## Capabilities

### New Capabilities

- `athlete-declarations`: athletes declaring their attempts on a shared tablet.

### Modified Capabilities

None.

## Open Questions

- Is a typed 4-digit code acceptable instead of the QR code FinalRep describes?
  Scanning needs HTTPS, see `add-lan-server`.
- Can a coach declare for their athlete with the athlete's code?

## Impact

- Depends on `add-lan-server`, `add-withdrawals` and `add-attempt-timers`.
- The weigh-in page gives each athlete their code.
