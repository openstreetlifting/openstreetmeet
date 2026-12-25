# Spec Delta

## Purpose

Lets volunteers practice the whole meet before the day, without any risk for the
real one.

## ADDED Requirements

### Requirement: Rehearsal meet

The user SHALL be able to start a rehearsal with invented athletes, bodyweights
and openers, from the rules of an existing meet or of a preset. It SHALL be saved
in its own file and SHALL never change the existing meet.

#### Scenario: Practice with the real rules

- **WHEN** the user starts a rehearsal from Saturday's meet
- **THEN** a new file holds invented athletes with the same rules, and Saturday's
  file is unchanged

### Requirement: Rehearsal is marked

Every screen, view and printed sheet of a rehearsal SHALL say that it is a
rehearsal. A rehearsal SHALL not be exported for OpenStreetLifting and SHALL not
be merged with a real meet.

#### Scenario: Rehearsal opened on the day

- **WHEN** the table opens the rehearsal by mistake
- **THEN** the scoring table shows that it is a rehearsal

#### Scenario: Export refused

- **WHEN** the user tries to export a rehearsal for OpenStreetLifting
- **THEN** the app refuses and says why
