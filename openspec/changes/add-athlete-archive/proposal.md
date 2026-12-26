# Proposal

## Why

Searching OpenStreetLifting needs internet, but registrations are often finished
at the venue, without it. The best results of the archive are also useful to the
speaker during the meet.

## What Changes

- The app downloads one file with the athletes and best results of
  OpenStreetLifting, and searches it offline.
- The app shows when it was downloaded and replaces it when online, so athletes
  who asked for removal disappear.
- During the meet, the app tells when a load beats the best result known in the
  archive.

OpenStreetLifting stays read-only: nothing is sent to it.

Out of scope: deciding whether a lift is an official record, which belongs to the
federation; showing an athlete's full history.

## Capabilities

### New Capabilities

- `athlete-archive`: the downloaded OpenStreetLifting data and its use offline.

### Modified Capabilities

None.

## Open Questions

- How does OpenStreetLifting publish the file: a release asset, or a page of its
  website? In which format, and how often?
- How old can an archive be before the app warns the user?

## Impact

- **OpenStreetLifting must publish this file.** It does not exist today, and the
  change waits for it. The search API returns at most 20 athletes per request, so
  it is not a way to download the archive.
- `apps/desktop`: registration and scoring table. Depends on `add-desktop-poc`.
