# Spec Delta

## Purpose

Shows final results at the venue and exports them in the format
OpenStreetLifting imports, so results reach the public rankings without
retyping.

## ADDED Requirements

### Requirement: Results page

The app SHALL show results per class and the ranking across classes, with
every attempt, best lifts, total and place, and mark bomb-outs, guests and
out-of-class athletes.

#### Scenario: Bomb-out shown

- **WHEN** an athlete bombed out
- **THEN** the results show their attempts, no total and no place

### Requirement: OpenStreetLifting CSV export

The app SHALL export results as CSV in the OpenStreetLifting import format,
including the OpenStreetLifting athlete id when linked.

#### Scenario: Export

- **WHEN** the user exports results
- **THEN** the CSV imports into OpenStreetLifting without edits
