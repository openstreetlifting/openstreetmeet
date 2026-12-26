# Spec Delta

## Purpose

Makes OpenStreetLifting's athletes and best results available at a venue without
internet.

## ADDED Requirements

### Requirement: Downloaded archive

When online, the app SHALL download the archive in the background and replace the
previous one completely. It SHALL show the date of the archive. A failed or
damaged download SHALL keep the previous archive.

#### Scenario: Connection lost during the download

- **WHEN** the connection drops halfway
- **THEN** the previous archive still works and its date does not change

#### Scenario: Athlete removed from OpenStreetLifting

- **WHEN** an athlete's name was removed and the app downloads the new archive
- **THEN** the search no longer finds that name

### Requirement: Search without internet

The athlete search SHALL use the archive when there is no network, ignoring case
and accents, and SHALL show the date of the archive. Without an archive, the
search SHALL say that it needs a connection.

#### Scenario: Registration at the venue

- **WHEN** the laptop is offline with an archive and the user searches "clement"
- **THEN** athletes named "Clément" are found and can be linked

### Requirement: Best result beaten

When an athlete declares a load above the best result of the archive for the same
sex, weight class and lift, the app SHALL tell the table. It SHALL call it the best
result known to OpenStreetLifting, never an official record, and SHALL not set the
record flag by itself.

#### Scenario: Possible record

- **WHEN** the archive's best dip in men -73 is 100 kg and an athlete of that class
  declares 101.25 kg
- **THEN** the table is told, and the record flag stays off until the table sets it

### Requirement: Archive kept apart from the meet

The archive SHALL not be stored in the competition file. An entry SHALL keep only
the data of its own linked athlete.

#### Scenario: Meet file opened elsewhere

- **WHEN** the competition file is opened on a laptop without the archive
- **THEN** the meet opens with its linked athletes
