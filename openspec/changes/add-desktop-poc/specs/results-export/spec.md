# Spec Delta

## Purpose

Shows final results at the venue and, if the organizer agrees, prepares the
files OpenStreetLifting imports, so results reach the public rankings without
retyping.

## ADDED Requirements

### Requirement: Results page

The app SHALL show results per class and the absolute ranking, with every
attempt, best lifts, total and place, and mark bomb-outs, guests, out-of-class
athletes and athletes without a bodyweight.

#### Scenario: Bomb-out shown

- **WHEN** an athlete bombed out
- **THEN** the results show their attempts, no total and no place

### Requirement: Organizer consent

The app SHALL prepare files for OpenStreetLifting only after the organizer
agrees, for that meet. It SHALL first say that names, sex, country, bodyweights,
attempts and places become public, under the CC0 public domain dedication. The
choice SHALL be off by default and stored with the meet.

#### Scenario: No consent

- **WHEN** the organizer has not agreed
- **THEN** no file for OpenStreetLifting is created and the results page still
  works

### Requirement: Files for OpenStreetLifting

The app SHALL create one zip holding `competition.toml` and `entries.csv` in the
OpenStreetLifting import format, and a list of the linked athletes with their
slugs. It SHALL hold no date of birth. The app SHALL list missing information,
such as the country of the meet, before creating the zip.

#### Scenario: Export

- **WHEN** the organizer has agreed and exports a finished meet
- **THEN** the two files import into OpenStreetLifting without edits

#### Scenario: Failed bodyweight attempt

- **WHEN** an athlete failed a muscle-up at 0 kg and did not declare the next one
- **THEN** `entries.csv` holds `0x` for the first and an empty cell for the second

#### Scenario: Missing country

- **WHEN** the meet has no country
- **THEN** the app asks for it and creates no zip

### Requirement: Sending the files by email

The app SHALL open an email draft to OpenStreetLifting in the user's mail
program, show the zip to attach, and show the address for users without a mail
program. The app SHALL send nothing by itself. The zip SHALL be created offline
and stay available to send later.

#### Scenario: Send after the meet

- **WHEN** the zip was created offline and the organizer later has a connection
- **THEN** they can open the draft and attach the same zip

#### Scenario: No mail program

- **WHEN** the laptop has no mail program
- **THEN** the app shows the address and where the zip is
