# Spec Delta

## Purpose

Lets volunteers use the app in their language and preferred unit, with the same
translations as openstreetlifting.org.

## ADDED Requirements

### Requirement: Languages

Every user-facing string SHALL be translatable. The app SHALL ship English,
French, German, Italian and Polish, and SHALL let the user switch language at
any time.

#### Scenario: Switch to French

- **WHEN** the user picks French
- **THEN** every screen, including rule refusal messages, shows in French

### Requirement: Display unit

The meet SHALL display loads in kg or lb. Loads, plates and rule values SHALL
be entered and stored in kg; the lb setting SHALL only change what is shown.

#### Scenario: Pounds display

- **WHEN** the meet displays lb and a 100 kg squat is declared
- **THEN** the screen shows 220.5 lb and the file stores 100 kg
