# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 111 | 0% | 28 | 692 | 4 | 8.0 |
| Last 30 days | 241 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last year | 241 | 0% | 28 | 1,414 | 6 | 6.5 |
| All time | 241 | 0% | 28 | 1,414 | 6 | 6.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 241 |

## Last 7 days

55 sessions.

**Ran to an end without a report:** 13 of 55 sessions whose last run the core recorded as `completed` — 23.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**21,462,562 tokens** over 62 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.8% of that prompt was served from cache**, over the 61 of 62 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 252,455 | 773,243 | 1,652,864 | 1,652,864 | 21,462,562 |
| messages per session | 28 | 78 | 131 | 131 | 2,124 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 32.7% |
| `atomaton` | 17 | 30.9% |
| `engineer` | 16 | 29.1% |
| `architect` | 4 | 7.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 270 | 11 | 4 | 4.1% |
| `read` | 86 | 2 | 0 | 2.3% |
| `grep` | 56 | 2 | 0 | 3.6% |
| `edit` | 37 | 0 | 0 | 0% |
| `create_pr` | 34 | 11 | 0 | 32.4% |
| `commit_and_push` | 25 | 0 | 0 | 0% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `fetch` | 24 | 4 | 0 | 16.7% |
| `check_merge_readiness` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 21 | 0 | 0 | 0% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 14 | 2 | 0 | 14.3% |
| `launch_sub_agent` | 14 | 3 | 0 | 21.4% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list` | 10 | 0 | 0 | 0% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
| `list_workflow_runs` | 7 | 0 | 0 | 0% |
| `get_pr_diff` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 1 | 0 | 20% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 125 | 46.3% |
| `edit` | 54 | 20% |
| `open` | 49 | 18.1% |
| `search` | 21 | 7.8% |
| `verify` | 21 | 7.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 57.9% |
| `object-design` | 3 | 15.8% |
| `testing` | 3 | 15.8% |
| `pipeline-setup` | 1 | 5.3% |
| `web-search` | 1 | 5.3% |

## Last 30 days

122 sessions.

**Ran to an end without a report:** 16 of 122 sessions whose last run the core recorded as `completed` — 13.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,707 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 38.5% |
| `engineer` | 42 | 34.4% |
| `atomaton` | 28 | 23% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 650 | 30 | 10 | 4.6% |
| `read` | 234 | 9 | 1 | 3.8% |
| `grep` | 139 | 4 | 0 | 2.9% |
| `edit` | 121 | 5 | 0 | 4.1% |
| `create_pr` | 82 | 30 | 0 | 36.6% |
| `commit_and_push` | 64 | 3 | 0 | 4.7% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `merge_pr` | 45 | 0 | 0 | 0% |
| `get_issue` | 39 | 0 | 0 | 0% |
| `fetch` | 33 | 5 | 0 | 15.2% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `get_pr` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 1 | 0 | 14.3% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 337 | 51.8% |
| `edit` | 145 | 22.3% |
| `open` | 79 | 12.2% |
| `verify` | 47 | 7.2% |
| `search` | 42 | 6.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 57.9% |
| `object-design` | 3 | 15.8% |
| `testing` | 3 | 15.8% |
| `pipeline-setup` | 1 | 5.3% |
| `web-search` | 1 | 5.3% |

## Last year

122 sessions.

**Ran to an end without a report:** 16 of 122 sessions whose last run the core recorded as `completed` — 13.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,707 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 38.5% |
| `engineer` | 42 | 34.4% |
| `atomaton` | 28 | 23% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 650 | 30 | 10 | 4.6% |
| `read` | 234 | 9 | 1 | 3.8% |
| `grep` | 139 | 4 | 0 | 2.9% |
| `edit` | 121 | 5 | 0 | 4.1% |
| `create_pr` | 82 | 30 | 0 | 36.6% |
| `commit_and_push` | 64 | 3 | 0 | 4.7% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `merge_pr` | 45 | 0 | 0 | 0% |
| `get_issue` | 39 | 0 | 0 | 0% |
| `fetch` | 33 | 5 | 0 | 15.2% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `get_pr` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 1 | 0 | 14.3% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 337 | 51.8% |
| `edit` | 145 | 22.3% |
| `open` | 79 | 12.2% |
| `verify` | 47 | 7.2% |
| `search` | 42 | 6.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 57.9% |
| `object-design` | 3 | 15.8% |
| `testing` | 3 | 15.8% |
| `pipeline-setup` | 1 | 5.3% |
| `web-search` | 1 | 5.3% |

## All time

122 sessions.

**Ran to an end without a report:** 16 of 122 sessions whose last run the core recorded as `completed` — 13.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,707 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 38.5% |
| `engineer` | 42 | 34.4% |
| `atomaton` | 28 | 23% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 650 | 30 | 10 | 4.6% |
| `read` | 234 | 9 | 1 | 3.8% |
| `grep` | 139 | 4 | 0 | 2.9% |
| `edit` | 121 | 5 | 0 | 4.1% |
| `create_pr` | 82 | 30 | 0 | 36.6% |
| `commit_and_push` | 64 | 3 | 0 | 4.7% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `merge_pr` | 45 | 0 | 0 | 0% |
| `get_issue` | 39 | 0 | 0 | 0% |
| `fetch` | 33 | 5 | 0 | 15.2% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `get_pr` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 1 | 0 | 14.3% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 337 | 51.8% |
| `edit` | 145 | 22.3% |
| `open` | 79 | 12.2% |
| `verify` | 47 | 7.2% |
| `search` | 42 | 6.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 57.9% |
| `object-design` | 3 | 15.8% |
| `testing` | 3 | 15.8% |
| `pipeline-setup` | 1 | 5.3% |
| `web-search` | 1 | 5.3% |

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

## GitHub API calls

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 57 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 14 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api graphql` | 10 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Manual Comment** | (all) | 9 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 68 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-23 23:00 | 10 | 190 | 24 | Atomaton Patrol: 105, Atomaton Validate PR: 49, Atomaton PR Closed: 7, Atomaton Check: 8, Atomaton Deploy Entry: 0, Atomaton New Release: 3, Atomaton Update: 18 |
| 2026-12-24 00:00 | 10 | 189 | 24 | Atomaton Patrol: 105, Atomaton Validate PR: 52, Atomaton PR Closed: 7, Atomaton Check: 6, Atomaton Deploy Entry: 0, Atomaton New Release: 3, Atomaton Update: 16 |
| 2026-12-24 01:00 | 3 | 93 | 20 | Atomaton Patrol: 91, Atomaton New Release: 2 |
| 2026-12-24 02:00 | 3 | 93 | 20 | Atomaton Patrol: 91, Atomaton New Release: 2 |
| 2026-12-24 03:00 | 10 | 192 | 24 | Atomaton Patrol: 105, Atomaton Validate PR: 52, Atomaton PR Closed: 7, Atomaton Check: 7, Atomaton Deploy Entry: 0, Atomaton Update: 18, Atomaton New Release: 3 |
| 2026-12-24 04:00 | 4 | 68 | 11 | Atomaton Patrol: 57, Atomaton New Release: 2, Atomaton Manual Comment: 9 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51478922103#1** |  |  | 48 | 10 | 3 | 2 |
| 51478922103 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51478922103 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51478922103 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51478922103 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51478922103 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51478922103 | Atomaton Patrol / dashboard | `api graphql` | 6 |  |  |  |
| 51478922103 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51480162594#1** |  |  | 2 | 0 |  |  |
| 51480162594 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51480162594 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51483493383#1** |  |  | 43 | 10 | 8 | 1 |
| 51483493383 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51483493383 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51483493383 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51483493383 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51483493383 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51483493383 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51488213889#1** |  |  | 48 | 10 | 6 | 2 |
| 51488213889 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51488213889 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51488213889 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51488213889 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51488213889 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51488213889 | Atomaton Patrol / dashboard | `api graphql` | 6 |  |  |  |
| 51488213889 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51489745876#1** |  |  | 2 | 0 |  |  |
| 51489745876 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51489745876 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51492348538#1** |  |  | 43 | 10 | 4 | 0 |
| 51492348538 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51492348538 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51492348538 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51492348538 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51492348538 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51492348538 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51497134393#1** |  |  | 48 | 10 | 6 | 1 |
| 51497134393 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51497134393 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51497134393 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51497134393 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51497134393 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51497134393 | Atomaton Patrol / dashboard | `api graphql` | 6 |  |  |  |
| 51497134393 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51498431682#1** |  |  | 3 | 0 |  |  |
| 51498431682 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51498431682 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 51498431682 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **51498519970#1** |  |  | 0 | 0 |  |  |
| **51498467377#1** |  |  | 18 | 0 |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51498467377 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51498467377 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `api repos/:repo/statuses/1cdd16a7358b6e4dbc91116fbbea1e99be243246` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51498467377 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51498530006#1** |  |  | 18 | 1 |  |  |
| 51498530006 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51498530006 | Atomaton Validate PR / machinery | `api repos/:repo/compare/b5e12e8f679bb27bb8015f3074b91d1788453f7b...1cdd16a7358b6e4dbc91116fbbea1e99be243246` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `api repos/:repo/commits/1cdd16a7358b6e4dbc91116fbbea1e99be243246/check-runs` | 2 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `api repos/:repo/compare/b5e12e8f679bb27bb8015f3074b91d1788453f7b...1cdd16a7358b6e4dbc91116fbbea1e99be243246` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51498530006 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51498745970#1** |  |  | 7 | 0 |  |  |
| 51498745970 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51498745970 | Atomaton Check / signal-validation | `api repos/:repo/commits/1cdd16a7358b6e4dbc91116fbbea1e99be243246/check-runs` | 1 |  |  |  |
| 51498745970 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51498745970 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51498745970 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51498745970 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51498745970 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51499138353#1** |  |  | 34 | 3 |  |  |
| 51499138353 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51499138353 | Atomaton Validate PR / machinery | `api repos/:repo/compare/b5e12e8f679bb27bb8015f3074b91d1788453f7b...1cdd16a7358b6e4dbc91116fbbea1e99be243246` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/commits/1cdd16a7358b6e4dbc91116fbbea1e99be243246/check-runs` | 2 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/compare/b5e12e8f679bb27bb8015f3074b91d1788453f7b...1cdd16a7358b6e4dbc91116fbbea1e99be243246` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/1cdd16a7358b6e4dbc91116fbbea1e99be243246/check-runs` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/1cdd16a7358b6e4dbc91116fbbea1e99be243246/statuses` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...1cdd16a7358b6e4dbc91116fbbea1e99be243246` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51499138353 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51499406420#1** |  |  | 7 | 0 |  |  |
| 51499406420 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/1cdd16a7358b6e4dbc91116fbbea1e99be243246/check-runs` | 1 |  |  |  |
| 51499406420 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51499406420 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51499406420 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51499406420 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51499406420 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51499406420 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **51499407006#1** |  |  | 0 | 0 |  |  |
| **51501306942#1** |  |  | 57 | 10 | 36 | 6 |
| 51501306942 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51501306942 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51501306942 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 16 |  |  |  |
| 51501306942 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51501306942 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51501306942 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51501306942 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51505885109#1** |  |  | 48 | 10 | 3 | -14 |
| 51505885109 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51505885109 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51505885109 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51505885109 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51505885109 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51505885109 | Atomaton Patrol / dashboard | `api graphql` | 6 |  |  |  |
| 51505885109 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51507101383#1** |  |  | 2 | 0 |  |  |
| 51507101383 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51507101383 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51509938486#1** |  |  | 9 | 0 | 4 | 1 |
| 51509938486 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51509938486 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51509938486 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51509938486 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51509938486 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51511245345#1** |  |  | 9 | 1 |  |  |
| 51511245345 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51511245345 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51511245345 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51511245345 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51511245345 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
