# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 121 | 0% | 32 | 692 | 4 | 8.0 |
| Last 30 days | 270 | 0% | 28 | 1,414 | 6 | 6.6 |
| Last year | 270 | 0% | 28 | 1,414 | 6 | 6.6 |
| All time | 270 | 0% | 28 | 1,414 | 6 | 6.6 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 270 |

## Last 7 days

47 sessions.

**Ran to an end without a report:** 10 of 47 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,850,984 tokens** over 73 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.6% of that prompt was served from cache**, over the 72 of 73 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 292,442 | 814,611 | 1,652,864 | 1,652,864 | 27,850,984 |
| messages per session | 44 | 101 | 164 | 164 | 2,302 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 16 | 34% |
| `engineer` | 14 | 29.8% |
| `reviewer` | 14 | 29.8% |
| `architect` | 3 | 6.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 286 | 8 | 5 | 2.8% |
| `read` | 81 | 2 | 0 | 2.5% |
| `grep` | 72 | 4 | 0 | 5.6% |
| `fetch` | 36 | 5 | 0 | 13.9% |
| `commit_and_push` | 32 | 0 | 0 | 0% |
| `edit` | 31 | 0 | 0 | 0% |
| `create_pr` | 28 | 7 | 0 | 25% |
| `check_merge_readiness` | 27 | 0 | 0 | 0% |
| `get_issue` | 27 | 0 | 0 | 0% |
| `load_skill` | 21 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `update_pr` | 11 | 2 | 0 | 18.2% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `list` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `get_check_runs` | 6 | 1 | 0 | 16.7% |
| `glob` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 139 | 48.6% |
| `edit` | 71 | 24.8% |
| `open` | 44 | 15.4% |
| `search` | 17 | 5.9% |
| `verify` | 15 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 61.9% |
| `object-design` | 3 | 14.3% |
| `testing` | 3 | 14.3% |
| `pipeline-setup` | 1 | 4.8% |
| `web-search` | 1 | 4.8% |

## Last 30 days

127 sessions.

**Ran to an end without a report:** 15 of 127 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**46,777,403 tokens** over 144 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 142 of 144 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 46,777,403 |
| messages per session | 28 | 95 | 164 | 191 | 5,227 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.6% |
| `engineer` | 44 | 34.6% |
| `atomaton` | 29 | 22.8% |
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

127 sessions.

**Ran to an end without a report:** 15 of 127 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**46,777,403 tokens** over 144 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 142 of 144 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 46,777,403 |
| messages per session | 28 | 95 | 164 | 191 | 5,227 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.6% |
| `engineer` | 44 | 34.6% |
| `atomaton` | 29 | 22.8% |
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

127 sessions.

**Ran to an end without a report:** 15 of 127 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**46,777,403 tokens** over 144 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 142 of 144 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 46,777,403 |
| messages per session | 28 | 95 | 164 | 191 | 5,227 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.6% |
| `engineer` | 44 | 34.6% |
| `atomaton` | 29 | 22.8% |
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

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 1458 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 300 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 186 |
| Atomaton Runner | `run list` | 183 |
| Atomaton Runner | `api graphql` | 174 |
| Atomaton Runner | `pr view` | 108 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 52 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 47 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 43 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 39 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 27 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 27 |
| Atomaton Runner | `api rate_limit` | 26 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 26 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 25 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 25 |
| Atomaton Runner | `workflow run` | 20 |
| Atomaton Runner | `pr list` | 17 |
| Atomaton Runner | `api repos/:repo/collaborators` | 15 |
| Atomaton Runner | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 9 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 8 |
| Atomaton Runner | `label create` | 8 |
| Atomaton Runner | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 7 |
| Atomaton Runner | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/main...6a24a0a4e6fb6c8b1b693690f027df257409371c` | 6 |
| Atomaton Runner | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/compare/main...b23a55bd68a237145ea19eded33234ef739ee388` | 5 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 4 |
| Atomaton Runner | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...a7920766c9a336db253815c9aa10c2368c1cad14` | 4 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...66fbc2b03ffdb7246cfee686945994e40f9bf4f7` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...6dc01975b8b73476900b444c760bcc828700978a` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...8ccd690f7b16148f0eb8b1639ef9b241bf07784a` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...bbc9ff4c98c1959ceb20760c1061352dbe5d6a95` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-113` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-158` | 2 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-113` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 2 |
| Atomaton Runner | `api repos/:repo/pulls` | 2 |
| Atomaton Runner | `api search/issues` | 2 |
| Atomaton Runner | `pr edit` | 2 |
| Atomaton Runner | `pr merge` | 2 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 1 |
| Atomaton Runner | `api repos/:repo/actions/workflows/release.yml/runs` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `pr create` | 1 |
| **Atomaton Manual Comment** | (all) | 378 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 88 |
| Atomaton Manual Comment | `run list` | 63 |
| Atomaton Manual Comment | `api graphql` | 60 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 46 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 19 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n` | 14 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 10 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments` | 8 |
| Atomaton Manual Comment | `api rate_limit` | 7 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/comments` | 7 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/reviews` | 7 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 6 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-113` | 5 |
| Atomaton Manual Comment | `pr list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 4 |
| Atomaton Manual Comment | `label create` | 4 |
| Atomaton Manual Comment | `workflow run` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 3 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues` | 2 |
| Atomaton Manual Comment | `issue comment` | 2 |
| Atomaton Manual Comment | `issue list` | 2 |
| Atomaton Manual Comment | `pr create` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Manual Comment | `issue create` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| **Atomaton Validate PR** | (all) | 375 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 63 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 36 |
| Atomaton Validate PR | `api graphql` | 34 |
| Atomaton Validate PR | `pr view` | 34 |
| Atomaton Validate PR | `run list` | 32 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 25 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 17 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 16 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 16 |
| Atomaton Validate PR | `workflow run` | 15 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 14 |
| Atomaton Validate PR | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 11 |
| Atomaton Validate PR | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 10 |
| Atomaton Validate PR | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 8 |
| Atomaton Validate PR | `workflow view` | 8 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `label create` | 1 |
| **Atomaton Patrol** | (all) | 222 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 101 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 36 |
| Atomaton Patrol | `api graphql` | 24 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 6 |
| Atomaton Patrol | `run list` | 5 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `pr view` | 3 |
| Atomaton Patrol | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Patrol | `label create` | 1 |
| **Atomaton Check** | (all) | 57 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 8 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 8 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 8 |
| Atomaton Check | `pr view` | 8 |
| Atomaton Check | `run list` | 8 |
| Atomaton Check | `workflow run` | 8 |
| Atomaton Check | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 1 |
| **Atomaton PR Closed** | (all) | 23 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 7 |
| Atomaton PR Closed | `api graphql` | 6 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton PR Closed | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 2515 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 14:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 15:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 16:00 | 10 | 184 | 20 | Atomaton Patrol: 96, Atomaton Validate PR: 53, Atomaton PR Closed: 7, Atomaton Check: 8, Atomaton Deploy Entry: 0, Atomaton Update: 17, Atomaton New Release: 3 |
| 2026-12-24 17:00 | 3 | 85 | 16 | Atomaton Patrol: 83, Atomaton New Release: 2 |
| 2026-12-24 18:00 | 37 | 1461 | 275 | Atomaton Patrol: 126, Atomaton Manual Comment: 363, Atomaton Validate PR: 216, Atomaton Runner: 709, Atomaton Check: 45, Atomaton New Release: 2 |
| 2026-12-24 19:00 | 42 | 1931 | 390 | Atomaton Validate PR: 275, Atomaton Check: 36, Atomaton Runner: 1238, Atomaton Patrol: 222, Atomaton Manual Comment: 135, Atomaton New Release: 2, Atomaton Deploy Entry: 0, Atomaton PR Closed: 23 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-24 14:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 15:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 16:00 | 4937 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 17:00 | 4934 / 5000 | 4977 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 18:00 | 4626 / 5000 | 4857 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 19:00 | 4395 / 5000 | 4784 / 5000 | 28 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51650888715#1** |  |  | 7 | 1 |  |  |
| 51650888715 | Atomaton Validate PR / validate | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 2 |  |  |  |
| 51650888715 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51650888715 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51650888715 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51650888715 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51650888715 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51650378586#1** |  |  | 119 | 25 | 51 | 12 |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 22 |  |  |  |
| 51650378586 | Atomaton Runner / run | `run list` | 18 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 13 |  |  |  |
| 51650378586 | Atomaton Runner / run | `pr view` | 12 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api graphql` | 11 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 4 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/compare/main...bbc9ff4c98c1959ceb20760c1061352dbe5d6a95` | 3 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51650378586 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51650378586 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 1 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51650378586 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **51651025106#1** |  |  | 8 | 1 |  |  |
| 51651025106 | Atomaton Validate PR / validate | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 2 |  |  |  |
| 51651025106 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51651025106 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51651025106 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51651025106 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51651025106 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51651025106 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51651119068#1** |  |  | 7 | 0 |  |  |
| 51651119068 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51651119068 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51651119068 | Atomaton Check / signal-validation | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 1 |  |  |  |
| 51651119068 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51651119068 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51651119068 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51651119068 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51651170369#1** |  |  | 37 | 6 |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 3 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51651170369 | Atomaton Validate PR / validate | `label create` | 1 |  |  |  |
| **51651511109#1** |  |  | 22 | 6 |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 2 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51651511109 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51651621334#1** |  |  | 154 | 27 | 42 | 23 |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 31 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api graphql` | 17 |  |  |  |
| 51651621334 | Atomaton Runner / run | `pr view` | 15 |  |  |  |
| 51651621334 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 8 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/commits/a7920766c9a336db253815c9aa10c2368c1cad14/check-runs` | 7 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 7 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/compare/main...a7920766c9a336db253815c9aa10c2368c1cad14` | 4 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 4 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 4 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-113` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 51651621334 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **51652083818#1** |  |  | 0 | 0 |  |  |
| **51652175706#1** |  |  | 14 | 1 |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51652175706 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51652232618#1** |  |  | 18 | 6 |  |  |
| 51652232618 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 2 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `api graphql` | 1 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51652232618 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51651947850#1** |  |  | 109 | 25 | 34 | 17 |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 23 |  |  |  |
| 51651947850 | Atomaton Runner / run | `run list` | 20 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api graphql` | 19 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 8 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 4 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 4 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/actions/workflows/release.yml/runs` | 1 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-113` | 1 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51651947850 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51651947850 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51651947850 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51652662439#1** |  |  | 8 | 1 |  |  |
| 51652662439 | Atomaton Validate PR / validate | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 2 |  |  |  |
| 51652662439 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51652662439 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51652662439 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51652662439 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51652662439 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51652662439 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51652744415#1** |  |  | 7 | 0 |  |  |
| 51652744415 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51652744415 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51652744415 | Atomaton Check / signal-validation | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 1 |  |  |  |
| 51652744415 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51652744415 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51652744415 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51652744415 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51653071570#1** |  |  | 0 | 0 |  |  |
| **51653089508#1** |  |  | 0 | 0 |  |  |
| **51653115047#1** |  |  | 38 | 10 |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 2 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51653115047 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51652407698#1** |  |  | 129 | 26 | 50 | 11 |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 16 |  |  |  |
| 51652407698 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 51652407698 | Atomaton Runner / run | `pr view` | 13 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api graphql` | 11 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 4 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/compare/main...6dc01975b8b73476900b444c760bcc828700978a` | 3 |  |  |  |
| 51652407698 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51652407698 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/commits/bbc9ff4c98c1959ceb20760c1061352dbe5d6a95/check-runs` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51652407698 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **51653580076#1** |  |  | 68 | 0 | 72 | 8 |
| 51653580076 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51653580076 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| 51653580076 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 59 |  |  |  |
| 51653580076 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 51653580076 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51653580076 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| **51653709856#1** |  |  | 23 | 2 |  |  |
| 51653709856 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51653709856 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/6dc01975b8b73476900b444c760bcc828700978a/check-runs` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51653709856 | Atomaton PR Closed / reinvoke-origin-agent | `api graphql` | 5 |  |  |  |
| 51653709856 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51653709856 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / reinvoke-origin-agent | `workflow run` | 1 |  |  |  |
| 51653709856 | Atomaton PR Closed / resolve-parent | `api graphql` | 1 |  |  |  |
| **51653972323#1** |  |  | 2 | 0 |  |  |
| 51653972323 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51653972323 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
