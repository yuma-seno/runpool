# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 102 | 0% | 31 | 692 | 4 | 8.0 |
| Last 30 days | 242 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last year | 242 | 0% | 28 | 1,414 | 6 | 6.5 |
| All time | 242 | 0% | 28 | 1,414 | 6 | 6.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 242 |

## Last 7 days

49 sessions.

**Ran to an end without a report:** 12 of 49 sessions whose last run the core recorded as `completed` — 24.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**20,833,274 tokens** over 58 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 57 of 58 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 281,272 | 830,707 | 1,652,864 | 1,652,864 | 20,833,274 |
| messages per session | 29 | 95 | 131 | 131 | 1,954 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 16 | 32.7% |
| `reviewer` | 16 | 32.7% |
| `engineer` | 14 | 28.6% |
| `architect` | 3 | 6.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 262 | 11 | 4 | 4.2% |
| `read` | 68 | 2 | 0 | 2.9% |
| `grep` | 57 | 2 | 0 | 3.5% |
| `create_pr` | 28 | 9 | 0 | 32.1% |
| `fetch` | 27 | 4 | 0 | 14.8% |
| `edit` | 26 | 0 | 0 | 0% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `commit_and_push` | 23 | 0 | 0 | 0% |
| `check_merge_readiness` | 20 | 0 | 0 | 0% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 2 | 0 | 16.7% |
| `launch_sub_agent` | 12 | 3 | 0 | 25% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
| `list` | 8 | 0 | 0 | 0% |
| `list_workflow_runs` | 7 | 0 | 0 | 0% |
| `get_pr_diff` | 6 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 1 | 0 | 20% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 123 | 46.9% |
| `edit` | 53 | 20.2% |
| `open` | 49 | 18.7% |
| `verify` | 19 | 7.3% |
| `search` | 18 | 6.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 57.9% |
| `object-design` | 3 | 15.8% |
| `testing` | 3 | 15.8% |
| `pipeline-setup` | 1 | 5.3% |
| `web-search` | 1 | 5.3% |

## Last 30 days

123 sessions.

**Ran to an end without a report:** 16 of 123 sessions whose last run the core recorded as `completed` — 13%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,743 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 39% |
| `engineer` | 42 | 34.1% |
| `atomaton` | 28 | 22.8% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 650 | 30 | 10 | 4.6% |
| `read` | 236 | 9 | 1 | 3.8% |
| `grep` | 145 | 4 | 0 | 2.8% |
| `edit` | 121 | 5 | 0 | 4.1% |
| `create_pr` | 82 | 30 | 0 | 36.6% |
| `commit_and_push` | 64 | 3 | 0 | 4.7% |
| `check_merge_readiness` | 63 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `merge_pr` | 45 | 0 | 0 | 0% |
| `get_issue` | 39 | 0 | 0 | 0% |
| `fetch` | 36 | 5 | 0 | 13.9% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 1 | 0 | 10% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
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
| `japanese` | 12 | 60% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `pipeline-setup` | 1 | 5% |
| `web-search` | 1 | 5% |

## Last year

123 sessions.

**Ran to an end without a report:** 16 of 123 sessions whose last run the core recorded as `completed` — 13%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,743 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 39% |
| `engineer` | 42 | 34.1% |
| `atomaton` | 28 | 22.8% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 650 | 30 | 10 | 4.6% |
| `read` | 236 | 9 | 1 | 3.8% |
| `grep` | 145 | 4 | 0 | 2.8% |
| `edit` | 121 | 5 | 0 | 4.1% |
| `create_pr` | 82 | 30 | 0 | 36.6% |
| `commit_and_push` | 64 | 3 | 0 | 4.7% |
| `check_merge_readiness` | 63 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `merge_pr` | 45 | 0 | 0 | 0% |
| `get_issue` | 39 | 0 | 0 | 0% |
| `fetch` | 36 | 5 | 0 | 13.9% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 1 | 0 | 10% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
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
| `japanese` | 12 | 60% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `pipeline-setup` | 1 | 5% |
| `web-search` | 1 | 5% |

## All time

123 sessions.

**Ran to an end without a report:** 16 of 123 sessions whose last run the core recorded as `completed` — 13%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,743 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 39% |
| `engineer` | 42 | 34.1% |
| `atomaton` | 28 | 22.8% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 650 | 30 | 10 | 4.6% |
| `read` | 236 | 9 | 1 | 3.8% |
| `grep` | 145 | 4 | 0 | 2.8% |
| `edit` | 121 | 5 | 0 | 4.1% |
| `create_pr` | 82 | 30 | 0 | 36.6% |
| `commit_and_push` | 64 | 3 | 0 | 4.7% |
| `check_merge_readiness` | 63 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `merge_pr` | 45 | 0 | 0 | 0% |
| `get_issue` | 39 | 0 | 0 | 0% |
| `fetch` | 36 | 5 | 0 | 13.9% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `list` | 14 | 0 | 0 | 0% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 1 | 0 | 10% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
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
| `japanese` | 12 | 60% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `pipeline-setup` | 1 | 5% |
| `web-search` | 1 | 5% |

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
| **Atomaton Validate PR** | (all) | 164 |
| Atomaton Validate PR | `pr view` | 31 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Validate PR | `release download` | 14 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 13 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 12 |
| Atomaton Validate PR | `api repos/:repo/commits/220c5ad6f8246dc290d8486cdbda4aa25d1e8a21/check-runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/9edde3228f6008cc99247ce0ec1e8920150774b4/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/c9767a815efd271a4e517183df994cf6ee1c9e1e/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...220c5ad6f8246dc290d8486cdbda4aa25d1e8a21` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...776b001a7447023388b630f571807e0bd50a7613` | 4 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `issue comment` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...9edde3228f6008cc99247ce0ec1e8920150774b4` | 2 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Validate PR | `issue list` | 2 |
| Atomaton Validate PR | `label create` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...776b001a7447023388b630f571807e0bd50a7613` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `pr merge` | 1 |
| **Atomaton Patrol** | (all) | 113 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 50 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api graphql` | 10 |
| Atomaton Patrol | `run list` | 5 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/c9767a815efd271a4e517183df994cf6ee1c9e1e/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| **Atomaton Check** | (all) | 26 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 4 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Check | `pr view` | 4 |
| Atomaton Check | `run list` | 4 |
| Atomaton Check | `workflow run` | 4 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Check | `api repos/:repo/commits/220c5ad6f8246dc290d8486cdbda4aa25d1e8a21/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/9edde3228f6008cc99247ce0ec1e8920150774b4/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/c9767a815efd271a4e517183df994cf6ee1c9e1e/check-runs` | 1 |
| **Atomaton Update** | (all) | 16 |
| Atomaton Update | `pr list` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `api repos/:repo/statuses/776b001a7447023388b630f571807e0bd50a7613` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton Manual Comment** | (all) | 14 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton PR Entry** | (all) | 14 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton PR Entry | `pr view` | 3 |
| Atomaton PR Entry | `run list` | 3 |
| Atomaton PR Entry | `workflow run` | 3 |
| Atomaton PR Entry | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 3 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 357 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 05:00 | 10 | 181 | 18 | Atomaton Patrol: 93, Atomaton Validate PR: 52, Atomaton PR Closed: 7, Atomaton Check: 8, Atomaton Deploy Entry: 0, Atomaton Update: 18, Atomaton New Release: 3 |
| 2026-12-24 06:00 | 3 | 81 | 14 | Atomaton Patrol: 79, Atomaton New Release: 2 |
| 2026-12-24 07:00 | 3 | 81 | 14 | Atomaton Patrol: 79, Atomaton New Release: 2 |
| 2026-12-24 08:00 | 10 | 181 | 19 | Atomaton Patrol: 94, Atomaton Validate PR: 52, Atomaton PR Closed: 7, Atomaton Deploy Entry: 0, Atomaton Update: 18, Atomaton Check: 7, Atomaton New Release: 3 |
| 2026-12-24 09:00 | 15 | 219 | 24 | Atomaton Patrol: 95, Atomaton Validate PR: 80, Atomaton PR Closed: 7, Atomaton Check: 13, Atomaton Deploy Entry: 0, Atomaton New Release: 3, Atomaton Update: 17, Atomaton PR Entry: 4 |
| 2026-12-24 10:00 | 22 | 320 | 31 | Atomaton Patrol: 113, Atomaton Validate PR: 137, Atomaton PR Closed: 7, Atomaton PR Entry: 10, Atomaton Check: 20, Atomaton Update: 16, Atomaton Deploy Entry: 0, Atomaton New Release: 3, Atomaton Manual Comment: 14 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51562810666#1** |  |  | 16 | 0 |  |  |
| 51562810666 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51562810666 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `api repos/:repo/statuses/776b001a7447023388b630f571807e0bd50a7613` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51562810666 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51562866727#1** |  |  | 0 | 0 |  |  |
| **51562877858#1** |  |  | 18 | 1 |  |  |
| 51562877858 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51562877858 | Atomaton Validate PR / machinery | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...776b001a7447023388b630f571807e0bd50a7613` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 2 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...776b001a7447023388b630f571807e0bd50a7613` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51562877858 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51563162531#1** |  |  | 7 | 0 |  |  |
| 51563162531 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51563162531 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51563162531 | Atomaton Check / signal-validation | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 1 |  |  |  |
| 51563162531 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51563162531 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51563162531 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51563162531 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51563295299#1** |  |  | 5 | 0 |  |  |
| 51563295299 | Atomaton PR Entry / hand-off | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51563295299 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51563295299 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51563295299 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51563295299 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51563343220#1** |  |  | 9 | 1 |  |  |
| 51563343220 | Atomaton Validate PR / validate | `api repos/:repo/commits/9edde3228f6008cc99247ce0ec1e8920150774b4/check-runs` | 2 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51563343220 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51563290357#1** |  |  | 0 | 0 |  |  |
| **51563710957#1** |  |  | 35 | 3 |  |  |
| 51563710957 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51563710957 | Atomaton Validate PR / machinery | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...776b001a7447023388b630f571807e0bd50a7613` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 2 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/statuses` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...776b001a7447023388b630f571807e0bd50a7613` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/statuses` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...776b001a7447023388b630f571807e0bd50a7613` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563710957 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51563642394#1** |  |  | 6 | 0 |  |  |
| 51563642394 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51563642394 | Atomaton Check / signal-validation | `api repos/:repo/commits/9edde3228f6008cc99247ce0ec1e8920150774b4/check-runs` | 1 |  |  |  |
| 51563642394 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51563642394 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51563642394 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51563642394 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51564205178#1** |  |  | 0 | 0 |  |  |
| **51564204835#1** |  |  | 7 | 0 |  |  |
| 51564204835 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/776b001a7447023388b630f571807e0bd50a7613/check-runs` | 1 |  |  |  |
| 51564204835 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51564204835 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51564204835 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51564204835 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51564204835 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51564204835 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| **51564527611#1** |  |  | 23 | 3 |  |  |
| 51564527611 | Atomaton Validate PR / machinery | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...9edde3228f6008cc99247ce0ec1e8920150774b4` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `pr view` | 4 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/commits/9edde3228f6008cc99247ce0ec1e8920150774b4/check-runs` | 3 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...9edde3228f6008cc99247ce0ec1e8920150774b4` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `label create` | 1 |  |  |  |
| 51564527611 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| **51564727849#1** |  |  | 0 | 0 |  |  |
| **51564731685#1** |  |  | 5 | 0 |  |  |
| 51564731685 | Atomaton PR Entry / hand-off | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51564731685 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51564731685 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51564731685 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51564731685 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51564797454#1** |  |  | 14 | 1 |  |  |
| 51564797454 | Atomaton Validate PR / machinery | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...220c5ad6f8246dc290d8486cdbda4aa25d1e8a21` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `api repos/:repo/commits/220c5ad6f8246dc290d8486cdbda4aa25d1e8a21/check-runs` | 2 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...220c5ad6f8246dc290d8486cdbda4aa25d1e8a21` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51564797454 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51564932005#1** |  |  | 7 | 0 |  |  |
| 51564932005 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51564932005 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51564932005 | Atomaton Check / signal-validation | `api repos/:repo/commits/220c5ad6f8246dc290d8486cdbda4aa25d1e8a21/check-runs` | 1 |  |  |  |
| 51564932005 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51564932005 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51564932005 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51564932005 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51565629007#1** |  |  | 20 | 3 |  |  |
| 51565629007 | Atomaton Validate PR / machinery | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...220c5ad6f8246dc290d8486cdbda4aa25d1e8a21` | 1 |  |  |  |
| 51565629007 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `pr view` | 4 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/commits/220c5ad6f8246dc290d8486cdbda4aa25d1e8a21/check-runs` | 3 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...220c5ad6f8246dc290d8486cdbda4aa25d1e8a21` | 1 |  |  |  |
| 51565629007 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| **51566538487#1** |  |  | 46 | 0 | 45 | 1 |
| 51566538487 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51566538487 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 38 |  |  |  |
| 51566538487 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51566538487 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51566538487 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51566538487 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51568340359#1** |  |  | 14 | 1 |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51568340359 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51568386247#1** |  |  | 18 | 6 |  |  |
| 51568386247 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `api repos/:repo/commits/220c5ad6f8246dc290d8486cdbda4aa25d1e8a21/check-runs` | 2 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `api repos/:repo/compare/40bc7c40eb533b094af6cbbd22e3b42d8a0ff719...220c5ad6f8246dc290d8486cdbda4aa25d1e8a21` | 1 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| 51568386247 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
