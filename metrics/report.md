# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-21.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 230 | 0% | 27 | 1,414 | 6 | 6.4 |
| Last 30 days | 230 | 0% | 27 | 1,414 | 6 | 6.4 |
| Last year | 230 | 0% | 27 | 1,414 | 6 | 6.4 |
| All time | 230 | 0% | 27 | 1,414 | 6 | 6.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 230 |

## Last 7 days

118 sessions.

**Ran to an end without a report:** 15 of 118 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**34,079,194 tokens** over 119 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.7% of that prompt was served from cache**, over the 117 of 119 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 184,235 | 599,336 | 1,159,163 | 1,992,511 | 34,079,194 |
| messages per session | 27 | 78 | 143 | 191 | 4,471 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.1% |
| `engineer` | 41 | 34.7% |
| `atomaton` | 27 | 22.9% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 131 | 4 | 0 | 3.1% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `merge_pr` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 43 | 0 | 0 | 0% |
| `get_issue` | 37 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `load_skill` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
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
| `other` | 324 | 52.2% |
| `edit` | 136 | 21.9% |
| `open` | 73 | 11.8% |
| `verify` | 47 | 7.6% |
| `search` | 41 | 6.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 66.7% |
| `object-design` | 1 | 8.3% |
| `pipeline-setup` | 1 | 8.3% |
| `testing` | 1 | 8.3% |
| `web-search` | 1 | 8.3% |

## Last 30 days

118 sessions.

**Ran to an end without a report:** 15 of 118 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**34,079,194 tokens** over 119 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.7% of that prompt was served from cache**, over the 117 of 119 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 184,235 | 599,336 | 1,159,163 | 1,992,511 | 34,079,194 |
| messages per session | 27 | 78 | 143 | 191 | 4,471 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.1% |
| `engineer` | 41 | 34.7% |
| `atomaton` | 27 | 22.9% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 131 | 4 | 0 | 3.1% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `merge_pr` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 43 | 0 | 0 | 0% |
| `get_issue` | 37 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `load_skill` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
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
| `other` | 324 | 52.2% |
| `edit` | 136 | 21.9% |
| `open` | 73 | 11.8% |
| `verify` | 47 | 7.6% |
| `search` | 41 | 6.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 66.7% |
| `object-design` | 1 | 8.3% |
| `pipeline-setup` | 1 | 8.3% |
| `testing` | 1 | 8.3% |
| `web-search` | 1 | 8.3% |

## Last year

118 sessions.

**Ran to an end without a report:** 15 of 118 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**34,079,194 tokens** over 119 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.7% of that prompt was served from cache**, over the 117 of 119 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 184,235 | 599,336 | 1,159,163 | 1,992,511 | 34,079,194 |
| messages per session | 27 | 78 | 143 | 191 | 4,471 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.1% |
| `engineer` | 41 | 34.7% |
| `atomaton` | 27 | 22.9% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 131 | 4 | 0 | 3.1% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `merge_pr` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 43 | 0 | 0 | 0% |
| `get_issue` | 37 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `load_skill` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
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
| `other` | 324 | 52.2% |
| `edit` | 136 | 21.9% |
| `open` | 73 | 11.8% |
| `verify` | 47 | 7.6% |
| `search` | 41 | 6.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 66.7% |
| `object-design` | 1 | 8.3% |
| `pipeline-setup` | 1 | 8.3% |
| `testing` | 1 | 8.3% |
| `web-search` | 1 | 8.3% |

## All time

118 sessions.

**Ran to an end without a report:** 15 of 118 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**34,079,194 tokens** over 119 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.7% of that prompt was served from cache**, over the 117 of 119 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 184,235 | 599,336 | 1,159,163 | 1,992,511 | 34,079,194 |
| messages per session | 27 | 78 | 143 | 191 | 4,471 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 45 | 38.1% |
| `engineer` | 41 | 34.7% |
| `atomaton` | 27 | 22.9% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 131 | 4 | 0 | 3.1% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `merge_pr` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 43 | 0 | 0 | 0% |
| `get_issue` | 37 | 0 | 0 | 0% |
| `fetch` | 31 | 5 | 0 | 16.1% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `load_skill` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_job_log` | 4 | 0 | 0 | 0% |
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
| `other` | 324 | 52.2% |
| `edit` | 136 | 21.9% |
| `open` | 73 | 11.8% |
| `verify` | 47 | 7.6% |
| `search` | 41 | 6.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 66.7% |
| `object-design` | 1 | 8.3% |
| `pipeline-setup` | 1 | 8.3% |
| `testing` | 1 | 8.3% |
| `web-search` | 1 | 8.3% |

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
