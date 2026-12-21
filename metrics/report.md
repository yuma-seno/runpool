# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-21.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 225 | 0% | 27 | 1,414 | 6 | 6.3 |
| Last 30 days | 225 | 0% | 27 | 1,414 | 6 | 6.3 |
| Last year | 225 | 0% | 27 | 1,414 | 6 | 6.3 |
| All time | 225 | 0% | 27 | 1,414 | 6 | 6.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 225 |

## Last 7 days

116 sessions.

**Ran to an end without a report:** 14 of 116 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**32,688,565 tokens** over 116 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.9% of that prompt was served from cache**, over the 114 of 116 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 182,657 | 582,671 | 1,159,163 | 1,992,511 | 32,688,565 |
| messages per session | 27 | 71 | 143 | 191 | 4,313 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.8% |
| `engineer` | 41 | 35.3% |
| `atomaton` | 25 | 21.6% |
| `architect` | 5 | 4.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 607 | 29 | 9 | 4.8% |
| `read` | 207 | 8 | 1 | 3.9% |
| `grep` | 118 | 4 | 0 | 3.4% |
| `edit` | 108 | 5 | 0 | 4.6% |
| `create_pr` | 79 | 29 | 0 | 36.7% |
| `commit_and_push` | 61 | 3 | 0 | 4.9% |
| `check_merge_readiness` | 56 | 0 | 0 | 0% |
| `merge_pr` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 0 | 0 | 0% |
| `get_issue` | 36 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `list` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `load_skill` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 311 | 51.2% |
| `edit` | 136 | 22.4% |
| `open` | 72 | 11.9% |
| `verify` | 47 | 7.7% |
| `search` | 41 | 6.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 63.6% |
| `object-design` | 1 | 9.1% |
| `pipeline-setup` | 1 | 9.1% |
| `testing` | 1 | 9.1% |
| `web-search` | 1 | 9.1% |

## Last 30 days

116 sessions.

**Ran to an end without a report:** 14 of 116 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**32,688,565 tokens** over 116 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.9% of that prompt was served from cache**, over the 114 of 116 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 182,657 | 582,671 | 1,159,163 | 1,992,511 | 32,688,565 |
| messages per session | 27 | 71 | 143 | 191 | 4,313 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.8% |
| `engineer` | 41 | 35.3% |
| `atomaton` | 25 | 21.6% |
| `architect` | 5 | 4.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 607 | 29 | 9 | 4.8% |
| `read` | 207 | 8 | 1 | 3.9% |
| `grep` | 118 | 4 | 0 | 3.4% |
| `edit` | 108 | 5 | 0 | 4.6% |
| `create_pr` | 79 | 29 | 0 | 36.7% |
| `commit_and_push` | 61 | 3 | 0 | 4.9% |
| `check_merge_readiness` | 56 | 0 | 0 | 0% |
| `merge_pr` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 0 | 0 | 0% |
| `get_issue` | 36 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `list` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `load_skill` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 311 | 51.2% |
| `edit` | 136 | 22.4% |
| `open` | 72 | 11.9% |
| `verify` | 47 | 7.7% |
| `search` | 41 | 6.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 63.6% |
| `object-design` | 1 | 9.1% |
| `pipeline-setup` | 1 | 9.1% |
| `testing` | 1 | 9.1% |
| `web-search` | 1 | 9.1% |

## Last year

116 sessions.

**Ran to an end without a report:** 14 of 116 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**32,688,565 tokens** over 116 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.9% of that prompt was served from cache**, over the 114 of 116 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 182,657 | 582,671 | 1,159,163 | 1,992,511 | 32,688,565 |
| messages per session | 27 | 71 | 143 | 191 | 4,313 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.8% |
| `engineer` | 41 | 35.3% |
| `atomaton` | 25 | 21.6% |
| `architect` | 5 | 4.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 607 | 29 | 9 | 4.8% |
| `read` | 207 | 8 | 1 | 3.9% |
| `grep` | 118 | 4 | 0 | 3.4% |
| `edit` | 108 | 5 | 0 | 4.6% |
| `create_pr` | 79 | 29 | 0 | 36.7% |
| `commit_and_push` | 61 | 3 | 0 | 4.9% |
| `check_merge_readiness` | 56 | 0 | 0 | 0% |
| `merge_pr` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 0 | 0 | 0% |
| `get_issue` | 36 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `list` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `load_skill` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 311 | 51.2% |
| `edit` | 136 | 22.4% |
| `open` | 72 | 11.9% |
| `verify` | 47 | 7.7% |
| `search` | 41 | 6.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 63.6% |
| `object-design` | 1 | 9.1% |
| `pipeline-setup` | 1 | 9.1% |
| `testing` | 1 | 9.1% |
| `web-search` | 1 | 9.1% |

## All time

116 sessions.

**Ran to an end without a report:** 14 of 116 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**32,688,565 tokens** over 116 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.9% of that prompt was served from cache**, over the 114 of 116 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 182,657 | 582,671 | 1,159,163 | 1,992,511 | 32,688,565 |
| messages per session | 27 | 71 | 143 | 191 | 4,313 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.8% |
| `engineer` | 41 | 35.3% |
| `atomaton` | 25 | 21.6% |
| `architect` | 5 | 4.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 607 | 29 | 9 | 4.8% |
| `read` | 207 | 8 | 1 | 3.9% |
| `grep` | 118 | 4 | 0 | 3.4% |
| `edit` | 108 | 5 | 0 | 4.6% |
| `create_pr` | 79 | 29 | 0 | 36.7% |
| `commit_and_push` | 61 | 3 | 0 | 4.9% |
| `check_merge_readiness` | 56 | 0 | 0 | 0% |
| `merge_pr` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 0 | 0 | 0% |
| `get_issue` | 36 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `list` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `load_skill` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 311 | 51.2% |
| `edit` | 136 | 22.4% |
| `open` | 72 | 11.9% |
| `verify` | 47 | 7.7% |
| `search` | 41 | 6.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 63.6% |
| `object-design` | 1 | 9.1% |
| `pipeline-setup` | 1 | 9.1% |
| `testing` | 1 | 9.1% |
| `web-search` | 1 | 9.1% |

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
- `on-demand-audit`
- `project-bootstrap`
- `reference-repos`
- `screenshot`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
