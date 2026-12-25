---
name: orx-grill
description: "Agree on a research brief with the user before spending compute. Use at the start of a research goal, when a launch says the brief is missing or unconfirmed, or when the goal changes."
---

Read `orx brief show <projectId>` and `orx idea list <projectId>` first, and ask only
about what is missing, vague or at odds with the repository.

## 1. Ask

Ask three to six questions a round, each with the answer you recommend from the
code and data, until these are settled:

- the goal, and the one validation metric and direction that measure it
- guards: what must not get worse, as bounds on other metrics
- what runs may change, and what they may not (evaluation code, split dates, the
  out-of-sample window)
- the budget in runs and days, and the stop rule
- data sources, and where the user wants to start (these become the first ideas)

Leave the noise floor at 0 unless the user names a gain too small to matter.
Replicates handle seed noise.

## 2. Look for leakage

- Each feature uses only data known at its timestamp, including labels,
  normalization and resampling.
- Training, validation and out-of-sample periods don't overlap through rolling
  windows; purge or embargo where labels span time.
- The universe keeps delisted and dropped names.
- The baseline and candidates share the split and evaluation code.

File each problem with `orx idea add <projectId> "<problem>" --kind eval-blocker`.
Launches wait until it is closed. Fix a leak in the baseline before scoring it: a
leaky score would stay the best.

## 3. Check on the compute host

Use probe runs, which don't count as results: `VLR_PROBE=1 orx exp run <expId>`.

- The data exists with the expected dates and coverage.
- The baseline runs end to end three times and prints `ORX_METRIC` lines from the
  evaluation code you will lock. Those runs score the baseline; don't repeat them.

## 4. Propose and confirm

Add three to eight ideas, at least one unlike the others, each with a hypothesis, a
forecast with an 80% interval, a cost and a kill test (`orx idea add --help`). Show
the user the brief and ideas together. In plan mode, that is the plan you submit.

```sh
orx metric primary <projectId> <key> --maximize
orx brief set <projectId> --objective "..." --may-change "..." --must-not-change "..." \
  --lock <evaluation file> --budget-runs 20 --budget-days 14 --stop-rule "..."
```

Run `orx brief confirm <projectId>` only after the user agrees to what you showed.
Changing the brief later reopens it.
