# attempts Specification

## Purpose

Records every declaration, judgment and correction of an attempt as an event,
and refuses attempts that break the competition rules unless the head judge
overrides.

## Requirements

### Requirement: Event log is the source of truth

The system SHALL record attempts as an append-only log of events: declared,
declaration forced, load corrected, judged, judgment corrected, retake granted,
appeal, jury override, and rule change. Each event SHALL carry an id, a
timestamp and the platform. The state of every attempt SHALL be computed from the log; no event
SHALL be edited or deleted.

#### Scenario: Undo a judgment

- **WHEN** a "good lift" was entered by mistake and the table corrects it to "no
  lift"
- **THEN** the log holds both events and the attempt reads "no lift"

#### Scenario: Mistyped load

- **WHEN** the table typed 190 kg for a 3rd squat declared at 180 kg and
  corrects the load to 180 kg
- **THEN** the log holds both events and the 3rd squat reads 180 kg

### Requirement: Declared load is optional added load

An attempt's load SHALL be the added load in kg, or absent when not declared. A
declared load of 0 kg SHALL be a valid bodyweight attempt.

#### Scenario: Bodyweight muscle-up

- **WHEN** an athlete declares 0 kg for a muscle-up and it is judged good
- **THEN** their best muscle-up is 0 kg and counts toward the total

#### Scenario: Undeclared attempt

- **WHEN** an athlete has not declared their 2nd pull
- **THEN** the 2nd pull has no load and is not in the lifting order

### Requirement: Judging result

A judged attempt SHALL be "good lift" or "no lift". A "no lift" MAY carry a
reason: one offered by the rules for that lift, or any other text the table
types. The log SHALL hold the text of the reason.

#### Scenario: No lift with reason

- **WHEN** the table judges a dip "no lift" with reason "shoulder depth"
- **THEN** the attempt is a no lift and keeps the reason

### Requirement: Declarations are validated against the rules

The system SHALL refuse a declaration, with the rule it breaks, when it is
beyond the attempts per lift, for an attempt already judged, below the minimum
opener, below the previous attempt when decreases are not allowed, or a jump
smaller than the minimum jump without a record flag. When the previous attempt was skipped, the load SHALL be
compared with the last one declared before it. Repeating the previous load SHALL
be accepted, whether it was a good lift or a no lift. Validation SHALL
run when the declaration is made, against the rules in force at that moment; a
declaration once accepted SHALL stay valid.

#### Scenario: Jump too small

- **WHEN** the dip minimum jump is 1.25 kg, attempt 1 was 40 kg, and attempt 2
  is declared at 40.5 kg without a record flag
- **THEN** the declaration is refused with the reason "minimum jump 1.25 kg"

#### Scenario: Attempt already judged

- **WHEN** the 1st dip was judged at 40 kg and is declared again at 45 kg
- **THEN** the declaration is refused

#### Scenario: Opener too light

- **WHEN** the dip minimum opener is 1.25 kg and attempt 1 is declared at 0 kg
- **THEN** the declaration is refused

#### Scenario: Same load again

- **WHEN** attempt 1 was 40 kg and attempt 2 is declared at 40 kg
- **THEN** the declaration is accepted

#### Scenario: Load going down

- **WHEN** decreases are not allowed and attempt 2 is declared below attempt 1
- **THEN** the declaration is refused

### Requirement: Load within a round

The rules SHALL set whether the load may go down within a round. When it may
not, the system SHALL refuse a declaration below the heaviest load already
judged in the same round, for the same flight and lift.

#### Scenario: Load below the round

- **WHEN** the load may not go down within a round, 180 kg was judged in round 3
  of the squat, and another athlete of the flight changes their 3rd squat from
  185 kg to 175 kg
- **THEN** the declaration is refused

#### Scenario: Round of another flight

- **WHEN** 180 kg was judged in round 3 of the squat in flight B, and an athlete
  of flight A declares 175 kg for their 3rd squat
- **THEN** the declaration is accepted

### Requirement: Head judge override

The head judge SHALL be able to force a refused declaration. The override SHALL
record the official's name, as free text, and a reason; both SHALL be required.
A declaration for an attempt already judged, or beyond the attempts per lift,
SHALL not be forced.

#### Scenario: Forced declaration

- **WHEN** a declaration is refused and the head judge forces it with their name
  and a reason
- **THEN** the attempt is declared and the log holds the override with the name
  and the reason

#### Scenario: Override without a name

- **WHEN** the head judge forces a refused declaration with a reason but no name
- **THEN** the override is refused

#### Scenario: Judged attempt forced

- **WHEN** a declaration is refused because its attempt is already judged
- **THEN** the head judge cannot force it

### Requirement: Record attempts allow micro-jumps

A declaration MAY carry a record flag. A flagged declaration SHALL accept a jump
equal to one of the rules' record micro-jumps.

#### Scenario: Record micro-jump

- **WHEN** record micro-jumps for the pull are 0.25, 0.5, 0.75 and 1.0 kg,
  attempt 2 was 50 kg, and attempt 3 is declared at 50.5 kg with the record flag
- **THEN** the declaration is accepted

### Requirement: Identical record attempts

When two athletes of the same platform, sex, weight class and division declare a
record attempt at the same load in a lift and the first is judged good, the
system SHALL raise the second athlete's declaration by the lift's minimum jump.
The raise SHALL be computed from the log, not recorded as
an event: if the first athlete's judgment is later corrected to "no lift", the
second declaration SHALL return to its declared load. The raise SHALL not count
as a change of the second declaration. Once the second attempt is judged, it
SHALL keep the load it was lifted at.

#### Scenario: Second record attempt bumped

- **WHEN** the pull minimum jump is 1.25 kg, athletes A and B both declare 60 kg
  record pulls, and A's is judged good
- **THEN** B's declaration becomes 61.25 kg

#### Scenario: Bump undone by a correction

- **WHEN** B's record pull was raised to 61.25 kg after A's good lift and A's
  judgment is corrected to "no lift"
- **THEN** B's declaration reads 60 kg again

#### Scenario: Bump kept once lifted

- **WHEN** B's record pull was raised to 61.25 kg and judged, and A's judgment is
  then corrected to "no lift"
- **THEN** B's attempt still reads 61.25 kg

#### Scenario: Record of another category

- **WHEN** A and B both declare 60 kg record pulls in different weight classes,
  and A's is judged good
- **THEN** B's declaration stays at 60 kg

### Requirement: Default next attempt

The system SHALL propose a next attempt when none is declared: the previous load
plus the minimum jump after a good lift, or the same load after a no lift. When
the previous attempt was skipped, the last one declared before it SHALL be used.

#### Scenario: After a no lift

- **WHEN** attempt 1 at 30 kg is judged no lift and attempt 2 is not declared
- **THEN** the proposed attempt 2 is 30 kg

#### Scenario: After a good lift

- **WHEN** the dip minimum jump is 1.25 kg, attempt 1 at 30 kg is judged good and
  attempt 2 is not declared
- **THEN** the proposed attempt 2 is 31.25 kg

### Requirement: Declaration change limit

The rules MAY limit how many times a given attempt can be changed after its
first declaration. The first explicit declaration of an attempt SHALL not count
as a change, including an opener declared at weigh-in. A proposed attempt, a
record raise, a load correction by the table, and a re-declaration after a
reversed judgment SHALL not count as changes. Every later explicit declaration
SHALL count. The system SHALL refuse a change beyond the limit.

#### Scenario: Third squat changed three times

- **WHEN** the limit for the 3rd squat is 2 and the athlete already changed it
  twice
- **THEN** a third change is refused

#### Scenario: Proposed attempt confirmed

- **WHEN** the limit for the 3rd squat is 2, the system proposed a 3rd squat,
  and the athlete declares a load for it
- **THEN** that declaration is the first one and the athlete can still change it
  twice

### Requirement: Jury-granted retake

The head judge or jury SHALL be able to grant a retake of a judged attempt after
an organizer error, giving the official's name and a reason. The retake SHALL
replace that attempt's result and count toward the total. The attempt SHALL keep
its load and the changes already used.

#### Scenario: Loading error

- **WHEN** attempt 2 failed after a loading error and the jury grants a retake
  that is judged good
- **THEN** attempt 2 reads good lift and counts toward the total

#### Scenario: Retake waiting to be lifted

- **WHEN** the jury grants a retake of attempt 2 at 45 kg
- **THEN** attempt 2 has no result and is still declared at 45 kg

### Requirement: Appeals

The rules SHALL set how many appeals each athlete has for the meet. An athlete
SHALL be able to appeal only a no lift on one of their own attempts. An appeal
SHALL use one of the athlete's appeals; when the jury reverses the judgment, the
appeal SHALL be given back. The system SHALL refuse an appeal from an athlete
with none left. The officials SHALL decide whether an appeal is admissible
(referee votes, deadline); the system SHALL not check it and keeps the appeal's
timestamp.

#### Scenario: Successful appeal

- **WHEN** an athlete with one appeal challenges a no lift and the jury rules it
  good
- **THEN** the attempt reads good lift and the athlete still has one appeal

#### Scenario: Lost appeal

- **WHEN** an athlete with one appeal challenges a no lift and the jury keeps
  it
- **THEN** the attempt reads no lift and the athlete has no appeal left

#### Scenario: No appeal left

- **WHEN** an athlete with no appeal left challenges a judgment
- **THEN** the appeal is refused

#### Scenario: Appeal of a good lift

- **WHEN** an athlete challenges an attempt judged good or not judged yet
- **THEN** the appeal is refused

### Requirement: Jury override

The jury SHALL be able to change a judgment on its own, in either direction,
giving the official's name and a reason. It SHALL be recorded as a jury override
event and SHALL not use any of the athlete's appeals.

#### Scenario: Jury reverses on its own

- **WHEN** the jury reverses a no lift to good lift without an appeal
- **THEN** the attempt reads good lift and the athlete's appeals are unchanged

### Requirement: Declaration after a reversed judgment

When an appeal or jury override changes the judgment of an attempt, the
declaration already accepted for the next attempt SHALL stay valid. The system
SHALL flag it so the table can re-declare it at the athlete's request. The flag
SHALL clear once the attempt is declared again or judged.

#### Scenario: Next attempt kept after a won appeal

- **WHEN** attempt 1 at 40 kg was judged no lift, attempt 2 was declared at
  40 kg, and an appeal turns attempt 1 into a good lift
- **THEN** attempt 2 stays declared at 40 kg and is flagged for review
