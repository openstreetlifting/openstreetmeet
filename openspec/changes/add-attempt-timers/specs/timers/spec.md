# Spec Delta

## Purpose

Helps the officials apply the time limits of the meet, without ever deciding in
their place.

## ADDED Requirements

### Requirement: Configurable durations

The rules SHALL hold the time to start an attempt, the time to declare the next
attempt, the rest between two attempts of a lift and the rest between two lifts.
Each SHALL be editable and MAY be off. A timer that is off SHALL not be shown.

#### Scenario: Local meet without a declaration limit

- **WHEN** the organizer turns off the time to declare
- **THEN** no declaration timer is shown and no athlete is flagged for it

#### Scenario: Two minutes to start

- **WHEN** the organizer sets the time to start to 120 seconds
- **THEN** the start timer counts down from 120 seconds

### Requirement: Start timer

The table SHALL start, stop and reset the timer of the current attempt with the
keyboard. When it ends, the app SHALL show it and SHALL not judge the attempt.
Moving to another attempt SHALL reset it.

#### Scenario: Time runs out

- **WHEN** the start timer reaches zero
- **THEN** the screen shows that the time is over and the attempt has no result

#### Scenario: Loading problem

- **WHEN** the table resets the timer after a loading mistake
- **THEN** the athlete gets the full time again

### Requirement: Declaration timer

The time to declare SHALL run from the judgment of an athlete's attempt until
their next declaration. When it ends, the app SHALL flag the athlete, and the
table SHALL accept the proposed load with one key or type the athlete's load. The
app SHALL never declare a load by itself.

#### Scenario: Proposed load accepted

- **WHEN** an athlete's time to declare ends after a good dip at 40 kg with a
  minimum jump of 1.25 kg, and the table accepts the proposed load
- **THEN** the next dip is declared at 41.25 kg

#### Scenario: Load given in time but typed late

- **WHEN** the time ends and the table types the load the athlete had announced
- **THEN** that load is declared

#### Scenario: Passed attempt

- **WHEN** the athlete passes their next attempt
- **THEN** no declaration timer runs for it

### Requirement: Rest between attempts

The app SHALL warn when the current lifter's rest since their last judged attempt
is shorter than the rules require, and show the time left. The table SHALL be able
to continue anyway.

#### Scenario: Small flight

- **WHEN** the rest between attempts is 6 minutes and the next lifter was judged 4
  minutes ago
- **THEN** the table sees that 2 minutes are left and can still call them

### Requirement: Timers after a restart

After the app restarts, the declaration and rest timers SHALL continue from the
time of the judgment. The start timer SHALL be stopped at its full duration.

#### Scenario: App restarted

- **WHEN** the app restarts 1 minute after a judgment and the time to declare is 3
  minutes
- **THEN** the athlete has 2 minutes left

### Requirement: Timer durations of the presets

The FinalRep 2027.1 preset SHALL hold 60 seconds to start (FR §1j), 3 minutes to
declare (FR §5d), 6 minutes between attempts (FR §1l) and no rest between lifts.
The FNSL March 2026 preset SHALL hold 60 seconds, 3 minutes, 6 minutes, and 20
minutes between lifts (FNSL §9.2-9.3).

#### Scenario: Rest between lifts

- **WHEN** an athlete finished their pulls 15 minutes ago and is called for their
  1st dip
- **THEN** the FNSL preset gives a rest warning and the FinalRep preset does not
