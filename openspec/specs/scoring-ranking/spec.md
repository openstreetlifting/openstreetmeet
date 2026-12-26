# scoring-ranking Specification

## Purpose

Computes each athlete's best lifts and total, and ranks athletes by weight class
and across classes, with configurable tie-breaks.

## Requirements

### Requirement: Best lift and total

The best lift SHALL be the heaviest good attempt of that lift. The total SHALL
be the sum of the best lifts of every lift in the format.

#### Scenario: Total

- **WHEN** an athlete's best lifts are 20, 60, 100 and 180 kg
- **THEN** the total is 360 kg

### Requirement: Bomb-out

An athlete with no good attempt in a lift SHALL have no total and no place, and
SHALL be able to keep lifting.

#### Scenario: Three failed dips

- **WHEN** an athlete fails all three dips
- **THEN** the athlete has no total, holds no place, and still appears in the
  squat order

### Requirement: Ranking by weight class

The system SHALL rank athletes by total, descending, within each sex, weight
class and division.

#### Scenario: Class ranking

- **WHEN** three athletes in men -73 total 433.75, 425 and 358.75 kg
- **THEN** they place 1, 2 and 3 in that order

### Requirement: Ranking across classes by formula

The system SHALL rank athletes of one sex across classes by a formula chosen in
the rules: raw total, or RIS of a given edition. RIS SHALL give the same
score as openstreetlifting.org for the same total, bodyweight, sex and edition.

#### Scenario: Raw total formula

- **WHEN** the ranking across classes uses raw total
- **THEN** athletes of all classes of one sex are ranked by total

#### Scenario: RIS ranking

- **WHEN** the ranking across classes uses RIS 2026
- **THEN** each athlete's score equals the OpenStreetLifting RIS 2026 score and
  athletes are ranked by it, descending

### Requirement: RIS applies to full-total men and women only

The system SHALL compute RIS only for a full-total meet and only for athletes of
sex M or F. Other athletes SHALL keep their class ranking and SHALL have no RIS
score.

#### Scenario: Single-lift meet

- **WHEN** the format is pull only and the rules ask for RIS
- **THEN** the rules are refused with the reason that RIS needs the full total

#### Scenario: Partial-total meet

- **WHEN** the format is pull and dip and the rules ask for RIS
- **THEN** the rules are refused with the reason that RIS needs the full total

#### Scenario: Mx athlete

- **WHEN** an Mx athlete posts a valid total in a RIS-ranked meet
- **THEN** the athlete has a class place and no RIS score

### Requirement: Tie-break

At equal total, or equal RIS score in a RIS ranking, the system SHALL separate
athletes by the rules' ranking tie-break criteria, applied in the order the
rules list them. The criteria SHALL be chosen from: bodyweight (lighter first)
and first to reach the total. Athletes still tied SHALL share the place.

#### Scenario: Lighter wins

- **WHEN** the criteria are bodyweight then first to reach the total, A and B
  both total 400 kg, and A weighs 72.4 kg and B 72.9 kg
- **THEN** A places above B

#### Scenario: Shared place

- **WHEN** the criteria list is empty and A and B both total 400 kg
- **THEN** A and B share the place

### Requirement: First to reach the total

The first-to-reach-the-total criterion SHALL compare the position, in its
platform's log, of the original judgment of the good attempt that last raised
each athlete's total; a later correction of that judgment SHALL not move it.
Athletes on different platforms SHALL tie on this criterion.

#### Scenario: First to reach the total

- **WHEN** the criteria are bodyweight then first to reach the total, A and B
  total 400 kg at 72.4 kg on the same platform, and A's last good attempt was
  judged before B's
- **THEN** A places above B

#### Scenario: Correction keeps the original moment

- **WHEN** A's last good attempt was judged before B's, and later corrected
  without changing its result
- **THEN** A is still first to reach the total

#### Scenario: Different platforms

- **WHEN** the criteria are first to reach the total only, and A and B total
  400 kg on different platforms
- **THEN** A and B share the place

### Requirement: Unranked athletes

Out-of-class athletes, guests and athletes without a bodyweight SHALL appear in
results with their lifts and total and SHALL hold no place in any ranking. An
athlete without a bodyweight SHALL have no RIS score. Entering their bodyweight
later SHALL rank them like any other athlete.

#### Scenario: Guest with best total

- **WHEN** a guest has the best total of the class
- **THEN** the first place goes to the best ranked non-guest

#### Scenario: Athlete not weighed

- **WHEN** an athlete without a bodyweight has the best total of the class
- **THEN** their total is shown, they hold no place in their class or across
  classes and have no RIS score, and first place goes to the best ranked weighed
  athlete

#### Scenario: Bodyweight entered late

- **WHEN** an athlete without a bodyweight has the best total of the class and
  is then weighed within their class
- **THEN** they take first place
