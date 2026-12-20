# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-20.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 185 | 0% | 27 | 1,414 | 6 | 5.5 |
| Last 30 days | 185 | 0% | 27 | 1,414 | 6 | 5.5 |
| Last year | 185 | 0% | 27 | 1,414 | 6 | 5.5 |
| All time | 185 | 0% | 27 | 1,414 | 6 | 5.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 185 |

## Last 7 days

98 sessions.

**Ran to an end without a report:** 9 of 98 sessions whose last run the core recorded as `completed` — 9.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,554,792 tokens** over 96 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.7% of that prompt was served from cache**, over the 94 of 96 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 173,115 | 599,336 | 1,992,511 | 1,992,511 | 27,554,792 |
| messages per session | 24 | 72 | 191 | 191 | 3,583 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 40.8% |
| `engineer` | 35 | 35.7% |
| `atomaton` | 19 | 19.4% |
| `architect` | 4 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 499 | 28 | 8 | 5.6% |
| `read` | 193 | 7 | 1 | 3.6% |
| `grep` | 111 | 4 | 0 | 3.6% |
| `edit` | 103 | 5 | 0 | 4.9% |
| `create_pr` | 70 | 26 | 0 | 37.1% |
| `commit_and_push` | 53 | 3 | 0 | 5.7% |
| `check_merge_readiness` | 51 | 0 | 0 | 0% |
| `merge_pr` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 35 | 0 | 0 | 0% |
| `create_sub_issue` | 18 | 2 | 0 | 11.1% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_pr_diff` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 10 | 2 | 0 | 20% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `load_skill` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `update_pr` | 5 | 1 | 0 | 20% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 271 | 54.3% |
| `edit` | 111 | 22.2% |
| `open` | 47 | 9.4% |
| `verify` | 39 | 7.8% |
| `search` | 31 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 3 | 50% |
| `object-design` | 1 | 16.7% |
| `pipeline-setup` | 1 | 16.7% |
| `testing` | 1 | 16.7% |

## Last 30 days

98 sessions.

**Ran to an end without a report:** 9 of 98 sessions whose last run the core recorded as `completed` — 9.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,554,792 tokens** over 96 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.7% of that prompt was served from cache**, over the 94 of 96 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 173,115 | 599,336 | 1,992,511 | 1,992,511 | 27,554,792 |
| messages per session | 24 | 72 | 191 | 191 | 3,583 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 40.8% |
| `engineer` | 35 | 35.7% |
| `atomaton` | 19 | 19.4% |
| `architect` | 4 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 499 | 28 | 8 | 5.6% |
| `read` | 193 | 7 | 1 | 3.6% |
| `grep` | 111 | 4 | 0 | 3.6% |
| `edit` | 103 | 5 | 0 | 4.9% |
| `create_pr` | 70 | 26 | 0 | 37.1% |
| `commit_and_push` | 53 | 3 | 0 | 5.7% |
| `check_merge_readiness` | 51 | 0 | 0 | 0% |
| `merge_pr` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 35 | 0 | 0 | 0% |
| `create_sub_issue` | 18 | 2 | 0 | 11.1% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_pr_diff` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 10 | 2 | 0 | 20% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `load_skill` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `update_pr` | 5 | 1 | 0 | 20% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 271 | 54.3% |
| `edit` | 111 | 22.2% |
| `open` | 47 | 9.4% |
| `verify` | 39 | 7.8% |
| `search` | 31 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 3 | 50% |
| `object-design` | 1 | 16.7% |
| `pipeline-setup` | 1 | 16.7% |
| `testing` | 1 | 16.7% |

## Last year

98 sessions.

**Ran to an end without a report:** 9 of 98 sessions whose last run the core recorded as `completed` — 9.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,554,792 tokens** over 96 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.7% of that prompt was served from cache**, over the 94 of 96 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 173,115 | 599,336 | 1,992,511 | 1,992,511 | 27,554,792 |
| messages per session | 24 | 72 | 191 | 191 | 3,583 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 40.8% |
| `engineer` | 35 | 35.7% |
| `atomaton` | 19 | 19.4% |
| `architect` | 4 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 499 | 28 | 8 | 5.6% |
| `read` | 193 | 7 | 1 | 3.6% |
| `grep` | 111 | 4 | 0 | 3.6% |
| `edit` | 103 | 5 | 0 | 4.9% |
| `create_pr` | 70 | 26 | 0 | 37.1% |
| `commit_and_push` | 53 | 3 | 0 | 5.7% |
| `check_merge_readiness` | 51 | 0 | 0 | 0% |
| `merge_pr` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 35 | 0 | 0 | 0% |
| `create_sub_issue` | 18 | 2 | 0 | 11.1% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_pr_diff` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 10 | 2 | 0 | 20% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `load_skill` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `update_pr` | 5 | 1 | 0 | 20% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 271 | 54.3% |
| `edit` | 111 | 22.2% |
| `open` | 47 | 9.4% |
| `verify` | 39 | 7.8% |
| `search` | 31 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 3 | 50% |
| `object-design` | 1 | 16.7% |
| `pipeline-setup` | 1 | 16.7% |
| `testing` | 1 | 16.7% |

## All time

98 sessions.

**Ran to an end without a report:** 9 of 98 sessions whose last run the core recorded as `completed` — 9.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,554,792 tokens** over 96 runs that reported them, **99.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.7% of that prompt was served from cache**, over the 94 of 96 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 173,115 | 599,336 | 1,992,511 | 1,992,511 | 27,554,792 |
| messages per session | 24 | 72 | 191 | 191 | 3,583 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 40.8% |
| `engineer` | 35 | 35.7% |
| `atomaton` | 19 | 19.4% |
| `architect` | 4 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 499 | 28 | 8 | 5.6% |
| `read` | 193 | 7 | 1 | 3.6% |
| `grep` | 111 | 4 | 0 | 3.6% |
| `edit` | 103 | 5 | 0 | 4.9% |
| `create_pr` | 70 | 26 | 0 | 37.1% |
| `commit_and_push` | 53 | 3 | 0 | 5.7% |
| `check_merge_readiness` | 51 | 0 | 0 | 0% |
| `merge_pr` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 35 | 0 | 0 | 0% |
| `create_sub_issue` | 18 | 2 | 0 | 11.1% |
| `write` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_pr_diff` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 14 | 3 | 0 | 21.4% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `fetch` | 10 | 1 | 0 | 10% |
| `launch_sub_agent` | 10 | 2 | 0 | 20% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `load_skill` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 1 | 0 | 20% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `update_pr` | 5 | 1 | 0 | 20% |
| `get_job_log` | 4 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 271 | 54.3% |
| `edit` | 111 | 22.2% |
| `open` | 47 | 9.4% |
| `verify` | 39 | 7.8% |
| `search` | 31 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 3 | 50% |
| `object-design` | 1 | 16.7% |
| `pipeline-setup` | 1 | 16.7% |
| `testing` | 1 | 16.7% |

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
- `web-search`
