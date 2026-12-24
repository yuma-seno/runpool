# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 114 | 0% | 32 | 692 | 4 | 8.0 |
| Last 30 days | 263 | 0% | 28 | 1,414 | 6 | 6.6 |
| Last year | 263 | 0% | 28 | 1,414 | 6 | 6.6 |
| All time | 263 | 0% | 28 | 1,414 | 6 | 6.6 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 263 |

## Last 7 days

46 sessions.

**Ran to an end without a report:** 10 of 46 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**24,782,189 tokens** over 64 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.6% of that prompt was served from cache**, over the 63 of 64 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 306,429 | 830,707 | 1,652,864 | 1,652,864 | 24,782,189 |
| messages per session | 44 | 101 | 162 | 162 | 2,211 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 16 | 34.8% |
| `reviewer` | 14 | 30.4% |
| `engineer` | 13 | 28.3% |
| `architect` | 3 | 6.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 282 | 8 | 5 | 2.8% |
| `read` | 80 | 2 | 0 | 2.5% |
| `grep` | 71 | 4 | 0 | 5.6% |
| `fetch` | 36 | 5 | 0 | 13.9% |
| `commit_and_push` | 31 | 0 | 0 | 0% |
| `edit` | 31 | 0 | 0 | 0% |
| `create_pr` | 27 | 7 | 0 | 25.9% |
| `get_issue` | 27 | 0 | 0 | 0% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 9 | 0 | 0 | 0% |
| `update_pr` | 9 | 1 | 0 | 11.1% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 7 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 1 | 0 | 20% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 136 | 48.2% |
| `edit` | 70 | 24.8% |
| `open` | 44 | 15.6% |
| `search` | 17 | 6% |
| `verify` | 15 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 12 | 60% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `pipeline-setup` | 1 | 5% |
| `web-search` | 1 | 5% |

## Last 30 days

126 sessions.

**Ran to an end without a report:** 15 of 126 sessions whose last run the core recorded as `completed` — 11.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**43,708,608 tokens** over 135 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.8% of that prompt was served from cache**, over the 133 of 135 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 200,678 | 663,167 | 1,652,864 | 1,992,511 | 43,708,608 |
| messages per session | 28 | 95 | 162 | 191 | 5,136 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.9% |
| `engineer` | 43 | 34.1% |
| `atomaton` | 29 | 23% |
| `architect` | 5 | 4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 691 | 30 | 11 | 4.3% |
| `read` | 248 | 9 | 1 | 3.6% |
| `grep` | 162 | 6 | 0 | 3.7% |
| `edit` | 126 | 5 | 0 | 4% |
| `create_pr` | 87 | 30 | 0 | 34.5% |
| `commit_and_push` | 74 | 3 | 0 | 4.1% |
| `check_merge_readiness` | 69 | 0 | 0 | 0% |
| `merge_pr` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 0 | 0 | 0% |
| `fetch` | 45 | 6 | 0 | 13.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 21 | 0 | 0 | 0% |
| `get_pr_diff` | 20 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `update_pr` | 11 | 1 | 0 | 9.1% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 1 | 0 | 14.3% |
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
| `other` | 358 | 51.8% |
| `edit` | 165 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 61.9% |
| `object-design` | 3 | 14.3% |
| `testing` | 3 | 14.3% |
| `pipeline-setup` | 1 | 4.8% |
| `web-search` | 1 | 4.8% |

## Last year

126 sessions.

**Ran to an end without a report:** 15 of 126 sessions whose last run the core recorded as `completed` — 11.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**43,708,608 tokens** over 135 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.8% of that prompt was served from cache**, over the 133 of 135 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 200,678 | 663,167 | 1,652,864 | 1,992,511 | 43,708,608 |
| messages per session | 28 | 95 | 162 | 191 | 5,136 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.9% |
| `engineer` | 43 | 34.1% |
| `atomaton` | 29 | 23% |
| `architect` | 5 | 4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 691 | 30 | 11 | 4.3% |
| `read` | 248 | 9 | 1 | 3.6% |
| `grep` | 162 | 6 | 0 | 3.7% |
| `edit` | 126 | 5 | 0 | 4% |
| `create_pr` | 87 | 30 | 0 | 34.5% |
| `commit_and_push` | 74 | 3 | 0 | 4.1% |
| `check_merge_readiness` | 69 | 0 | 0 | 0% |
| `merge_pr` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 0 | 0 | 0% |
| `fetch` | 45 | 6 | 0 | 13.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 21 | 0 | 0 | 0% |
| `get_pr_diff` | 20 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `update_pr` | 11 | 1 | 0 | 9.1% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 1 | 0 | 14.3% |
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
| `other` | 358 | 51.8% |
| `edit` | 165 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 61.9% |
| `object-design` | 3 | 14.3% |
| `testing` | 3 | 14.3% |
| `pipeline-setup` | 1 | 4.8% |
| `web-search` | 1 | 4.8% |

## All time

126 sessions.

**Ran to an end without a report:** 15 of 126 sessions whose last run the core recorded as `completed` — 11.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**43,708,608 tokens** over 135 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.8% of that prompt was served from cache**, over the 133 of 135 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 200,678 | 663,167 | 1,652,864 | 1,992,511 | 43,708,608 |
| messages per session | 28 | 95 | 162 | 191 | 5,136 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 38.9% |
| `engineer` | 43 | 34.1% |
| `atomaton` | 29 | 23% |
| `architect` | 5 | 4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 691 | 30 | 11 | 4.3% |
| `read` | 248 | 9 | 1 | 3.6% |
| `grep` | 162 | 6 | 0 | 3.7% |
| `edit` | 126 | 5 | 0 | 4% |
| `create_pr` | 87 | 30 | 0 | 34.5% |
| `commit_and_push` | 74 | 3 | 0 | 4.1% |
| `check_merge_readiness` | 69 | 0 | 0 | 0% |
| `merge_pr` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 0 | 0 | 0% |
| `fetch` | 45 | 6 | 0 | 13.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 21 | 0 | 0 | 0% |
| `get_pr_diff` | 20 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `update_pr` | 11 | 1 | 0 | 9.1% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 1 | 0 | 14.3% |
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
| `other` | 358 | 51.8% |
| `edit` | 165 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 61.9% |
| `object-design` | 3 | 14.3% |
| `testing` | 3 | 14.3% |
| `pipeline-setup` | 1 | 4.8% |
| `web-search` | 1 | 4.8% |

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
| **Atomaton Runner** | (all) | 963 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 203 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 126 |
| Atomaton Runner | `run list` | 118 |
| Atomaton Runner | `api graphql` | 116 |
| Atomaton Runner | `pr view` | 69 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 31 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 30 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 30 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 26 |
| Atomaton Runner | `api rate_limit` | 18 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 17 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 17 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 16 |
| Atomaton Runner | `workflow run` | 16 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 15 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 15 |
| Atomaton Runner | `api repos/:repo/collaborators` | 11 |
| Atomaton Runner | `pr list` | 11 |
| Atomaton Runner | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/main...e34390973d1a0eb25d64bb445163d4e596a9ac7e` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Runner | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 5 |
| Atomaton Runner | `label create` | 5 |
| Atomaton Runner | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...66fbc2b03ffdb7246cfee686945994e40f9bf4f7` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...8ccd690f7b16148f0eb8b1639ef9b241bf07784a` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...a042f8eb93ace3568b7bd46a209990d0627de05f` | 3 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...6a24a0a4e6fb6c8b1b693690f027df257409371c` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-158` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `api search/issues` | 2 |
| Atomaton Runner | `pr edit` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-113` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-113` | 1 |
| Atomaton Runner | `api repos/:repo/pulls` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| **Atomaton Manual Comment** | (all) | 354 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 85 |
| Atomaton Manual Comment | `api graphql` | 63 |
| Atomaton Manual Comment | `run list` | 54 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 45 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 17 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n` | 10 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 9 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments` | 8 |
| Atomaton Manual Comment | `api rate_limit` | 7 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 6 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-113` | 5 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/comments` | 5 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/reviews` | 5 |
| Atomaton Manual Comment | `pr list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 4 |
| Atomaton Manual Comment | `label create` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 3 |
| Atomaton Manual Comment | `workflow run` | 3 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `issue comment` | 2 |
| Atomaton Manual Comment | `issue list` | 2 |
| Atomaton Manual Comment | `pr create` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Manual Comment | `issue create` | 1 |
| Atomaton Manual Comment | `issue view` | 1 |
| **Atomaton Validate PR** | (all) | 338 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 50 |
| Atomaton Validate PR | `pr view` | 31 |
| Atomaton Validate PR | `api graphql` | 30 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 28 |
| Atomaton Validate PR | `run list` | 28 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 24 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 18 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 17 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 15 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 15 |
| Atomaton Validate PR | `workflow run` | 15 |
| Atomaton Validate PR | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 10 |
| Atomaton Validate PR | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 10 |
| Atomaton Validate PR | `workflow view` | 9 |
| Atomaton Validate PR | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
| **Atomaton Patrol** | (all) | 140 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 87 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Patrol | `api graphql` | 10 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 5 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| **Atomaton Check** | (all) | 45 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 7 |
| Atomaton Check | `pr view` | 7 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 6 |
| Atomaton Check | `run list` | 6 |
| Atomaton Check | `workflow run` | 6 |
| Atomaton Check | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 3 |
| Atomaton Check | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 1842 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 14:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 15:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 16:00 | 10 | 184 | 20 | Atomaton Patrol: 96, Atomaton Validate PR: 53, Atomaton PR Closed: 7, Atomaton Check: 8, Atomaton Deploy Entry: 0, Atomaton Update: 17, Atomaton New Release: 3 |
| 2026-12-24 17:00 | 3 | 85 | 16 | Atomaton Patrol: 83, Atomaton New Release: 2 |
| 2026-12-24 18:00 | 37 | 1461 | 275 | Atomaton Patrol: 126, Atomaton Manual Comment: 363, Atomaton Validate PR: 216, Atomaton Runner: 709, Atomaton Check: 45, Atomaton New Release: 2 |
| 2026-12-24 19:00 | 12 | 435 | 82 | Atomaton Validate PR: 122, Atomaton Check: 0, Atomaton Runner: 254, Atomaton Patrol: 59 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-24 14:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 15:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 16:00 | 4937 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 17:00 | 4934 / 5000 | 4977 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 18:00 | 4626 / 5000 | 4857 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 19:00 | 4506 / 5000 | 4834 / 5000 | 28 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51647716390#1** |  |  | 7 | 0 |  |  |
| 51647716390 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51647716390 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51647716390 | Atomaton Check / signal-validation | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 1 |  |  |  |
| 51647716390 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51647716390 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51647716390 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51647716390 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51647784621#1** |  |  | 24 | 5 |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 2 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51647784621 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51648022873#1** |  |  | 8 | 1 |  |  |
| 51648022873 | Atomaton Validate PR / validate | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 2 |  |  |  |
| 51648022873 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51648022873 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51648022873 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51648022873 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51648022873 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51648022873 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51648127320#1** |  |  | 7 | 0 |  |  |
| 51648127320 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51648127320 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51648127320 | Atomaton Check / signal-validation | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 1 |  |  |  |
| 51648127320 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51648127320 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51648127320 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51648127320 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51648117394#1** |  |  | 22 | 6 |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 2 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51648117394 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51648310121#1** |  |  | 7 | 1 |  |  |
| 51648310121 | Atomaton Validate PR / validate | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 2 |  |  |  |
| 51648310121 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51648310121 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51648310121 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51648310121 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51648310121 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51647888823#1** |  |  | 141 | 31 | 60 | 22 |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 28 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 51647888823 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api graphql` | 14 |  |  |  |
| 51647888823 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 6 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 5 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/compare/main...66fbc2b03ffdb7246cfee686945994e40f9bf4f7` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 1 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51647888823 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51647888823 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51647888823 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51648458457#1** |  |  | 23 | 6 |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 2 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51648458457 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51648978974#1** |  |  | 8 | 1 |  |  |
| 51648978974 | Atomaton Validate PR / validate | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 2 |  |  |  |
| 51648978974 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51648978974 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51648978974 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51648978974 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51648978974 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51648978974 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51648214944#1** |  |  | 126 | 30 | 61 | 19 |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api graphql` | 14 |  |  |  |
| 51648214944 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 51648214944 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/commits/8ccd690f7b16148f0eb8b1639ef9b241bf07784a/check-runs` | 5 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api rate_limit` | 4 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/compare/main...8ccd690f7b16148f0eb8b1639ef9b241bf07784a` | 3 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api search/issues` | 2 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 51648214944 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **51649072818#1** |  |  | 0 | 0 |  |  |
| **51649118273#1** |  |  | 7 | 1 |  |  |
| 51649118273 | Atomaton Validate PR / validate | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 2 |  |  |  |
| 51649118273 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51649118273 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51649118273 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51649118273 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649118273 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51649160911#1** |  |  | 7 | 1 |  |  |
| 51649160911 | Atomaton Validate PR / validate | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 2 |  |  |  |
| 51649160911 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51649160911 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51649160911 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51649160911 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649160911 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51648362871#1** |  |  | 128 | 26 | 56 | 14 |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 28 |  |  |  |
| 51648362871 | Atomaton Runner / run | `run list` | 18 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api graphql` | 10 |  |  |  |
| 51648362871 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 6 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 3 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 3 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 3 |  |  |  |
| 51648362871 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/compare/main...6a24a0a4e6fb6c8b1b693690f027df257409371c` | 2 |  |  |  |
| 51648362871 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51648362871 | Atomaton Runner / run | `api repos/:repo/commits/66fbc2b03ffdb7246cfee686945994e40f9bf4f7/check-runs` | 1 |  |  |  |
| 51648362871 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **51649195787#1** |  |  | 59 | 0 | 47 | 3 |
| 51649195787 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51649195787 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 42 |  |  |  |
| 51649195787 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 51649195787 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51649195787 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51649195787 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51649195787 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51649333687#1** |  |  | 8 | 1 |  |  |
| 51649333687 | Atomaton Validate PR / validate | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 2 |  |  |  |
| 51649333687 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51649333687 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51649333687 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649333687 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51649333687 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51649333687 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51649484882#1** |  |  | 7 | 1 |  |  |
| 51649484882 | Atomaton Validate PR / validate | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 2 |  |  |  |
| 51649484882 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51649484882 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51649484882 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51649484882 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649484882 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51649477178#1** |  |  | 39 | 10 |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/commits/6a24a0a4e6fb6c8b1b693690f027df257409371c/check-runs` | 2 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649477178 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51649535257#1** |  |  | 7 | 1 |  |  |
| 51649535257 | Atomaton Validate PR / validate | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 2 |  |  |  |
| 51649535257 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51649535257 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51649535257 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51649535257 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649535257 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51649826911#1** |  |  | 39 | 10 |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/commits/b23a55bd68a237145ea19eded33234ef739ee388/check-runs` | 2 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51649826911 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
