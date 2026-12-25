# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-25.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 119 | 0% | 33 | 692 | 4 | 8.0 |
| Last 30 days | 273 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last year | 273 | 0% | 28 | 1,414 | 6 | 6.5 |
| All time | 273 | 0% | 28 | 1,414 | 6 | 6.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 273 |

## Last 7 days

45 sessions.

**Ran to an end without a report:** 11 of 45 sessions whose last run the core recorded as `completed` — 24.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,307,781 tokens** over 73 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.6% of that prompt was served from cache**, over the 71 of 73 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 289,707 | 814,611 | 1,652,864 | 1,652,864 | 27,307,781 |
| messages per session | 36 | 101 | 164 | 164 | 2,206 |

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
| `read` | 84 | 2 | 0 | 2.4% |
| `grep` | 72 | 4 | 0 | 5.6% |
| `fetch` | 35 | 5 | 0 | 14.3% |
| `edit` | 33 | 0 | 0 | 0% |
| `commit_and_push` | 31 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `get_issue` | 26 | 0 | 0 | 0% |
| `create_pr` | 25 | 6 | 0 | 24% |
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

**Ran to an end without a report:** 16 of 128 sessions whose last run the core recorded as `completed` — 12.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,225,815 tokens** over 147 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 144 of 147 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 212,885 | 663,167 | 1,652,864 | 1,992,511 | 47,225,815 |
| messages per session | 28 | 95 | 164 | 191 | 5,252 |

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
| `read` | 252 | 9 | 1 | 3.6% |
| `grep` | 164 | 6 | 0 | 3.7% |
| `edit` | 128 | 5 | 0 | 3.9% |
| `create_pr` | 89 | 30 | 0 | 33.7% |
| `commit_and_push` | 76 | 3 | 0 | 3.9% |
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

**Ran to an end without a report:** 16 of 128 sessions whose last run the core recorded as `completed` — 12.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,225,815 tokens** over 147 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 144 of 147 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 212,885 | 663,167 | 1,652,864 | 1,992,511 | 47,225,815 |
| messages per session | 28 | 95 | 164 | 191 | 5,252 |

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
| `read` | 252 | 9 | 1 | 3.6% |
| `grep` | 164 | 6 | 0 | 3.7% |
| `edit` | 128 | 5 | 0 | 3.9% |
| `create_pr` | 89 | 30 | 0 | 33.7% |
| `commit_and_push` | 76 | 3 | 0 | 3.9% |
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

**Ran to an end without a report:** 16 of 128 sessions whose last run the core recorded as `completed` — 12.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,225,815 tokens** over 147 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 144 of 147 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 212,885 | 663,167 | 1,652,864 | 1,992,511 | 47,225,815 |
| messages per session | 28 | 95 | 164 | 191 | 5,252 |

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
| `read` | 252 | 9 | 1 | 3.6% |
| `grep` | 164 | 6 | 0 | 3.7% |
| `edit` | 128 | 5 | 0 | 3.9% |
| `create_pr` | 89 | 30 | 0 | 33.7% |
| `commit_and_push` | 76 | 3 | 0 | 3.9% |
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
| **Atomaton Validate PR** | (all) | 90 |
| Atomaton Validate PR | `pr view` | 15 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 12 |
| Atomaton Validate PR | `release download` | 11 |
| Atomaton Validate PR | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 3 |
| Atomaton Validate PR | `issue list` | 3 |
| Atomaton Validate PR | `api rate_limit` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/424b2ddbdd8a8b6296dbc14f3b03823ea36c3f6a...0196f42084eac127b58f1062f1c934d08d637ae1` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/aa5337941e3f5ffcae67f1fc89379a8121e106da...7b5baad5ad70e6811beea06dd0a4b58a5682f26f` | 2 |
| Atomaton Validate PR | `api repos/:repo/pulls` | 2 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Validate PR | `pr merge` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...7b5baad5ad70e6811beea06dd0a4b58a5682f26f` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Patrol** | (all) | 71 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 18 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Patrol | `api graphql` | 10 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| **Atomaton PR Closed** | (all) | 14 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton PR Closed | `pr view` | 4 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/check-runs` | 1 |
| **Atomaton Manual Comment** | (all) | 10 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| **Atomaton Check** | (all) | 7 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 192 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-25 09:00 | 3 | 89 | 16 | Atomaton Patrol: 87, Atomaton New Release: 2 |
| 2026-12-25 10:00 | 3 | 86 | 16 | Atomaton Patrol: 84, Atomaton New Release: 2 |
| 2026-12-25 11:00 | 3 | 87 | 16 | Atomaton Patrol: 85, Atomaton New Release: 2 |
| 2026-12-25 12:00 | 3 | 87 | 16 | Atomaton Patrol: 85, Atomaton New Release: 2 |
| 2026-12-25 13:00 | 10 | 194 | 22 | Atomaton Patrol: 100, Atomaton Validate PR: 58, Atomaton PR Closed: 7, Atomaton Deploy Entry: 0, Atomaton Update: 18, Atomaton Check: 7, Atomaton New Release: 4 |
| 2026-12-25 14:00 | 5 | 84 | 8 | Atomaton Patrol: 17, Atomaton Validate PR: 50, Atomaton PR Closed: 7, Atomaton Manual Comment: 10 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-25 09:00 | 4904 / 5000 | 4973 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 10:00 | 4991 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 11:00 | 4979 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 12:00 | 4986 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 13:00 | 4937 / 5000 | 4987 / 5000 | 30 / 30 | 10 / 10 | 4919 / 5000 | 4937 / 5000 |
| 2026-12-25 14:00 | 4920 / 5000 | 4977 / 5000 | 30 / 30 | 10 / 10 | 4864 / 5000 | 4948 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51775610774#1** |  |  | 2 | 0 |  |  |
| 51775610774 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51775610774 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51778421893#1** |  |  | 39 | 8 | 10 | 0 |
| 51778421893 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51778421893 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51778421893 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51778421893 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51778421893 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51778421893 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51778421893 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51782252972#1** |  |  | 46 | 8 | 4 | 2 |
| 51782252972 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51782252972 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51782252972 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51782252972 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51782252972 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51782252972 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51782252972 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51782252972 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51783540299#1** |  |  | 2 | 0 |  |  |
| 51783540299 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51783540299 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51785802152#1** |  |  | 39 | 8 | 10 | 2 |
| 51785802152 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51785802152 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51785802152 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51785802152 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51785802152 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51785802152 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51785802152 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51789344959#1** |  |  | 46 | 8 | 7 | 1 |
| 51789344959 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51789344959 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51789344959 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51789344959 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51789344959 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51789344959 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51789344959 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51789344959 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51790231946#1** |  |  | 4 | 0 |  |  |
| 51790231946 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 51790231946 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51790231946 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 51790231946 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **51790297634#1** |  |  | 0 | 0 |  |  |
| **51790258453#1** |  |  | 18 | 0 |  |  |
| 51790258453 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51790258453 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51790258453 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51790258453 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `api repos/:repo/statuses/0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51790258453 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51790309252#1** |  |  | 18 | 1 |  |  |
| 51790309252 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51790309252 | Atomaton Validate PR / machinery | `api repos/:repo/compare/424b2ddbdd8a8b6296dbc14f3b03823ea36c3f6a...0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 2 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `api repos/:repo/compare/424b2ddbdd8a8b6296dbc14f3b03823ea36c3f6a...0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51790309252 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51790438431#1** |  |  | 7 | 0 |  |  |
| 51790438431 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51790438431 | Atomaton Check / signal-validation | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 1 |  |  |  |
| 51790438431 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51790438431 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51790438431 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51790438431 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51790438431 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51790767964#1** |  |  | 40 | 5 |  |  |
| 51790767964 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51790767964 | Atomaton Validate PR / machinery | `api repos/:repo/compare/424b2ddbdd8a8b6296dbc14f3b03823ea36c3f6a...0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 2 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/statuses` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/compare/424b2ddbdd8a8b6296dbc14f3b03823ea36c3f6a...0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/statuses` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...0196f42084eac127b58f1062f1c934d08d637ae1` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51790767964 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51790966842#1** |  |  | 0 | 0 |  |  |
| **51790966801#1** |  |  | 7 | 0 |  |  |
| 51790966801 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/0196f42084eac127b58f1062f1c934d08d637ae1/check-runs` | 1 |  |  |  |
| 51790966801 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51790966801 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51790966801 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51790966801 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51790966801 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51790966801 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **51792940632#1** |  |  | 54 | 8 | 36 | 0 |
| 51792940632 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51792940632 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51792940632 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 17 |  |  |  |
| 51792940632 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51792940632 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51792940632 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51792940632 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51796728207#1** |  |  | 17 | 0 | 3 | 3 |
| 51796728207 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51796728207 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51796728207 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51796728207 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51796728207 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51796728207 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51796728207 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51796741731#1** |  |  | 14 | 1 |  |  |
| 51796741731 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/check-runs` | 2 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa5337941e3f5ffcae67f1fc89379a8121e106da...7b5baad5ad70e6811beea06dd0a4b58a5682f26f` | 1 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51796741731 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51797287857#1** |  |  | 36 | 5 |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/check-runs` | 2 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/statuses` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa5337941e3f5ffcae67f1fc89379a8121e106da...7b5baad5ad70e6811beea06dd0a4b58a5682f26f` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/check-runs` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/statuses` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...7b5baad5ad70e6811beea06dd0a4b58a5682f26f` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51797287857 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51797516683#1** |  |  | 7 | 0 |  |  |
| 51797516683 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51797516683 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51797516683 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51797516683 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/7b5baad5ad70e6811beea06dd0a4b58a5682f26f/check-runs` | 1 |  |  |  |
| 51797516683 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51797516683 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51797516683 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| **51797551533#1** |  |  | 10 | 2 |  |  |
| 51797551533 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51797551533 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51797551533 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51797551533 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51797551533 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
