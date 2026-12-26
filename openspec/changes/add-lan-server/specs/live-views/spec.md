# Spec Delta

## Purpose

Gives each helper of the platform the information they need on their own device,
updated with the scoring table.

## ADDED Requirements

### Requirement: Views follow the table

Every view SHALL show a change within one second of its save on a working network,
and SHALL let each device choose its language.

#### Scenario: Attempt judged

- **WHEN** the table judges the current attempt
- **THEN** every connected view shows the next lifter within one second

### Requirement: Audience view on a device

A device with the display role SHALL show the audience view, controlled by the
table like the second window.

#### Scenario: Smart TV

- **WHEN** a TV with a browser joins as a display
- **THEN** it shows the same content as the audience window

### Requirement: Speaker view

The speaker view SHALL show the current lifter with their club, country, attempt,
load and best lifts, the next three lifters, the provisional standings of the
class, and the first lifters of the next flight.

#### Scenario: End of a flight

- **WHEN** flight A has two lifters left in its last round
- **THEN** the speaker sees them, then the first lifters of flight B

### Requirement: Loader view

The loader view SHALL show the plates of the current and next attempts, what to
add or remove between them, and the athlete's equipment settings: squat rack
height, dip bar width, box height and distance.

#### Scenario: Next squat is heavier

- **WHEN** the current squat is 180 kg and the next one 185 kg
- **THEN** the view shows the plates to add on each side and the next rack height

#### Scenario: Next load changes

- **WHEN** the next athlete changes their load
- **THEN** the view updates and marks the change

### Requirement: Warm-up view

The warm-up view SHALL show the lifting order of the current round and of the next
flight, with the number of attempts before each athlete.

#### Scenario: Athlete warming up

- **WHEN** four attempts remain before an athlete's opener
- **THEN** the view shows 4 next to their name
