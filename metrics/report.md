# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-22.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 240 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last 30 days | 240 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last year | 240 | 0% | 28 | 1,414 | 6 | 6.5 |
| All time | 240 | 0% | 28 | 1,414 | 6 | 6.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 240 |

## Last 7 days

122 sessions.

**Ran to an end without a report:** 15 of 122 sessions whose last run the core recorded as `completed` — 12.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,700 |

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
| `merge_pr` | 45 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 0 | 0 | 0% |
| `get_issue` | 38 | 0 | 0 | 0% |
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

## Last 30 days

122 sessions.

**Ran to an end without a report:** 15 of 122 sessions whose last run the core recorded as `completed` — 12.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,700 |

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
| `merge_pr` | 45 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 0 | 0 | 0% |
| `get_issue` | 38 | 0 | 0 | 0% |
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

**Ran to an end without a report:** 15 of 122 sessions whose last run the core recorded as `completed` — 12.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,700 |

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
| `merge_pr` | 45 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 0 | 0 | 0% |
| `get_issue` | 38 | 0 | 0 | 0% |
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

**Ran to an end without a report:** 15 of 122 sessions whose last run the core recorded as `completed` — 12.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,428,689 tokens** over 126 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 124 of 126 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 39,428,689 |
| messages per session | 28 | 78 | 143 | 191 | 4,700 |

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
| `merge_pr` | 45 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 0 | 0 | 0% |
| `get_issue` | 38 | 0 | 0 | 0% |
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
| **Atomaton Runner** | (all) | 174 |
| Atomaton Runner | `api repos/:repo/actions/artifacts/:n/zip` | 62 |
| Atomaton Runner | `api graphql` | 19 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 17 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 16 |
| Atomaton Runner | `pr view` | 12 |
| Atomaton Runner | `run list` | 12 |
| Atomaton Runner | `api repos/:repo/commits/d61d87542d3f4b4ac2cca9792777de3b114ced67/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 6 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 2 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...d61d87542d3f4b4ac2cca9792777de3b114ced67` | 2 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Runner | `api repos/:repo/actions/artifacts` | 1 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Runner | `api repos/:repo/collaborators` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Runner | `api repos/:repo/issues/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr list` | 1 |
| **Atomaton Patrol** | (all) | 94 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 39 |
| Atomaton Patrol | `api graphql` | 11 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `run list` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 6 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/d61d87542d3f4b4ac2cca9792777de3b114ced67/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...d61d87542d3f4b4ac2cca9792777de3b114ced67` | 1 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Run Watch** | (all) | 25 |
| Atomaton Run Watch | `run list` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 4 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Run Watch | `api graphql` | 2 |
| Atomaton Run Watch | `api rate_limit` | 2 |
| Atomaton Run Watch | `api repos/:repo/commits/d61d87542d3f4b4ac2cca9792777de3b114ced67/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Run Watch | `label create` | 1 |
| Atomaton Run Watch | `pr view` | 1 |
| **Atomaton Validate PR** | (all) | 17 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 4 |
| Atomaton Validate PR | `pr view` | 2 |
| Atomaton Validate PR | `api graphql` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/d61d87542d3f4b4ac2cca9792777de3b114ced67/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| **Atomaton Manual Comment** | (all) | 16 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 328 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 12:00 | 10 | 520 | Atomaton Patrol: 60, Atomaton Check: 1, Atomaton PR Closed: 8, Atomaton Validate PR: 218, Atomaton Update: 224, Atomaton Deploy Entry: 0, Atomaton New Release: 3, Atomaton PR Entry: 6 |
| 2026-12-22 13:00 | 3 | 62 | Atomaton New Release: 2, Atomaton Patrol: 60 |
| 2026-12-22 14:00 | 3 | 62 | Atomaton Patrol: 60, Atomaton New Release: 2 |
| 2026-12-22 15:00 | 9 | 540 | Atomaton Runner: 281, Atomaton Check: 2, Atomaton Validate PR: 35, Atomaton Run Watch: 24, Atomaton Patrol: 60, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-22 16:00 | 9 | 331 | Atomaton Validate PR: 32, Atomaton Manual Comment: 16, Atomaton Patrol: 112, Atomaton New Release: 2, Atomaton Check: 2, Atomaton Runner: 167 |
| 2026-12-22 17:00 | 5 | 261 | Atomaton New Release: 2, Atomaton Runner: 174, Atomaton Validate PR: 17, Atomaton Run Watch: 25, Atomaton Patrol: 43 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **51097280615#1** |  |  | 136 | 50 |
| 51097280615 | Atomaton Manual Comment / parse | `run list` | 4 |  |
| 51097280615 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51097280615 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 51097280615 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51097280615 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/actions/artifacts/:n/zip` | 36 |  |
| 51097280615 | Atomaton Manual Comment / run | `api graphql` | 27 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 18 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 17 |  |
| 51097280615 | Atomaton Manual Comment / run | `run list` | 12 |  |
| 51097280615 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51097280615 | Atomaton Manual Comment / run | `label create` | 2 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-113` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `pr list` | 1 |  |
| 51097280615 | Atomaton Manual Comment / run | `workflow run` | 1 |  |
| **51090329963#1** |  |  | 30 | 0 |
| 51090329963 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51090329963 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51090329963 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51090329963 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51090329963 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51090329963 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51090329963 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51090329963 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51092027558#1** |  |  | 2 |  |
| 51092027558 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51092027558 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51083444121#1** |  |  | 30 | 0 |
| 51083444121 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51083444121 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51083444121 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51083444121 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51083444121 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51083444121 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51083444121 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51083444121 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51077151219#1** |  |  | 30 | 0 |
| 51077151219 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51077151219 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51077151219 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51077151219 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51077151219 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51077151219 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51077151219 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51077151219 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51078650726#1** |  |  | 2 |  |
| 51078650726 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51078650726 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51066066267#1** |  |  | 2 |  |
| 51066066267 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51066066267 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51070465365#1** |  |  | 30 | 0 |
| 51070465365 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51070465365 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51070465365 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51070465365 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51070465365 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51070465365 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51070465365 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51070465365 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51064610555#1** |  |  | 30 | 0 |
| 51064610555 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51064610555 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51064610555 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51064610555 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51064610555 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51064610555 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51064610555 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51064610555 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51058749496#1** |  |  | 30 | 0 |
| 51058749496 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51058749496 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51058749496 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51058749496 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51058749496 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51058749496 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51058749496 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51058749496 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51055712616#1** |  |  | 1 |  |
| 51055712616 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| **51056362297#1** |  |  | 8 |  |
| 51056362297 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51056362297 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 51056362297 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/2f36fa623bbc724b1245ba9baa07c7f28aa48c59/check-runs` | 1 |  |
| 51056362297 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |
| 51056362297 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |
| 51056362297 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51056362297 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |
| **51055420282#1** |  |  | 218 |  |
| 51055420282 | Atomaton Validate PR / machinery | `release download` | 2 |  |
| 51055420282 | Atomaton Validate PR / machinery | `api repos/:repo/compare/ec611067de0973b7dc627ab21ee9e117e0fac7db...2f36fa623bbc724b1245ba9baa07c7f28aa48c59` | 1 |  |
| 51055420282 | Atomaton Validate PR / machinery | `pr view` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `release download` | 178 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 15 |  |
| 51055420282 | Atomaton Validate PR / validate | `pr view` | 4 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/commits/2f36fa623bbc724b1245ba9baa07c7f28aa48c59/check-runs` | 2 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/compare/ec611067de0973b7dc627ab21ee9e117e0fac7db...2f36fa623bbc724b1245ba9baa07c7f28aa48c59` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `api repos/:repo/releases` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `issue comment` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `issue list` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| 51055420282 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| **51054992521#1** |  |  | 224 |  |
| 51054992521 | Atomaton Update / update | `release download` | 176 |  |
| 51054992521 | Atomaton Update / update | `pr view` | 30 |  |
| 51054992521 | Atomaton Update / update | `pr list` | 2 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/actions/runs` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/commits/2f36fa623bbc724b1245ba9baa07c7f28aa48c59/check-runs` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/compare/main...2f36fa623bbc724b1245ba9baa07c7f28aa48c59` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/releases` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |
| 51054992521 | Atomaton Update / update | `api repos/:repo/rules/branches/main` | 1 |  |
| 51054992521 | Atomaton Update / update | `api user` | 1 |  |
| 51054992521 | Atomaton Update / update | `issue list` | 1 |  |
| 51054992521 | Atomaton Update / update | `pr checks` | 1 |  |
| 51054992521 | Atomaton Update / update | `pr create` | 1 |  |
| 51054992521 | Atomaton Update / update | `pr merge` | 1 |  |
| **51056361339#1** |  |  | 0 |  |
| **51055363696#1** |  |  | 0 |  |
| **51054957577#1** |  |  | 3 |  |
| 51054957577 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51054957577 | Atomaton New Release / notify | `pr list` | 1 |  |
| 51054957577 | Atomaton New Release / notify | `workflow run` | 1 |  |
| **51052904274#1** |  |  | 30 | 0 |
| 51052904274 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51052904274 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51052904274 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51052904274 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51052904274 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51052904274 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51052904274 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51052904274 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51055376558#1** |  |  | 6 |  |
| 51055376558 | Atomaton PR Entry / hand-off | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51055376558 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51055376558 | Atomaton PR Entry / hand-off | `issue comment` | 1 |  |
| 51055376558 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |
| 51055376558 | Atomaton PR Entry / hand-off | `run list` | 1 |  |
| 51055376558 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |
| **51046727858#1** |  |  | 30 | 0 |
| 51046727858 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51046727858 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51046727858 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51046727858 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51046727858 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51046727858 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51046727858 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51046727858 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
