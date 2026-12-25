# Spec Delta

## Purpose

Tells the loaders which plates to put on the weight belt or the squat bar for a
declared added load, from the plates the venue actually has.

## ADDED Requirements

### Requirement: Load inventory

The meet SHALL define its plate inventory: each plate's weight in kg, its count
and its color. The meet SHALL define the squat bar and collar weight.

#### Scenario: Inventory in pounds

- **WHEN** the meet displays pounds
- **THEN** plate weights are shown in pounds and stored in kg

### Requirement: Belt loading

For muscle-up, pull and dip, the system SHALL list the plates that make up the
added load, largest plates first. It SHALL find a list whenever the inventory
can make the load.

#### Scenario: 41.25 kg on the belt

- **WHEN** the inventory holds 20, 10, 5, 2.5 and 1.25 kg plates and the added
  load is 41.25 kg
- **THEN** the list is 20, 20, 1.25

#### Scenario: Largest plate blocks the load

- **WHEN** the inventory holds one 25 kg plate and two 20 kg plates and the added
  load is 40 kg
- **THEN** the list is 20, 20

### Requirement: Squat bar loading

For the squat, the system SHALL list the plates for one side of the bar, largest
first, so that bar, collars and both sides equal the declared load.

#### Scenario: 180 kg squat

- **WHEN** bar and collars weigh 25 kg, the inventory holds 25, 20, 10, 5, 2.5
  and 1.25 kg pairs, and the load is 180 kg
- **THEN** each side holds 25, 25, 25, 2.5

### Requirement: Impossible load

When the inventory cannot make the declared load, the system SHALL say so and
show the closest lower load it can make.

#### Scenario: Missing micro plate

- **WHEN** the inventory has no 0.25 kg plate and the load is 50.25 kg
- **THEN** the system reports the load cannot be made and proposes 50 kg
