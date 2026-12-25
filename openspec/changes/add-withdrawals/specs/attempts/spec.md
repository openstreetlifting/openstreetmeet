# Spec Delta

## ADDED Requirements

### Requirement: Passed attempts

The table SHALL be able to pass an attempt that is not judged, whether or not it
was declared. A passed attempt SHALL have no load, SHALL not be in the lifting
order and SHALL get no proposed load. Declaring it again SHALL undo the pass.
The next declaration SHALL be compared with the last attempt that was not passed.

#### Scenario: Declared attempt passed

- **WHEN** an athlete declared a 3rd squat at 180 kg and passes it
- **THEN** the 3rd squat has no load and is not in the lifting order

#### Scenario: No load proposed after a pass

- **WHEN** attempt 1 was judged good and the athlete passes attempt 2 before
  declaring it
- **THEN** no load is proposed for attempt 2

#### Scenario: Attempt after a pass

- **WHEN** attempt 1 was 40 kg, attempt 2 was declared at 50 kg then passed, and
  attempt 3 is declared at 45 kg
- **THEN** the declaration is accepted

#### Scenario: Pass undone

- **WHEN** a passed attempt is declared again
- **THEN** it is back in the lifting order

#### Scenario: Judged attempt passed

- **WHEN** the table passes an attempt already judged
- **THEN** the pass is refused

### Requirement: Withdrawal from the meet

The table SHALL be able to withdraw an athlete, with an optional reason. All
their attempts not yet judged SHALL be out of the lifting order, and new
declarations SHALL be refused. Their results SHALL stay, and a complete total
SHALL keep its place. The table SHALL be able to undo a withdrawal, which
restores the declarations made before it.

#### Scenario: Injured before the last squat

- **WHEN** an athlete with a good lift in every movement withdraws before their
  3rd squat
- **THEN** they are out of the lifting order and keep their total and place

#### Scenario: Injured before the squat

- **WHEN** an athlete withdraws before their 1st squat in a full-total meet
- **THEN** they have no total and no place

#### Scenario: Declaration after a withdrawal

- **WHEN** a load is declared for an athlete who has withdrawn
- **THEN** the declaration is refused

#### Scenario: Withdrawal undone

- **WHEN** an athlete with a squat declared at 180 kg withdraws by mistake and the
  table undoes it
- **THEN** the squat is declared at 180 kg again

### Requirement: Disqualification

The officials SHALL be able to disqualify an athlete, giving the official's name
and a reason. A disqualified athlete SHALL leave the lifting order, keep their
attempts visible, and hold no total and no place. New declarations SHALL be
refused. The officials SHALL be able to reverse it, with a name and a reason.

#### Scenario: Disqualified for conduct

- **WHEN** the leader of a class is disqualified for conduct
- **THEN** their attempts stay visible and the next athlete takes first place

#### Scenario: Disqualification without a reason

- **WHEN** an athlete is disqualified without a reason
- **THEN** the disqualification is refused

#### Scenario: Disqualification reversed

- **WHEN** the officials reverse the disqualification of an athlete who led their
  class
- **THEN** the athlete has their total and first place again
