---
name: orx-improve
description: "Improve a metric over several experiments: report ORX_METRIC lines, queue ideas, run them, keep what held up, record findings. Use when run code reports scores, when choosing the next experiment, or when asked what has been tried."
---

Each chat runs one optimization: a brief, a primary metric, an idea queue and a
budget. The loop needs a brief the user has confirmed (`orx-grill`). Every
command below has `--help`; refusals say what to fix.

## Report metrics

Print one flushed line per measurement, from rank 0:

```text
ORX_METRIC {"step": 1200, "val_ic": 0.031, "train_loss": 0.42}
```

A run's score on a metric key is the last value printed for it, so report the
restored best checkpoint last. Each run draws its own seed and prints it. An
experiment's score is the mean over its finished runs. In Python, use
`orx skill improve/assets/orx_metrics.py > orx_metrics.py`.

## One round

1. `orx idea next <projectId>` picks the idea and says why. If you disagree,
   change its priority or blockers and say so.
2. Update its forecast before the run, never after: the expected change in the
   primary metric, with an 80% interval. Take the corrected reading `next` prints.
3. Create the experiment as a child of the best one (`orx metric best`), then
   `orx idea start <ideaId> <expId>` and launch. If the idea is expensive, run its
   kill test first: a run under one GPU-hour whose failure ends the idea.
4. End your turn. orx wakes this chat when the run finishes, stalls or diverges.
5. `orx idea done <ideaId> --evidence "<runs and numbers>"` measures the change
   from the parent and keeps or refutes the idea. Close every idea you start.
6. A new best queues a replicate. Rerun the same experiment, start and close the
   replicate on it, and build only on a best whose replicate held.
7. Record what the result taught, kept or refuted, as one testable claim:
   `orx finding add`, then `orx finding evidence --supports` or `--refutes`.
   Check `orx finding list` before proposing ideas.

Problems go in the same queue and come first: `orx idea add --kind eval-blocker` when
the evaluation is in doubt, `infra-blocker` when the pipeline is broken, `halt` when
only the user can decide.

Report a round in two or three lines: the change tested, its forecast and
measured change, kept or refuted, and the best score against the baseline's.

## Rules orx can't check

- Select on validation. Use the out-of-sample split only at milestones, and say so.
- Guard any other metric that matters: `orx metric guard <projectId> <key> --max <bound>`.
  For a speed-up, guard the largest difference from the baseline's output at 0.
- Before saying one experiment beats another, give both means, the number of
  runs in each, and how far the baseline moves between seeds.
- After a compaction, reread `orx brief show`, `orx metric best` and `orx idea list`.
- Stop when the stop rule fires or the budget is spent. Report the best against
  the baseline, the changes that built it, what was refuted and the number of trials.
