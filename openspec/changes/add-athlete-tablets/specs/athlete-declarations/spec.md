# Spec Delta

## Purpose

Lets athletes declare their next attempts on a shared tablet, under the same
rules as at the table.

## ADDED Requirements

### Requirement: Personal code

Each athlete SHALL get a personal code of 4 digits at weigh-in, unique in the
meet. The table SHALL be able to show it again or replace it. An athlete SHALL
declare only for themselves. After 5 wrong codes for an athlete, the tablet SHALL
refuse that athlete for one minute.

#### Scenario: Another athlete's name

- **WHEN** someone picks an athlete and types a wrong code
- **THEN** nothing can be declared for that athlete

#### Scenario: Forgotten code

- **WHEN** the table replaces an athlete's code
- **THEN** the new code works and the old one does not

### Requirement: Declaring on the tablet

The athlete SHALL be able to declare, change or pass their next attempt of the
current lift. The tablet SHALL propose the default load and ask for a confirmation
that shows the load in large digits.

#### Scenario: Next dip declared

- **WHEN** an athlete confirms 45 kg for their 2nd dip
- **THEN** the table and the lifting order show 45 kg

### Requirement: Same rules as the table

A load that breaks a rule SHALL be refused with that rule, in the language of the
tablet. The tablet SHALL not offer to force it and SHALL send the athlete to the
table.

#### Scenario: Jump too small

- **WHEN** an athlete declares a jump of 0.5 kg with a minimum of 1.25 kg
- **THEN** the tablet shows the minimum jump and records nothing

### Requirement: When the tablet stops accepting

The tablet SHALL refuse a declaration once the athlete's time to declare has ended
or once their attempt is current. The athlete SHALL then go to the table.

#### Scenario: Time ended

- **WHEN** the time to declare is 3 minutes and an athlete confirms a load after 4
  minutes
- **THEN** the tablet refuses it and sends the athlete to the table

### Requirement: Shared tablet

The tablet SHALL return to the list of names after each declaration and after 30
seconds without use, and SHALL show no other athlete's code.

#### Scenario: Athlete walks away

- **WHEN** an athlete types their code and leaves without declaring
- **THEN** after 30 seconds the tablet shows the list of names again
