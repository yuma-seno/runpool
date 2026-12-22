# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-22.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 234 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last 30 days | 234 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last year | 234 | 0% | 28 | 1,414 | 6 | 6.5 |
| All time | 234 | 0% | 28 | 1,414 | 6 | 6.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 234 |

## Last 7 days

119 sessions.

**Ran to an end without a report:** 14 of 119 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**37,292,371 tokens** over 122 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 120 of 122 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 186,999 | 609,086 | 1,652,864 | 1,992,511 | 37,292,371 |
| messages per session | 27 | 78 | 143 | 191 | 4,499 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 38.7% |
| `engineer` | 41 | 34.5% |
| `atomaton` | 27 | 22.7% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 132 | 4 | 0 | 3% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 60 | 0 | 0 | 0% |
| `merge_pr` | 44 | 0 | 0 | 0% |
| `request_close_issue` | 44 | 0 | 0 | 0% |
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

119 sessions.

**Ran to an end without a report:** 14 of 119 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**37,292,371 tokens** over 122 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 120 of 122 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 186,999 | 609,086 | 1,652,864 | 1,992,511 | 37,292,371 |
| messages per session | 27 | 78 | 143 | 191 | 4,499 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 38.7% |
| `engineer` | 41 | 34.5% |
| `atomaton` | 27 | 22.7% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 132 | 4 | 0 | 3% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 60 | 0 | 0 | 0% |
| `merge_pr` | 44 | 0 | 0 | 0% |
| `request_close_issue` | 44 | 0 | 0 | 0% |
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

119 sessions.

**Ran to an end without a report:** 14 of 119 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**37,292,371 tokens** over 122 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 120 of 122 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 186,999 | 609,086 | 1,652,864 | 1,992,511 | 37,292,371 |
| messages per session | 27 | 78 | 143 | 191 | 4,499 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 38.7% |
| `engineer` | 41 | 34.5% |
| `atomaton` | 27 | 22.7% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 132 | 4 | 0 | 3% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 60 | 0 | 0 | 0% |
| `merge_pr` | 44 | 0 | 0 | 0% |
| `request_close_issue` | 44 | 0 | 0 | 0% |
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

119 sessions.

**Ran to an end without a report:** 14 of 119 sessions whose last run the core recorded as `completed` — 11.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**37,292,371 tokens** over 122 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 120 of 122 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 186,999 | 609,086 | 1,652,864 | 1,992,511 | 37,292,371 |
| messages per session | 27 | 78 | 143 | 191 | 4,499 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 38.7% |
| `engineer` | 41 | 34.5% |
| `atomaton` | 27 | 22.7% |
| `architect` | 5 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 29 | 9 | 4.7% |
| `read` | 217 | 9 | 1 | 4.1% |
| `grep` | 132 | 4 | 0 | 3% |
| `edit` | 120 | 5 | 0 | 4.2% |
| `create_pr` | 81 | 30 | 0 | 37% |
| `commit_and_push` | 62 | 3 | 0 | 4.8% |
| `check_merge_readiness` | 60 | 0 | 0 | 0% |
| `merge_pr` | 44 | 0 | 0 | 0% |
| `request_close_issue` | 44 | 0 | 0 | 0% |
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

## GitHub API calls

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Manual Comment** | (all) | 124 |
| Atomaton Manual Comment | `api graphql` | 26 |
| Atomaton Manual Comment | `run list` | 24 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 20 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 17 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 11 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts/:n/zip` | 10 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Manual Comment | `label create` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts` | 1 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-129` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments` | 1 |
| Atomaton Manual Comment | `pr list` | 1 |
| **Atomaton Patrol** | (all) | 57 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 22 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `run list` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `api graphql` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 1 |
| **Atomaton Run Watch** | (all) | 42 |
| Atomaton Run Watch | `run list` | 12 |
| Atomaton Run Watch | `api graphql` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 5 |
| Atomaton Run Watch | `api rate_limit` | 4 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Run Watch | `label create` | 2 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| **Atomaton PR Closed** | (all) | 8 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/46e33bf5a11325376a513aa48e6d2e3bfdb19bf7/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 233 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 04:00 | 3 | 35 | Atomaton Patrol: 27, Atomaton PR Closed: 8, Atomaton Deploy Entry: 0 |
| 2026-12-22 05:00 | 7 | 198 | Atomaton New Release: 2, Atomaton Manual Comment: 124, Atomaton Run Watch: 42, Atomaton Patrol: 30 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **50978785218#1** |  |  | 2 |  |
| 50978785218 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 50978785218 | Atomaton New Release / notify | `issue list` | 1 |  |
| **50979023068#1** |  |  | 11 |  |
| 50979023068 | Atomaton Manual Comment / parse | `run list` | 4 |  |
| 50979023068 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 50979023068 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 50979023068 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 50979023068 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| **50977913332#1** |  |  | 18 | 5 |
| 50977913332 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 50977913332 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 50977913332 | Atomaton Run Watch / watch | `run list` | 4 |  |
| 50977913332 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 50977913332 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 2 |  |
| 50977913332 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 50977913332 | Atomaton Run Watch / watch | `label create` | 1 |  |
| **50976919761#1** |  |  | 10 |  |
| 50976919761 | Atomaton Manual Comment / parse | `run list` | 4 |  |
| 50976919761 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 50976919761 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 50976919761 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| **50976931019#1** |  |  | 103 | 31 |
| 50976931019 | Atomaton Manual Comment / run | `api graphql` | 26 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 15 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 14 |  |
| 50976931019 | Atomaton Manual Comment / run | `run list` | 12 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/actions/artifacts/:n/zip` | 10 |  |
| 50976931019 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 50976931019 | Atomaton Manual Comment / run | `label create` | 2 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 1 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-129` | 1 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 50976931019 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments` | 1 |  |
| 50976931019 | Atomaton Manual Comment / run | `pr list` | 1 |  |
| 50976931019 | Atomaton Manual Comment / parse | `run list` | 4 |  |
| 50976931019 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 50976931019 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 50976931019 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 50976931019 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| **50977594766#1** |  |  | 30 | 0 |
| 50977594766 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 12 |  |
| 50977594766 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 50977594766 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 50977594766 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 50977594766 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 50977594766 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 50977594766 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 50977594766 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 50977594766 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **50976984098#1** |  |  | 24 | 5 |
| 50976984098 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 50976984098 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 50976984098 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 50976984098 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 50976984098 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 50976984098 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 50976984098 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 50976984098 | Atomaton Run Watch / watch | `label create` | 1 |  |
| **50972913115#1** |  |  | 27 | 0 |
| 50972913115 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 10 |  |
| 50972913115 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 50972913115 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 50972913115 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 50972913115 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 50972913115 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 50972913115 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 50972913115 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **50970973282#1** |  |  | 8 |  |
| 50970973282 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |
| 50970973282 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |
| 50970973282 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |
| 50970973282 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 50970973282 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/46e33bf5a11325376a513aa48e6d2e3bfdb19bf7/check-runs` | 1 |  |
| 50970973282 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |
| 50970973282 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |
| **50970974773#1** |  |  | 0 |  |
