# Spec Delta

## Purpose

Shows the meet to the audience, athletes and coaches on a large screen, without
the controls and private data of the scoring table.

## ADDED Requirements

### Requirement: Audience window

The app SHALL open the audience view in a second window that can fill a second
screen. Closing it, or unplugging the screen, SHALL not affect the scoring table.
It SHALL work with no network.

#### Scenario: Projector unplugged

- **WHEN** the projector is unplugged during an attempt
- **THEN** the scoring table keeps working and the view can be opened again

### Requirement: Current attempt

The view SHALL show the current lifter's name, country or club, weight class,
lift, attempt number and load, the plates to load, and the next lifters. It SHALL
follow the attempt that is current on the scoring table.

#### Scenario: Table picks another lifter

- **WHEN** the table selects another athlete as current
- **THEN** the view shows that athlete

### Requirement: Result of the attempt

The view SHALL show good lift or no lift once the attempt is judged, with the
reason of a no lift when there is one, and keep it long enough to be read before
the next lifter. A corrected result SHALL replace it.

#### Scenario: No lift with a reason

- **WHEN** a dip is judged no lift for "shoulder depth"
- **THEN** the view shows no lift and the reason

### Requirement: Standings on screen

The view SHALL show the provisional standings of the current lifter's class,
labelled as provisional until the class is finished. A projected total SHALL be
labelled as projected.

#### Scenario: Class still lifting

- **WHEN** a class has squats left
- **THEN** its standings are labelled provisional

### Requirement: Break screen

The table SHALL be able to show a break screen with a typed message and the next
flight in lifting order, and to return to the current attempt.

#### Scenario: Break between flights

- **WHEN** the table starts a break with the message "Back at 14:00"
- **THEN** the view shows the message and the first lifters of the next flight

### Requirement: Nothing private on screen

The view SHALL never show dates of birth, officials' notes, the event history or
refusals.

#### Scenario: Refused declaration

- **WHEN** the table enters a declaration that is refused
- **THEN** the view does not change

### Requirement: Readable from a distance

The current lifter's name, load and result SHALL stay on one screen without
scrolling, from 1280 x 720 up, whatever the length of the name. A result SHALL
never rely on color alone.

#### Scenario: Long name

- **WHEN** the current lifter has a 40-character name on a 1280 x 720 projector
- **THEN** the name, the load and the result are all visible
