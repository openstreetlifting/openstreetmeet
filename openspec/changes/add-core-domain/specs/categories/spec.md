# Spec Delta

## Purpose

Defines the groups athletes compete in (sex, weight class, division) and what
an entry holds, and checks after weigh-in that each athlete belongs to the
class they entered.

## ADDED Requirements

### Requirement: Entry

An entry SHALL hold the athlete's name, sex, date of birth, division, weight
class and guest flag, and once known their bodyweight and the day, platform and
flight they lift in.

#### Scenario: Entry placed in a flight

- **WHEN** an entry is assigned day 1, platform 2 and flight B
- **THEN** it appears in the lifting order of day 1, platform 2, flight B

### Requirement: Organizer-defined classes and divisions

The organizer SHALL define the weight classes per sex and a list of divisions.
Each athlete SHALL be assigned one sex, one division and one weight class chosen
from those definitions.

#### Scenario: Unknown class

- **WHEN** an athlete is assigned a weight class the meet does not define for
  their sex
- **THEN** the assignment is refused

#### Scenario: Unknown division

- **WHEN** an athlete is assigned a division the meet does not define
- **THEN** the assignment is refused

### Requirement: Weight class bounds

A weight class SHALL have an upper limit, except the open top class ("+x kg"),
which has only a lower limit. The lower limit of a class SHALL be the upper
limit of the class below it. The organizer SHALL enter the limits between the
classes of a sex; the system SHALL add the open class above the highest one.

#### Scenario: Class limits

- **WHEN** the men's classes are -66, -73, -80, -87, -94, -101 and +101
- **THEN** -73 covers bodyweights above 66 kg up to 73 kg

### Requirement: Bodyweight check at weigh-in

After weigh-in, the system SHALL mark an athlete as out of class when their
bodyweight exceeds the class upper limit plus the rules' upper tolerance. When
the rules set a lower tolerance, a bodyweight at or below the class lower limit
minus that tolerance SHALL also mark the athlete out of class. Without a lower
tolerance, the lower limit SHALL not be checked.

#### Scenario: Within tolerance

- **WHEN** the upper tolerance is 0.1 kg and an athlete in -73 weighs 73.1 kg
- **THEN** the athlete is in class

#### Scenario: Over the limit

- **WHEN** the upper tolerance is 0.1 kg and an athlete in -73 weighs 73.2 kg
- **THEN** the athlete is out of class

#### Scenario: Under the class with a lower tolerance

- **WHEN** the lower tolerance is 0.1 kg and an athlete in -73 weighs 65.9 kg
- **THEN** the athlete is out of class

#### Scenario: Within the lower tolerance

- **WHEN** the lower tolerance is 0.1 kg and an athlete in -73 weighs 66 kg
- **THEN** the athlete is in class

#### Scenario: Lower limit without tolerance

- **WHEN** the lower tolerance is 0 kg and an athlete in -73 weighs 66 kg
- **THEN** the athlete is out of class

#### Scenario: Lower bound not checked

- **WHEN** the rules set no lower tolerance and an athlete in -73 weighs 60 kg
- **THEN** the athlete is in class

### Requirement: Out of class athletes compete unranked

An athlete marked out of class SHALL keep lifting and SHALL be excluded from
every ranking.

#### Scenario: Ranking after weigh-in failure

- **WHEN** an out-of-class athlete posts the highest total in their class
- **THEN** their total is shown and they hold no place

### Requirement: Divisions with an optional age range

A division SHALL have a name and MAY have an age range. An age range SHALL
include its lower bound and exclude its upper bound; an open range has no
upper bound. The rules SHALL set how age is computed: from the date of birth on
the meet date, or as the meet year minus the birth year. The system SHALL
refuse to assign an athlete to a division whose age range does not contain
their age.

#### Scenario: Age at a shared bound

- **WHEN** the divisions are Elite Open (18 to 35) and Elite Master (35 and up),
  age is computed on the meet date, and an athlete turns 35 before the meet
- **THEN** the athlete can enter Elite Master and is refused in Elite Open

#### Scenario: Age by birth year

- **WHEN** age is computed by birth year, the meet is on 2027-03-01, and an
  athlete was born on 1992-12-31
- **THEN** the athlete's age is 35

### Requirement: Guest athletes

An athlete SHALL be markable as a guest. A guest SHALL lift and SHALL be
excluded from rankings.

#### Scenario: Foreign athlete at a national meet

- **WHEN** a guest posts a valid total
- **THEN** their total is shown and they hold no place
