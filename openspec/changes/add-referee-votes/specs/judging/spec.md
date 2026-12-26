# Spec Delta

## Purpose

Works out the result of an attempt from the votes of the three referees, with
the voting rule of the meet.

## ADDED Requirements

### Requirement: Referee votes

A judgment SHALL be able to hold the votes of the three referees. Each vote
SHALL be white (valid) or red (invalid), and a red SHALL hold its reason.

#### Scenario: Votes kept with the result

- **WHEN** two referees give a white and one gives a red for "Kipping"
- **THEN** the judgment holds the three votes and the reason of the red

### Requirement: Configurable voting rule

The rules SHALL set how many reds give a no lift. A no lift reason of a lift MAY
hold its own number. Reds for a reason with its own number SHALL count only
toward that reason. All other reds SHALL count together, whatever their reason.
The attempt SHALL be a no lift when either count reaches its number, and a good
lift otherwise.

#### Scenario: One red is enough

- **WHEN** one red gives a no lift and one referee gives a red for "Kipping"
- **THEN** the attempt is a no lift

#### Scenario: Reason that needs two reds

- **WHEN** one red gives a no lift, "Shoulder depth" in the dip needs two, and
  one referee gives a red for "Shoulder depth"
- **THEN** the dip is a good lift

#### Scenario: Two reds for different reasons

- **WHEN** two reds give a no lift, and one referee gives a red for "Kipping" and
  another for "Lockout"
- **THEN** the attempt is a no lift

#### Scenario: Reason that needs one red

- **WHEN** two reds give a no lift, "Chicken wing" in the muscle-up needs one,
  and one referee gives a red for "Chicken wing"
- **THEN** the muscle-up is a no lift

#### Scenario: Reason renamed

- **WHEN** "Chicken wing" needs one red and the organizer renames it to "Uneven
  elbows"
- **THEN** one red for "Uneven elbows" is a no lift

### Requirement: Result without votes

The table SHALL be able to enter a result without votes, so that a referee
device that stops working never blocks the meet.

#### Scenario: Referee device disconnected

- **WHEN** a referee's vote does not arrive and the table enters good lift
- **THEN** the attempt is a good lift and its judgment holds no votes

### Requirement: Voting rules of the presets

The FinalRep 2027.1 preset SHALL need one red for a no lift, and two for
shoulder depth in the dip, and for lockout and depth in the squat (FR §4.2b-c).
The FNSL March 2026 preset SHALL need two reds for a no lift, and one for the
chicken wing in the muscle-up, the chin height in the pull, and missed commands
in every lift (FNSL §10.1). It SHALL offer "Chin height" as a no lift reason for
the pull.

#### Scenario: Same votes, different federations

- **WHEN** one of the three referees gives a red for "Kipping"
- **THEN** the attempt is a no lift with the FinalRep preset and a good lift with
  the FNSL preset

#### Scenario: Chin below the bar

- **WHEN** one of the three referees gives a red for "Chin height" in the pull,
  with the FNSL preset
- **THEN** the pull is a no lift
