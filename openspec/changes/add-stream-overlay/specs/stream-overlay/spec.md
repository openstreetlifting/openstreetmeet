# Spec Delta

## Purpose

Shows the live state of the meet on top of a video stream, with no retyping.

## ADDED Requirements

### Requirement: Transparent page

The overlay SHALL be a web page with a transparent background that works as an OBS
browser source, designed for 1920 x 1080 and readable at 1280 x 720.

#### Scenario: Added to OBS

- **WHEN** the link is added as a browser source at 1920 x 1080
- **THEN** the video is visible everywhere except behind the overlay's parts

### Requirement: Overlay link

The app SHALL create a link that opens the overlay without a code. The link SHALL
give read-only access to the overlay only. The table SHALL be able to cancel it.

#### Scenario: OBS restarted

- **WHEN** OBS restarts during the meet
- **THEN** the overlay comes back without any action

#### Scenario: Link cancelled

- **WHEN** the table cancels the link
- **THEN** the page shows nothing and the link no longer works

### Requirement: Choice of parts

The overlay SHALL offer the current attempt, the result, the provisional standings
and the next lifters. The link SHALL set which parts are shown, so that several
OBS scenes can show different parts at the same time.

#### Scenario: Two scenes

- **WHEN** one source shows the current attempt and another the standings
- **THEN** each shows only its part and both stay up to date

### Requirement: Clean on stream

The overlay SHALL never show an error, a refusal or private data. When it loses
the laptop, it SHALL hide its parts after 10 seconds and show them again once
reconnected.

#### Scenario: Network cut

- **WHEN** the overlay loses the laptop for a minute
- **THEN** the stream shows the video alone, then the current attempt once back
