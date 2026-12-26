# Proposal

## Why

One laptop with one screen is not enough on a busy platform: the speaker, the
loaders and the warm-up room each need their own view, and referees need devices
to vote. Venues often have no internet and no usable Wi-Fi.

## What Changes

- The laptop can serve web pages to devices on the local network. Nothing is
  installed on them, and no internet is needed.
- Only the laptop writes the competition file. Devices send requests; the laptop
  checks them, saves, then updates every screen.
- Devices join with a code for one role. The table approves every device that can
  send something, and can remove any device.
- First pages: audience view, speaker, loaders and warm-up room.
- The app helps set up the network, with or without Wi-Fi at the venue.

Out of scope: referee devices, athlete tablets and the stream overlay, which are
separate changes; access from the internet; live merging of two platforms, which
stays a file merge; encrypted pages (HTTPS).

## Capabilities

### New Capabilities

- `lan-server`: serving the meet on the local network, and what happens when the
  network fails.
- `device-access`: joining, roles, approval and removal of devices.
- `live-views`: the speaker, loader and warm-up pages.

### Modified Capabilities

None.

## Decisions to review

- **Own router, no internet.** A small router brought by the organizer is the
  recommended setup. A phone hotspot is the fallback. The Windows hotspot needs an
  internet connection to share, and venue Wi-Fi may stop devices from reaching
  each other.
- **No HTTPS.** A laptop without a public name can only offer a self-signed
  certificate, which makes every phone show a security warning. The password of
  the router protects the traffic instead. As a consequence, browsers do not let
  the pages keep the screen awake or use the camera.

## Open Questions

- Is unencrypted HTTP on a password-protected router acceptable? The spec says
  yes. HTTPS would allow the camera and keep screens awake, but shows a security
  warning on every phone.
- Which router do we recommend and test with?
- Do the 10-minute codes and the 5 wrong tries suit a real meet?
- Should a second laptop receive every event, to take over if the first one
  fails? The spec does not cover it.

## Impact

- `apps/desktop`: a web server in the app, and pages sharing its components.
- Depends on `add-desktop-poc`, `add-audience-view` and
  `add-provisional-standings`.
