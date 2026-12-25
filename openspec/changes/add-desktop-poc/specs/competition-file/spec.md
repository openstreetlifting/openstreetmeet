# Spec Delta

## Purpose

Keeps a whole meet in one file that survives crashes and power cuts, can be
copied to a USB stick, and opens in later versions of the app.

## ADDED Requirements

### Requirement: One file per competition

A competition SHALL be saved as one JSON file, with no database, holding a meet
id, the platform number of the laptop, the meet, rules, entries and event log,
and a schema version number.

#### Scenario: Open on another laptop

- **WHEN** the file is copied to another laptop with the app and opened
- **THEN** the meet appears in the same state

### Requirement: Platform number

The meet setup SHALL ask for the platform number of the laptop. Every event
recorded on that laptop SHALL carry it.

#### Scenario: Second platform

- **WHEN** the organizer sets up a laptop as platform 2
- **THEN** every event it records carries platform 2

### Requirement: Save on every event

The app SHALL write the file after every event, before confirming the action to
the user. No user action SHALL be needed to save.

#### Scenario: Power cut

- **WHEN** the laptop loses power right after an attempt is judged and confirmed
- **THEN** reopening the file shows that judgment

### Requirement: Atomic writes

A write SHALL never leave a partial file: the app SHALL write a temporary file
and replace the competition file in one step.

#### Scenario: Crash during write

- **WHEN** the app crashes in the middle of a write
- **THEN** the competition file holds either the previous or the new state, and
  opens

### Requirement: Timestamped backups

When the app saves an event and the newest backup is 5 minutes old or more, or
there is none, it SHALL copy the file to a timestamped backup next to it. It
SHALL keep the newest 50 backups. With no new event, no backup is made.

#### Scenario: Corrupted file

- **WHEN** the competition file is corrupted
- **THEN** the user can open the most recent backup from the app

### Requirement: One window per file

The app SHALL open a competition file in one window at a time on a laptop. A
second window or a second copy of the app SHALL refuse to open it, say that it is
already open, and change nothing. A crash SHALL not leave the file blocked.

#### Scenario: File already open

- **WHEN** a meet is open and the user opens the same file again
- **THEN** the second window refuses it and no event of the first one is lost

#### Scenario: Open still refused after a save

- **WHEN** the first window has saved an event and the user opens the same file
  again
- **THEN** the second window still refuses it

#### Scenario: Reopen after a crash

- **WHEN** the app crashes with a meet open and is started again
- **THEN** the meet opens without any manual step

### Requirement: Second backup folder

The user SHALL be able to choose a second folder for backups, such as a USB
stick. The app SHALL copy each backup there too, and once more when the meet is
closed. A failed copy SHALL show a warning and SHALL never block or delay an
action. The app SHALL warn when the folder is on the same disk as the file.

#### Scenario: Laptop lost after the meet

- **WHEN** the second folder is on a USB stick and the meet is closed
- **THEN** the USB stick holds a file that opens with every result

#### Scenario: USB stick unplugged

- **WHEN** the USB stick is removed during the meet
- **THEN** the app warns that the second backup fails and attempts are still
  judged and saved

### Requirement: Migration on open

Opening a file with an older schema version SHALL migrate it to the current
version and keep a copy of the original. Opening a file from a newer version
SHALL be refused with a message naming the required app version.

#### Scenario: Old file

- **WHEN** a file with schema version 1 is opened by an app at version 2
- **THEN** the meet opens and the original file is kept as a copy

### Requirement: Merge another platform

The app SHALL merge the event log and entries of another platform's file for the
same meet id. Events with the same id and the same content SHALL appear once.
The merge SHALL be refused, naming the platform, when two events share an id
but differ, and refused when the meet ids differ.

#### Scenario: Two platforms

- **WHEN** platform 2's file is merged into platform 1's
- **THEN** results include both platforms' athletes and no event is duplicated

#### Scenario: Same platform number on two laptops

- **WHEN** both laptops were set up as platform 1 and their files are merged
- **THEN** the merge is refused with a message naming platform 1, and neither
  file changes

#### Scenario: Different meet

- **WHEN** a file from another meet is merged
- **THEN** the merge is refused

### Requirement: Works offline

Every feature except the OpenStreetLifting athlete search SHALL work with no
network.

#### Scenario: No network at the venue

- **WHEN** the laptop has no network
- **THEN** setup, registration by hand or CSV, weigh-in, scoring table, results
  and export all work
