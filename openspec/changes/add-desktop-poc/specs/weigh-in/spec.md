# Spec Delta

## Purpose

Records what the officials collect before a flight starts: bodyweight, openers
and equipment settings, and assigns flights.

## ADDED Requirements

### Requirement: Weigh-in data

The user SHALL record per athlete: bodyweight, opening attempt per lift, squat
rack height, dip bar width, and box height and distance.

#### Scenario: Openers at weigh-in

- **WHEN** the user records openers at weigh-in
- **THEN** they are declared attempt 1 of each lift, validated against the
  rules, and count as the first declaration, not as a change

### Requirement: Out-of-class warning

The weigh-in page SHALL show at once when a bodyweight puts the athlete out of
class.

#### Scenario: Over the limit

- **WHEN** a -73 athlete is weighed at 73.4 kg with a 0.1 kg upper tolerance
- **THEN** the page marks the athlete out of class and unranked

### Requirement: Flights

The user SHALL assign each athlete to a day, a platform and a flight by hand.

#### Scenario: Move an athlete

- **WHEN** the user moves an athlete from flight A to flight B
- **THEN** the athlete appears in flight B's lifting order
