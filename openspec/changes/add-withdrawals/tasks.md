# Tasks

Work each slice test-first, as in `add-core-domain`: write one failing
integration test per scenario in `crates/osm_domain/tests/attempts.rs`, then the
code. Before checking a task off, run `cargo nextest run --workspace` and
`cargo clippy --workspace --all-targets -- -D warnings`.

## 1. Passed attempts

- [ ] 1.1 Pass an attempt and undo it by declaring again, through the lifting
      order, the proposed load and the declaration checks; verify the tests for
      Declared attempt passed, No load proposed after a pass, Attempt after a
      pass, Pass undone and Judged attempt passed

## 2. Withdrawal

- [ ] 2.1 Withdraw an athlete and undo it, through the lifting order and the
      declaration checks; verify the tests for Injured before the last squat,
      Injured before the squat, Declaration after a withdrawal and Withdrawal
      undone

## 3. Disqualification

- [ ] 3.1 Disqualify an athlete and reverse it, through the lifting order, total
      and class ranking; verify the tests for Disqualified for conduct,
      Disqualification without a reason and Disqualification reversed, plus a
      unit test that undoing a withdrawal keeps a disqualification

## Workflow follow-up

- Archive after `add-core-domain`, which creates the `attempts` capability.
