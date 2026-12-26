# Spec Delta

## Purpose

Lets the three referees vote from their own device, while the table keeps the
last word on what is recorded.

## ADDED Requirements

### Requirement: Referee positions

A device SHALL join as left, front or right referee, with a code that works once
and the approval of the table. A position SHALL belong to one device at a time.
The table SHALL be able to give a position to another device during the meet.

#### Scenario: Position already taken

- **WHEN** a second device asks for the front position
- **THEN** the table is asked whether it replaces the first one

#### Scenario: Phone battery empty

- **WHEN** the left referee's phone dies and the table approves another one as
  left
- **THEN** the new phone votes for the current attempt

### Requirement: Voting

A referee SHALL vote white, or red with one of the reasons the rules offer for the
lift. The page SHALL show the athlete, the lift and the load. A referee SHALL be
able to change their vote until the three votes are in.

#### Scenario: Red without a reason

- **WHEN** a referee picks red and no reason
- **THEN** the vote is not sent and the page asks for the reason

#### Scenario: Wrong button

- **WHEN** a referee sends white, then red for "Kipping" before the others have
  voted
- **THEN** only the red counts

### Requirement: Votes for the current attempt only

A vote SHALL count only for the attempt that was on the referee's screen. The
laptop SHALL refuse a vote that arrives once that attempt is no longer current or
is already judged.

#### Scenario: Late vote

- **WHEN** a vote for A's attempt arrives after the table has moved to B
- **THEN** it is refused and B has no vote

### Requirement: Votes hidden until all are in

Until the three votes are in, every screen SHALL show only who has voted, never a
vote. This SHALL include the scoring table and the other referees.

#### Scenario: Two votes in

- **WHEN** two referees have voted
- **THEN** the table sees who is missing and no color

### Requirement: Confirmation by the table

Once the three votes are in, the table SHALL see them with the result given by the
voting rule. It SHALL confirm with one key, ask for a new vote, or enter a result
by hand. The attempt SHALL be judged, and the votes shown to the audience, only
once confirmed.

#### Scenario: Votes confirmed

- **WHEN** two whites and one red are in, the rule gives a good lift, and the table
  confirms
- **THEN** the attempt is a good lift, its three votes are kept and the audience
  sees them

#### Scenario: New vote

- **WHEN** the table asks for a new vote
- **THEN** the three votes are cleared and the attempt has no result

### Requirement: Judging without the devices

The table SHALL be able to enter a result by hand at any time, whatever the votes
received.

#### Scenario: Network down

- **WHEN** the network fails before the last vote
- **THEN** the table enters the result by hand and the meet continues

### Requirement: Appeal warning

The rules SHALL set for which votes an appeal is admissible, and MAY set none.
When an attempt's votes make an appeal inadmissible, the app SHALL say why and
SHALL still let the officials record it. Without votes, it SHALL not warn.

#### Scenario: Three reds

- **WHEN** an appeal is recorded for an attempt with three reds, with the FinalRep
  preset
- **THEN** the table is warned and can still record the appeal

### Requirement: Screen kept on

Before voting starts, the page SHALL ask the referee to turn off the automatic
lock of their device. After an unlock, it SHALL show the current attempt at once.

#### Scenario: Phone locked

- **WHEN** a referee unlocks their phone two attempts later
- **THEN** the page shows the attempt that is current now
