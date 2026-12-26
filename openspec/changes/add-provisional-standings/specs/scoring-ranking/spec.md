# Spec Delta

## ADDED Requirements

### Requirement: Provisional standings

During the meet, the system SHALL rank athletes within each sex, weight class and
division by the sum of their best good lifts so far, with the ranking tie-break
criteria. An athlete with no good lift yet SHALL hold no provisional place. Once
every attempt is judged, passed or withdrawn, the provisional places SHALL equal
the final places.

#### Scenario: After the pulls

- **WHEN** A has best lifts of 20 and 60 kg, B of 25 and 50 kg, and the dips have
  not started
- **THEN** A is provisionally first with 80 kg and B second with 75 kg

#### Scenario: Meet finished

- **WHEN** every attempt of a class is judged
- **THEN** its provisional places equal its final places

### Requirement: Athletes left out of provisional standings

An athlete who can no longer reach a total, or who can hold no final place, SHALL
hold no provisional place.

#### Scenario: Bomb-out in the dip

- **WHEN** the leader fails all three dips
- **THEN** they lose their provisional place and the next athlete leads

#### Scenario: Withdrawn before the squat

- **WHEN** the leader withdraws before their 1st squat in a full-total meet
- **THEN** they lose their provisional place

#### Scenario: Guest in the lead

- **WHEN** a guest has the highest sum so far
- **THEN** the first provisional place goes to the best ranked non-guest

### Requirement: Projected total

The system SHALL give a projected total: the best good lift of each lift or, for
a lift without a good attempt, the last declared load. There SHALL be none when a
lift has neither, or when the athlete can no longer reach a total. It SHALL give
no place.

#### Scenario: Openers declared

- **WHEN** an athlete has a best muscle-up of 20 kg and declared openers of 60 kg
  in the pull, 80 kg in the dip and 150 kg in the squat
- **THEN** their projected total is 310 kg

#### Scenario: Squat not declared

- **WHEN** an athlete has not declared a squat and has no good squat
- **THEN** they have no projected total
