# Spec Delta

## Purpose

Lets the officials continue the meet on paper when the laptop fails, and post the
results in the venue.

## ADDED Requirements

### Requirement: Flight sheets

The app SHALL print, or save as PDF, a sheet per flight with each athlete's name,
weight class, bodyweight, equipment settings, attempts already declared or judged,
and empty boxes for the others. It SHALL work offline.

#### Scenario: Before the flight

- **WHEN** the user prints flight A after the weigh-in
- **THEN** the sheet holds the openers in lifting order and empty boxes for the
  other attempts

#### Scenario: During the meet

- **WHEN** the user prints flight A after the muscle-ups
- **THEN** the sheet holds the muscle-up results and the time it was printed

### Requirement: Printed results

The app SHALL print, or save as PDF, the results by class and the absolute
ranking, in the language the user picks.

#### Scenario: Results in the venue

- **WHEN** the meet is finished and the user prints the results
- **THEN** the pages hold every athlete's attempts, total and place
