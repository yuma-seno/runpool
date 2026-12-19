# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-19.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 155 | 0% | 26 | 1,414 | 6 | 5.4 |
| Last 30 days | 155 | 0% | 26 | 1,414 | 6 | 5.4 |
| Last year | 155 | 0% | 26 | 1,414 | 6 | 5.4 |
| All time | 155 | 0% | 26 | 1,414 | 6 | 5.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 155 |

## Last 7 days

84 sessions.

**Ran to an end without a report:** 6 of 84 sessions whose last run the core recorded as `completed` — 7.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,918,034 tokens** over 74 runs that reported them, **99.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.8% of that prompt was served from cache**, over the 73 of 74 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 171,568 | 582,671 | 1,992,511 | 1,992,511 | 19,918,034 |
| messages per session | 25 | 69 | 191 | 191 | 3,061 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 36 | 42.9% |
| `engineer` | 32 | 38.1% |
| `atomaton` | 14 | 16.7% |
| `architect` | 2 | 2.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 432 | 24 | 7 | 5.6% |
| `read` | 169 | 7 | 1 | 4.1% |
| `edit` | 96 | 5 | 0 | 5.2% |
| `grep` | 92 | 2 | 0 | 2.2% |
| `create_pr` | 66 | 25 | 0 | 37.9% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 3 | 0 | 6.5% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 14 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 9 | 2 | 0 | 22.2% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `list` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr` | 4 | 0 | 0 | 0% |
| `list_workflow_runs` | 4 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `load_skill` | 2 | 0 | 0 | 0% |
| `update_pr` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 234 | 54.2% |
| `edit` | 100 | 23.1% |
| `open` | 38 | 8.8% |
| `verify` | 33 | 7.6% |
| `search` | 27 | 6.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 1 | 50% |
| `pipeline-setup` | 1 | 50% |

## Last 30 days

84 sessions.

**Ran to an end without a report:** 6 of 84 sessions whose last run the core recorded as `completed` — 7.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,918,034 tokens** over 74 runs that reported them, **99.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.8% of that prompt was served from cache**, over the 73 of 74 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 171,568 | 582,671 | 1,992,511 | 1,992,511 | 19,918,034 |
| messages per session | 25 | 69 | 191 | 191 | 3,061 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 36 | 42.9% |
| `engineer` | 32 | 38.1% |
| `atomaton` | 14 | 16.7% |
| `architect` | 2 | 2.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 432 | 24 | 7 | 5.6% |
| `read` | 169 | 7 | 1 | 4.1% |
| `edit` | 96 | 5 | 0 | 5.2% |
| `grep` | 92 | 2 | 0 | 2.2% |
| `create_pr` | 66 | 25 | 0 | 37.9% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 3 | 0 | 6.5% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 14 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 9 | 2 | 0 | 22.2% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `list` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr` | 4 | 0 | 0 | 0% |
| `list_workflow_runs` | 4 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `load_skill` | 2 | 0 | 0 | 0% |
| `update_pr` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 234 | 54.2% |
| `edit` | 100 | 23.1% |
| `open` | 38 | 8.8% |
| `verify` | 33 | 7.6% |
| `search` | 27 | 6.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 1 | 50% |
| `pipeline-setup` | 1 | 50% |

## Last year

84 sessions.

**Ran to an end without a report:** 6 of 84 sessions whose last run the core recorded as `completed` — 7.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,918,034 tokens** over 74 runs that reported them, **99.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.8% of that prompt was served from cache**, over the 73 of 74 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 171,568 | 582,671 | 1,992,511 | 1,992,511 | 19,918,034 |
| messages per session | 25 | 69 | 191 | 191 | 3,061 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 36 | 42.9% |
| `engineer` | 32 | 38.1% |
| `atomaton` | 14 | 16.7% |
| `architect` | 2 | 2.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 432 | 24 | 7 | 5.6% |
| `read` | 169 | 7 | 1 | 4.1% |
| `edit` | 96 | 5 | 0 | 5.2% |
| `grep` | 92 | 2 | 0 | 2.2% |
| `create_pr` | 66 | 25 | 0 | 37.9% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 3 | 0 | 6.5% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 14 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 9 | 2 | 0 | 22.2% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `list` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr` | 4 | 0 | 0 | 0% |
| `list_workflow_runs` | 4 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `load_skill` | 2 | 0 | 0 | 0% |
| `update_pr` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 234 | 54.2% |
| `edit` | 100 | 23.1% |
| `open` | 38 | 8.8% |
| `verify` | 33 | 7.6% |
| `search` | 27 | 6.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 1 | 50% |
| `pipeline-setup` | 1 | 50% |

## All time

84 sessions.

**Ran to an end without a report:** 6 of 84 sessions whose last run the core recorded as `completed` — 7.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,918,034 tokens** over 74 runs that reported them, **99.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.8% of that prompt was served from cache**, over the 73 of 74 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 171,568 | 582,671 | 1,992,511 | 1,992,511 | 19,918,034 |
| messages per session | 25 | 69 | 191 | 191 | 3,061 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 36 | 42.9% |
| `engineer` | 32 | 38.1% |
| `atomaton` | 14 | 16.7% |
| `architect` | 2 | 2.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 432 | 24 | 7 | 5.6% |
| `read` | 169 | 7 | 1 | 4.1% |
| `edit` | 96 | 5 | 0 | 5.2% |
| `grep` | 92 | 2 | 0 | 2.2% |
| `create_pr` | 66 | 25 | 0 | 37.9% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 3 | 0 | 6.5% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 14 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 9 | 2 | 0 | 22.2% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `list` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr` | 4 | 0 | 0 | 0% |
| `list_workflow_runs` | 4 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `load_skill` | 2 | 0 | 0 | 0% |
| `update_pr` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 234 | 54.2% |
| `edit` | 100 | 23.1% |
| `open` | 38 | 8.8% |
| `verify` | 33 | 7.6% |
| `search` | 27 | 6.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 1 | 50% |
| `pipeline-setup` | 1 | 50% |

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

- `agent-prompt-surface`
- `customer-doc`
- `diagram`
- `environment`
- `explainer-video`
- `gh-actions-surface`
- `invariant-shape`
- `object-design`
- `on-demand-audit`
- `project-bootstrap`
- `reference-repos`
- `screenshot`
- `secrets-in-a-check`
- `testing`
- `vector-design`
- `visual-design`
- `web-search`
