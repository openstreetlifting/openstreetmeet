# competition-rules Specification

## Purpose

Holds the rules of one competition as editable data, optionally filled from a
preset, so the same software runs any federation's or a local meet's rules
without a code change.

## Requirements

### Requirement: Rules are stored per competition

The system SHALL store the complete rules of a competition with that
competition. No rule value SHALL be read from anywhere else when validating
attempts, ordering lifters or ranking.

#### Scenario: Two meets with different rules

- **WHEN** one meet allows 2 attempts per lift and another allows 3
- **THEN** each meet validates and orders attempts with its own attempt count

### Requirement: Rules contents

The rules SHALL contain: the format, the attempts per lift, per-lift minimum
opener, minimum jump and record micro-jumps, whether the load may go down
between an athlete's attempts and within a round, the declaration change limits,
the weigh-in upper tolerance and optional lower tolerance, the weight classes,
the divisions and their age ranges, the appeals per athlete, the ranking
formula, the lifting-order tie-break criteria, the ranking tie-break criteria
and, per lift, the reasons offered for a no lift.

#### Scenario: Per-lift values

- **WHEN** the rules set a minimum jump of 1.25 kg for the dip and 2.5 kg for
  the squat
- **THEN** a dip attempt is checked against 1.25 kg and a squat attempt against
  2.5 kg

#### Scenario: Edited no lift reasons

- **WHEN** a dip was judged "no lift" with reason "Depth" and the organizer then
  renames that reason to "Shoulder depth"
- **THEN** the table offers "Shoulder depth" and the judged dip still reads
  "Depth"

### Requirement: Competition format

The rules SHALL define one format per meet: one or more of muscle-up, pull, dip
and squat, each at most once. The contested lifts SHALL always be lifted in that
order. The full total is the format with all four lifts.

#### Scenario: Full total

- **WHEN** the format is full total
- **THEN** every athlete lifts muscle-up, pull, dip and squat in that order

#### Scenario: Single-lift meet

- **WHEN** the format is a single lift, pull
- **THEN** every athlete lifts only the pull and the total equals the best pull

#### Scenario: Pull and dip meet

- **WHEN** the format is pull and dip
- **THEN** every athlete lifts pull then dip and the total is the sum of the best
  pull and the best dip

#### Scenario: Format without lifts

- **WHEN** the organizer selects no lift
- **THEN** the format is refused

### Requirement: Presets are named rule sets

A preset SHALL be a name, an optional reference to the rulebook it follows, and
a complete set of rule values. Applying a preset SHALL only copy its values into
the competition's rules. No validation, ordering or ranking SHALL depend on
which preset was applied, or whether one was.

#### Scenario: Preset and hand-entered rules behave the same

- **WHEN** one meet applies a preset and another has the same rule values
  entered by hand
- **THEN** both meets validate, order and rank attempts identically

### Requirement: Shipped presets

The system SHALL ship the FinalRep 2027.1 and FNSL March 2026 presets, and SHALL
use the FinalRep 2027.1 preset for a new competition.

#### Scenario: New meet

- **WHEN** the organizer creates a competition without choosing a preset
- **THEN** its rules equal the FinalRep 2027.1 preset

### Requirement: FinalRep 2027.1 preset values

The FinalRep 2027.1 preset SHALL hold: 3 attempts (FR §1e); minimum load
1.25 kg for muscle-up, pull and dip (FR §1o); minimum jump 1.25 kg upper body
and 2.5 kg squat (FR §1p); record micro-jumps (FR §1r); at most 2 changes on
the 3rd squat (FR §5f); no load decrease within a round (FR §5b); 0.1 kg upper
weigh-in tolerance (FR §2h) and a 0 kg lower tolerance (FR §2j); the classes of
FR §2k; one division with no age range; 1 appeal per athlete (FR §4.1e);
ranking ties broken by bodyweight then first to reach the total (FR §1h-i).

#### Scenario: Apply FinalRep preset

- **WHEN** the organizer applies the FinalRep 2027.1 preset
- **THEN** the squat minimum jump is 2.5 kg, the 3rd squat can be changed at
  most twice, and an athlete in -73 weighing 66 kg is out of class

### Requirement: FNSL March 2026 preset values

The FNSL March 2026 preset SHALL hold: 3 attempts (§9.1); minimum load 0 kg
muscle-up, 1.25 kg pull and dip, 25 kg squat (§9.3); the minimum jumps and
record micro-jumps of §9.4; no load decrease (§9.3); no change limit; 0.1 kg
upper and lower tolerance (§6); Open (18 to 35) and Master (35 and up)
divisions (§5.1b); 1 appeal per athlete (§10.4); ranking ties broken by
bodyweight then first to reach the total (§7).

#### Scenario: Apply FNSL preset

- **WHEN** the organizer applies the FNSL preset
- **THEN** the squat minimum opener is 25 kg and the divisions are Open (18 to
  35) and Master (35 and up)

### Requirement: Preset choices beyond the rulebooks

Where neither rulebook decides, both presets SHALL break lifting-order ties by
the order of the previous attempt, then by bodyweight, then by name. Both SHALL
rank athletes across classes by RIS 2026. The FinalRep preset SHALL not allow a
load decrease between an athlete's attempts, and the FNSL preset SHALL not allow
one within a round; these are choices of the presets, not rules of the
rulebooks.

#### Scenario: Choices beyond the rulebooks

- **WHEN** the organizer applies either preset
- **THEN** lifting-order ties use the previous order, then bodyweight, then the
  name, athletes rank across classes by RIS 2026, and a load decrease is
  refused both between an athlete's attempts and within a round

### Requirement: Preset no lift reasons

Both presets SHALL offer these reasons for a no lift, drawn from FR §6 and FNSL
§11:

- every lift: failed attempt, signal, downward motion, time limit, forbidden
  equipment;
- muscle-up: lockout, kipping, loss of control, scapula movement, false grip,
  bent arms, chicken wing;
- pull: kipping, scapula movement;
- dip: lockout, kipping, loss of control, shoulder depth, hip depth;
- squat: lockout, depth, foot movement, spotter contact, arm support, pause in
  the descent, dropped barbell.

#### Scenario: Preset reasons for the dip

- **WHEN** the organizer applies either preset
- **THEN** the dip offers "shoulder depth" and does not offer "chicken wing"

### Requirement: Rules stay editable

Every rule value SHALL be editable after a preset is applied. Applying a preset
SHALL overwrite all rule values.

#### Scenario: Edit after preset

- **WHEN** the organizer applies FinalRep and sets attempts per lift to 2
- **THEN** the rules keep FinalRep values except 2 attempts per lift

### Requirement: Rule changes after the start are logged

Once any attempt is judged, a rule change SHALL require an official's name and a
reason, and SHALL be recorded in the event log with them and the time. Lifting
order and rankings SHALL use the new rules at once. Declarations accepted before
the change SHALL stay valid; only later declarations are checked against the new
values.

#### Scenario: Change without reason

- **WHEN** an attempt has been judged and the organizer changes the minimum jump
  without a reason
- **THEN** the change is refused

#### Scenario: Change with reason

- **WHEN** an attempt has been judged and the organizer changes the minimum jump
  with a reason
- **THEN** the event log holds the change and its reason, and later attempts use
  the new value

#### Scenario: Accepted declaration stands

- **WHEN** a 2nd dip was declared with a 1.25 kg jump and the minimum jump is
  then raised to 2.5 kg with a reason
- **THEN** the 2nd dip stays declared and a later 3rd dip declaration is checked
  against 2.5 kg
