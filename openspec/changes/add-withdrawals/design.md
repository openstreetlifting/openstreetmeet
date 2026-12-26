# Design

## Context

`AttemptTable` maps each attempt to its state and is folded from the event log.
It holds nothing about the athlete as a whole. The lifting order and rankings
read only this table, the entries and the rules, and the declaration checks run
before an event is recorded. See `proposal.md` for the motivation.

## Goals / Non-Goals

**Goals:**

- Withdrawal and disqualification can be undone without losing a declaration.
- The signatures of `lifting_order`, `class_places` and `validate_declaration`
  stay the same.

**Non-Goals:**

- Changing record attempts already raised by the lift of an athlete who is
  disqualified later.

## Decisions

**A pass belongs to the attempt.** An `AttemptPassed { attempt }` event clears
the load and sets `passed` on `Attempt`; the next declaration clears `passed`.
Without the flag, a passed attempt would look undeclared and get a proposed
load. `previous_attempt` already skips attempts without a load, so it needs no
change. Alternative: a judgment `Passed`; rejected, nobody judged the attempt
and every match on judgments would have to exclude it.

**Withdrawal and disqualification belong to the athlete.** `AttemptTable` gains
a map from `EntryId` to a status holding two independent values: withdrawn, and
disqualified. An athlete can withdraw and then be disqualified, and reversing one
must not clear the other. Alternative: a field on `Entry`; rejected, entries are
not in the log, so the change would leave no history.

**Declarations are hidden, not deleted.** The fold keeps the loads of an athlete
who is out. The lifting order leaves the athlete out, so undoing the event
restores their loads with no other work. Alternative: pass every remaining
attempt; rejected, undoing would lose the loads.

**Events.** `Withdrawn { entry, reason: Option<String> }`,
`WithdrawalUndone { entry }`, `Disqualified { entry, decision: Override }` and
`DisqualificationReversed { entry, decision: Override }`. `Override` already
requires a name and a reason.

**`total` returns `None` for a disqualified athlete.** Rankings use it, so they
need no check of their own. `best_lift` still returns the lifts for display.

**Refusals.** `validate_declaration` gains `RuleViolation::AthleteOut`, which the
head judge cannot force: the withdrawal or disqualification must be undone
first. A new `validate_pass` refuses a judged attempt.

**Declaring after a pass counts as a change.** `attempts` counts every explicit
declaration after the first one. The pass itself does not count.

## Risks / Trade-offs

- [A 3rd squat is passed by mistake when the athlete has no change left] → The
  head judge can force the declaration, with a name and a reason.
- [An athlete is withdrawn on one platform's laptop and restored on another's] →
  Events replay by platform, so the result may be wrong. This is the merge
  question already open in `add-desktop-poc`, task 2.4.
