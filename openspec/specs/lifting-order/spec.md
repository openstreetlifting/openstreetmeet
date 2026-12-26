# lifting-order Specification

## Purpose

Tells the scoring table who lifts next in a flight, computed from the
declarations so any correction updates the order at once.

## Requirements

### Requirement: Lifting order is computed

The lifting order SHALL be computed from the current attempts and never stored,
for one day, platform, flight and lift.

#### Scenario: Correction reorders

- **WHEN** an athlete's declared load is corrected from 50 kg to 40 kg
- **THEN** the order reflects 40 kg without any other action

### Requirement: Round by round, ascending load

Within a flight and lift, every athlete SHALL finish attempt N before anyone
takes attempt N+1. Within a round, athletes SHALL lift in ascending declared
load, whatever their sex, weight class or division.

#### Scenario: Round order

- **WHEN** A declares 40 kg and B declares 30 kg for attempt 1
- **THEN** B lifts before A

#### Scenario: Two categories in one flight

- **WHEN** A (-73) declares 80 kg, B (-66) 85 kg and C (-73) 90 kg in the same
  flight
- **THEN** they lift in the order A, B, C

#### Scenario: Next round waits

- **WHEN** A has taken attempt 1 and B has not
- **THEN** B's attempt 1 comes before A's attempt 2

### Requirement: Tie-breaks in the order

When declared loads are equal, the system SHALL order athletes by the rules'
lifting-order tie-break criteria, applied in the order the rules list them.
The criteria SHALL be chosen from: bodyweight (lighter first) and order of the
previous attempt (kept; it separates no one in the first round). An athlete
with no bodyweight, or who skipped the previous attempt, SHALL come last for
that criterion. Name SHALL always break any tie that remains, so the order is
never ambiguous.

#### Scenario: Previous order decides

- **WHEN** the criteria are previous order then bodyweight, B (75 kg) lifted
  before A (70 kg) in round 1, and both declare 45 kg in round 2
- **THEN** B lifts before A

#### Scenario: Previous attempt skipped

- **WHEN** the criterion is previous order, A skipped attempt 1, B took it, and
  both declare 45 kg in round 2
- **THEN** B lifts before A

#### Scenario: Bodyweight decides

- **WHEN** the criteria are bodyweight only, and A (70 kg) and B (75 kg) both
  declare 40 kg
- **THEN** A lifts before B

#### Scenario: Name as last resort

- **WHEN** no criterion separates A ("Alves") and B ("Bauer") at 40 kg
- **THEN** A lifts before B

### Requirement: Athletes without a declaration

An athlete with no declared load for the current round, or who has finished the
lift, SHALL not appear among the pending lifters.

#### Scenario: Skipped attempt

- **WHEN** an athlete skips attempt 3
- **THEN** the athlete is not in the pending order for round 3

### Requirement: Retakes in the order

A retake of attempt N SHALL join the athletes still to lift in round N and SHALL
be ordered by load like any other attempt of that round.

#### Scenario: Retake in its round

- **WHEN** A is granted a retake of attempt 2 at 45 kg, and B (50 kg) and C
  (42.5 kg) have not yet taken attempt 2
- **THEN** the pending order is C, A, B

### Requirement: Manual override of the current lifter

The table SHALL be able to choose the current lifter and attempt by hand. The
override SHALL not change the computed order.

#### Scenario: Athlete not ready

- **WHEN** the table selects the second athlete in the order as current
- **THEN** that athlete is current and the computed order is unchanged
