# Spec Delta

## Purpose

Gets athletes into the meet, by hand, from a spreadsheet, or linked to their
OpenStreetLifting identity so results attach to the right person.

## ADDED Requirements

### Requirement: Manual entry

The user SHALL add, edit and remove an athlete with first name, last name, sex,
date of birth, country, club, division, weight class, guest flag and muscle-up
variant.

#### Scenario: Add an athlete

- **WHEN** the user fills the form and saves
- **THEN** the athlete appears in the registration list

#### Scenario: Too old for the division

- **WHEN** the user registers a 36-year-old athlete in a division for ages 18
  to 35
- **THEN** the form refuses the division and shows its age range

### Requirement: CSV import

The user SHALL import athletes from a CSV file following a documented template.
Invalid rows SHALL be listed with the reason and SHALL not be imported.

#### Scenario: Row with unknown class

- **WHEN** a CSV row names a weight class the meet does not define
- **THEN** that row is reported with the reason and the other rows are imported

### Requirement: OpenStreetLifting search

When online, the user SHALL search OpenStreetLifting athletes by name and link
an entry to an athlete, filling first name, last name, sex and country. The date
of birth SHALL be entered by hand, since OpenStreetLifting does not publish it.
Offline, the search SHALL be unavailable and say why.

#### Scenario: Link an athlete

- **WHEN** the user searches "Huynh" and picks a result
- **THEN** the entry stores the athlete's OpenStreetLifting slug, name, sex and
  country, and the form asks for the date of birth

#### Scenario: Offline

- **WHEN** there is no network
- **THEN** the search shows it needs a connection and manual entry still works

### Requirement: Duplicate warning

The app SHALL warn when a new entry has the same name and date of birth as an
existing one.

#### Scenario: Same athlete twice

- **WHEN** the user adds an athlete matching an existing name and date of birth
- **THEN** the app warns before saving
