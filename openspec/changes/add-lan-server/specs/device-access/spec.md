# Spec Delta

## Purpose

Makes sure that only the right people send data during the meet, and that nobody
on the network sees private data.

## ADDED Requirements

### Requirement: One role per device

A device SHALL join with one role: display, speaker, loader or warm-up. The laptop
SHALL refuse any request its role does not allow, whatever page the device shows.

#### Scenario: Display sends a judgment

- **WHEN** a device with the display role sends a judgment
- **THEN** the laptop refuses it and the log does not change

### Requirement: Join codes

The app SHALL show a code and a QR code for each role. A code SHALL be random,
work for its role only and expire after 10 minutes. The user SHALL be able to
replace it at any time, which SHALL not disconnect devices that already joined.

#### Scenario: Expired code

- **WHEN** a device uses a code shown 15 minutes ago
- **THEN** it is refused and told to ask for a new one

#### Scenario: Code of another role

- **WHEN** a device joins with the display code
- **THEN** it gets the display role and no other

### Requirement: Approval by the table

A role that can send data SHALL need the approval of the table for each device,
even with a valid code. A role that can only read SHALL need the code alone. The
speaker, loader, display and warm-up roles SHALL be read-only.

#### Scenario: Speaker joins

- **WHEN** a phone joins with the speaker code
- **THEN** it shows the speaker page without an approval

#### Scenario: Device waiting for approval

- **WHEN** a device joins with the code of a role that can send data
- **THEN** it can send nothing until the table approves it

### Requirement: Guessing codes

The laptop SHALL block a device for one minute after 5 wrong codes, and SHALL tell
the table.

#### Scenario: Spectator tries codes

- **WHEN** a phone enters 5 wrong codes
- **THEN** its next tries are refused for one minute and the table is told

### Requirement: Connected devices

The table SHALL see each device with its name, role and connection state, and
SHALL be able to remove one or all of them. A removed device SHALL lose access at
once and SHALL need a new code.

#### Scenario: Lost phone

- **WHEN** the table removes the speaker's phone
- **THEN** the phone shows no more data and cannot reconnect by itself

### Requirement: Private data stays on the laptop

The laptop SHALL never send dates of birth, the event history or the competition
file to a device. The keys that let devices reconnect SHALL not be stored in the
competition file.

#### Scenario: File shared after the meet

- **WHEN** the competition file is copied to another person
- **THEN** it holds nothing that gives access to the laptop

### Requirement: Network protection warning

When starting the server, the app SHALL explain that the traffic is not encrypted
and that the network needs a password known only to the officials.

#### Scenario: First start

- **WHEN** the user starts the server for a meet the first time
- **THEN** the app shows the warning before devices can join
