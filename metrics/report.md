# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-25.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 117 | 0% | 33 | 692 | 4 | 8.3 |
| Last 30 days | 271 | 0% | 28 | 1,414 | 6 | 6.6 |
| Last year | 271 | 0% | 28 | 1,414 | 6 | 6.6 |
| All time | 271 | 0% | 28 | 1,414 | 6 | 6.6 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 271 |

## Last 7 days

45 sessions.

**Ran to an end without a report:** 10 of 45 sessions whose last run the core recorded as `completed` — 22.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,169,479 tokens** over 71 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.7% of that prompt was served from cache**, over the 70 of 71 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 292,442 | 814,611 | 1,652,864 | 1,652,864 | 27,169,479 |
| messages per session | 36 | 101 | 164 | 164 | 2,185 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 17 | 37.8% |
| `reviewer` | 13 | 28.9% |
| `engineer` | 12 | 26.7% |
| `architect` | 3 | 6.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 264 | 6 | 4 | 2.3% |
| `read` | 81 | 2 | 0 | 2.5% |
| `grep` | 71 | 4 | 0 | 5.6% |
| `fetch` | 35 | 5 | 0 | 14.3% |
| `edit` | 31 | 0 | 0 | 0% |
| `commit_and_push` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `get_issue` | 26 | 0 | 0 | 0% |
| `create_pr` | 24 | 6 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `request_close_issue` | 15 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `update_pr` | 11 | 2 | 0 | 18.2% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `list` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 1 | 0 | 20% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 128 | 48.5% |
| `edit` | 66 | 25% |
| `open` | 41 | 15.5% |
| `search` | 15 | 5.7% |
| `verify` | 14 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 65% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `web-search` | 1 | 5% |

## Last 30 days

128 sessions.

**Ran to an end without a report:** 15 of 128 sessions whose last run the core recorded as `completed` — 11.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,087,513 tokens** over 145 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the 143 of 145 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 47,087,513 |
| messages per session | 28 | 95 | 164 | 191 | 5,231 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.3% |
| `engineer` | 44 | 34.4% |
| `atomaton` | 30 | 23.4% |
| `architect` | 5 | 3.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 695 | 30 | 11 | 4.3% |
| `read` | 249 | 9 | 1 | 3.6% |
| `grep` | 163 | 6 | 0 | 3.7% |
| `edit` | 126 | 5 | 0 | 4% |
| `create_pr` | 88 | 30 | 0 | 34.1% |
| `commit_and_push` | 75 | 3 | 0 | 4% |
| `check_merge_readiness` | 73 | 0 | 0 | 0% |
| `merge_pr` | 48 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 0 | 0 | 0% |
| `fetch` | 45 | 6 | 0 | 13.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 361 | 51.9% |
| `edit` | 166 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 63.6% |
| `object-design` | 3 | 13.6% |
| `testing` | 3 | 13.6% |
| `pipeline-setup` | 1 | 4.5% |
| `web-search` | 1 | 4.5% |

## Last year

128 sessions.

**Ran to an end without a report:** 15 of 128 sessions whose last run the core recorded as `completed` — 11.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,087,513 tokens** over 145 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the 143 of 145 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 47,087,513 |
| messages per session | 28 | 95 | 164 | 191 | 5,231 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.3% |
| `engineer` | 44 | 34.4% |
| `atomaton` | 30 | 23.4% |
| `architect` | 5 | 3.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 695 | 30 | 11 | 4.3% |
| `read` | 249 | 9 | 1 | 3.6% |
| `grep` | 163 | 6 | 0 | 3.7% |
| `edit` | 126 | 5 | 0 | 4% |
| `create_pr` | 88 | 30 | 0 | 34.1% |
| `commit_and_push` | 75 | 3 | 0 | 4% |
| `check_merge_readiness` | 73 | 0 | 0 | 0% |
| `merge_pr` | 48 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 0 | 0 | 0% |
| `fetch` | 45 | 6 | 0 | 13.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 361 | 51.9% |
| `edit` | 166 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 63.6% |
| `object-design` | 3 | 13.6% |
| `testing` | 3 | 13.6% |
| `pipeline-setup` | 1 | 4.5% |
| `web-search` | 1 | 4.5% |

## All time

128 sessions.

**Ran to an end without a report:** 15 of 128 sessions whose last run the core recorded as `completed` — 11.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,087,513 tokens** over 145 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the 143 of 145 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 47,087,513 |
| messages per session | 28 | 95 | 164 | 191 | 5,231 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.3% |
| `engineer` | 44 | 34.4% |
| `atomaton` | 30 | 23.4% |
| `architect` | 5 | 3.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 695 | 30 | 11 | 4.3% |
| `read` | 249 | 9 | 1 | 3.6% |
| `grep` | 163 | 6 | 0 | 3.7% |
| `edit` | 126 | 5 | 0 | 4% |
| `create_pr` | 88 | 30 | 0 | 34.1% |
| `commit_and_push` | 75 | 3 | 0 | 4% |
| `check_merge_readiness` | 73 | 0 | 0 | 0% |
| `merge_pr` | 48 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 0 | 0 | 0% |
| `fetch` | 45 | 6 | 0 | 13.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 361 | 51.9% |
| `edit` | 166 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 63.6% |
| `object-design` | 3 | 13.6% |
| `testing` | 3 | 13.6% |
| `pipeline-setup` | 1 | 4.5% |
| `web-search` | 1 | 4.5% |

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

### By MCP tool, all records

No tool call was recorded.

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 56 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 16 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api graphql` | 8 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Validate PR** | (all) | 22 |
| Atomaton Validate PR | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Validate PR | `pr view` | 3 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Check** | (all) | 6 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton PR Entry** | (all) | 4 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton PR Entry | `pr view` | 1 |
| Atomaton PR Entry | `run list` | 1 |
| Atomaton PR Entry | `workflow run` | 1 |
| **Atomaton Entry** | (all) | 3 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 2 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 100 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 22:00 | 3 | 62 | 8 | Atomaton Patrol: 60, Atomaton New Release: 2 |
| 2026-12-24 23:00 | 3 | 60 | 8 | Atomaton Patrol: 58, Atomaton New Release: 2 |
| 2026-12-25 00:00 | 3 | 62 | 8 | Atomaton Patrol: 60, Atomaton New Release: 2 |
| 2026-12-25 01:00 | 3 | 60 | 8 | Atomaton Patrol: 58, Atomaton New Release: 2 |
| 2026-12-25 02:00 | 3 | 61 | 8 | Atomaton Patrol: 59, Atomaton New Release: 2 |
| 2026-12-25 03:00 | 11 | 100 | 8 | Atomaton Patrol: 56, Atomaton Validate PR: 22, Atomaton PR Closed: 7, Atomaton Check: 6, Atomaton PR Entry: 4, Atomaton Deploy Entry: 0, Atomaton New Release: 2, Atomaton Entry: 3 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-24 22:00 | 4976 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 23:00 | 4989 / 5000 | 4998 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 00:00 | 4987 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 01:00 | 4984 / 5000 | 4987 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 02:00 | 4992 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 03:00 | 4983 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51691612243#1** |  |  | 33 | 4 | 6 | 8 |
| 51691612243 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51691612243 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51691612243 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51691612243 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51691612243 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51691612243 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51691612243 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51691612243 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51691612243 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51691612243 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51691612243 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51691612243 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51694048542#1** |  |  | 2 | 0 |  |  |
| 51694048542 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51694048542 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51696099182#1** |  |  | 27 | 4 | 5 | 1 |
| 51696099182 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51696099182 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51696099182 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51696099182 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51696099182 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51696099182 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51696099182 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 51696099182 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51696099182 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51696099182 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51696099182 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51698761778#1** |  |  | 32 | 4 | 3 | 5 |
| 51698761778 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51698761778 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51698761778 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51698761778 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51698761778 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51698761778 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51698761778 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51698761778 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51698761778 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51698761778 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51698761778 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51699777341#1** |  |  | 2 | 0 |  |  |
| 51699777341 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51699777341 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51702542935#1** |  |  | 26 | 4 | 8 | 4 |
| 51702542935 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51702542935 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51702542935 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51702542935 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51702542935 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51702542935 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51702542935 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51702542935 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51702542935 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51702542935 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51702542935 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51706555379#1** |  |  | 33 | 4 | 3 | 1 |
| 51706555379 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51706555379 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51706555379 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51706555379 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51706555379 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51706555379 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51706555379 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51706555379 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51706555379 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51706555379 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51706555379 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51706555379 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51707926067#1** |  |  | 2 | 0 |  |  |
| 51707926067 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51707926067 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51710145437#1** |  |  | 26 | 4 | 8 | 0 |
| 51710145437 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51710145437 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51710145437 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51710145437 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51710145437 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51710145437 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51710145437 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51710145437 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51710145437 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51710145437 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51710145437 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51714124826#1** |  |  | 33 | 4 | 3 | 1 |
| 51714124826 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51714124826 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51714124826 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51714124826 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51714124826 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51714124826 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51714124826 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51714124826 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51714124826 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51714124826 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51714124826 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51714124826 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51714660458#1** |  |  | 0 | 0 |  |  |
| **51714666752#1** |  |  | 4 | 0 |  |  |
| 51714666752 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51714666752 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51714666752 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51714666752 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51714699311#1** |  |  | 9 | 1 |  |  |
| 51714699311 | Atomaton Validate PR / validate | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 2 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51714699311 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51714780357#1** |  |  | 6 | 0 |  |  |
| 51714780357 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51714780357 | Atomaton Check / signal-validation | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 1 |  |  |  |
| 51714780357 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51714780357 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51714780357 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51714780357 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51715253389#1** |  |  | 2 | 0 |  |  |
| 51715253389 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51715253389 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51715270257#1** |  |  | 13 | 3 |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 2 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51715270257 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51715396219#1** |  |  | 7 | 0 |  |  |
| 51715396219 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51715396219 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51715396219 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/8c9e8e27c70f709202a92f31738428df0b87923b/check-runs` | 1 |  |  |  |
| 51715396219 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51715396219 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51715396219 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51715396219 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| **51715396278#1** |  |  | 0 | 0 |  |  |
| **51717688144#1** |  |  | 23 | 0 | 17 | 1 |
| 51717688144 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51717688144 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 15 |  |  |  |
| 51717688144 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51717688144 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51717688144 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51717688144 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51719560118#1** |  |  | 3 | 0 |  |  |
| 51719560118 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51719560118 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
