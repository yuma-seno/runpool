# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-16.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 19 | 0% | 41 | 450 | 5 | 7.4 |
| Last 30 days | 19 | 0% | 41 | 450 | 5 | 7.4 |
| Last year | 19 | 0% | 41 | 450 | 5 | 7.4 |
| All time | 19 | 0% | 41 | 450 | 5 | 7.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 19 |

## Last 7 days

12 sessions.

**Ran to an end without a report:** 2 of 12 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**1,800,910 tokens** over 8 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 260,015 | 384,572 | 384,572 | 384,572 | 1,800,910 |
| messages per session | 23 | 47 | 76 | 76 | 320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 5 | 41.7% |
| `reviewer` | 5 | 41.7% |
| `architect` | 1 | 8.3% |
| `atomaton` | 1 | 8.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 46 | 1 | 3 | 2.2% |
| `read` | 11 | 0 | 0 | 0% |
| `grep` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `commit_and_push` | 6 | 1 | 0 | 16.7% |
| `create_sub_issue` | 6 | 0 | 0 | 0% |
| `check_merge_readiness` | 5 | 0 | 0 | 0% |
| `create_pr` | 5 | 1 | 0 | 20% |
| `get_issue` | 4 | 0 | 0 | 0% |
| `get_pr_diff` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `request_close_issue` | 3 | 0 | 0 | 0% |
| `edit` | 2 | 0 | 0 | 0% |
| `glob` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list` | 2 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_pr` | 1 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 1 | 0 | 100% |
| `search_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 26 | 56.5% |
| `edit` | 14 | 30.4% |
| `open` | 5 | 10.9% |
| `search` | 1 | 2.2% |

No skill recorded.

## Last 30 days

12 sessions.

**Ran to an end without a report:** 2 of 12 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**1,800,910 tokens** over 8 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 260,015 | 384,572 | 384,572 | 384,572 | 1,800,910 |
| messages per session | 23 | 47 | 76 | 76 | 320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 5 | 41.7% |
| `reviewer` | 5 | 41.7% |
| `architect` | 1 | 8.3% |
| `atomaton` | 1 | 8.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 46 | 1 | 3 | 2.2% |
| `read` | 11 | 0 | 0 | 0% |
| `grep` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `commit_and_push` | 6 | 1 | 0 | 16.7% |
| `create_sub_issue` | 6 | 0 | 0 | 0% |
| `check_merge_readiness` | 5 | 0 | 0 | 0% |
| `create_pr` | 5 | 1 | 0 | 20% |
| `get_issue` | 4 | 0 | 0 | 0% |
| `get_pr_diff` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `request_close_issue` | 3 | 0 | 0 | 0% |
| `edit` | 2 | 0 | 0 | 0% |
| `glob` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list` | 2 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_pr` | 1 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 1 | 0 | 100% |
| `search_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 26 | 56.5% |
| `edit` | 14 | 30.4% |
| `open` | 5 | 10.9% |
| `search` | 1 | 2.2% |

No skill recorded.

## Last year

12 sessions.

**Ran to an end without a report:** 2 of 12 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**1,800,910 tokens** over 8 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 260,015 | 384,572 | 384,572 | 384,572 | 1,800,910 |
| messages per session | 23 | 47 | 76 | 76 | 320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 5 | 41.7% |
| `reviewer` | 5 | 41.7% |
| `architect` | 1 | 8.3% |
| `atomaton` | 1 | 8.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 46 | 1 | 3 | 2.2% |
| `read` | 11 | 0 | 0 | 0% |
| `grep` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `commit_and_push` | 6 | 1 | 0 | 16.7% |
| `create_sub_issue` | 6 | 0 | 0 | 0% |
| `check_merge_readiness` | 5 | 0 | 0 | 0% |
| `create_pr` | 5 | 1 | 0 | 20% |
| `get_issue` | 4 | 0 | 0 | 0% |
| `get_pr_diff` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `request_close_issue` | 3 | 0 | 0 | 0% |
| `edit` | 2 | 0 | 0 | 0% |
| `glob` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list` | 2 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_pr` | 1 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 1 | 0 | 100% |
| `search_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 26 | 56.5% |
| `edit` | 14 | 30.4% |
| `open` | 5 | 10.9% |
| `search` | 1 | 2.2% |

No skill recorded.

## All time

12 sessions.

**Ran to an end without a report:** 2 of 12 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**1,800,910 tokens** over 8 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 260,015 | 384,572 | 384,572 | 384,572 | 1,800,910 |
| messages per session | 23 | 47 | 76 | 76 | 320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 5 | 41.7% |
| `reviewer` | 5 | 41.7% |
| `architect` | 1 | 8.3% |
| `atomaton` | 1 | 8.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 46 | 1 | 3 | 2.2% |
| `read` | 11 | 0 | 0 | 0% |
| `grep` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `commit_and_push` | 6 | 1 | 0 | 16.7% |
| `create_sub_issue` | 6 | 0 | 0 | 0% |
| `check_merge_readiness` | 5 | 0 | 0 | 0% |
| `create_pr` | 5 | 1 | 0 | 20% |
| `get_issue` | 4 | 0 | 0 | 0% |
| `get_pr_diff` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `request_close_issue` | 3 | 0 | 0 | 0% |
| `edit` | 2 | 0 | 0 | 0% |
| `glob` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list` | 2 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_pr` | 1 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 1 | 0 | 100% |
| `search_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 26 | 56.5% |
| `edit` | 14 | 30.4% |
| `open` | 5 | 10.9% |
| `search` | 1 | 2.2% |

No skill recorded.

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

- `agent-prompt-surface`
- `customer-doc`
- `environment`
- `gh-actions-surface`
- `invariant-shape`
- `japanese`
- `on-demand-audit`
- `pipeline-setup`
- `reference-repos`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
- `web-search`
