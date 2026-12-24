# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 98 | 0% | 32 | 692 | 4 | 8.3 |
| Last 30 days | 247 | 0% | 28 | 1,414 | 6 | 6.5 |
| Last year | 247 | 0% | 28 | 1,414 | 6 | 6.5 |
| All time | 247 | 0% | 28 | 1,414 | 6 | 6.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 247 |

## Last 7 days

43 sessions.

**Ran to an end without a report:** 10 of 43 sessions whose last run the core recorded as `completed` — 23.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**21,131,629 tokens** over 56 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 55 of 56 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 292,442 | 830,707 | 1,652,864 | 1,652,864 | 21,131,629 |
| messages per session | 36 | 96 | 157 | 157 | 1,902 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 15 | 34.9% |
| `reviewer` | 13 | 30.2% |
| `engineer` | 12 | 27.9% |
| `architect` | 3 | 7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 248 | 8 | 4 | 3.2% |
| `read` | 70 | 2 | 0 | 2.9% |
| `grep` | 58 | 2 | 0 | 3.4% |
| `fetch` | 31 | 4 | 0 | 12.9% |
| `edit` | 27 | 0 | 0 | 0% |
| `get_issue` | 26 | 0 | 0 | 0% |
| `commit_and_push` | 23 | 0 | 0 | 0% |
| `create_pr` | 23 | 7 | 0 | 30.4% |
| `check_merge_readiness` | 19 | 0 | 0 | 0% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `request_close_issue` | 15 | 0 | 0 | 0% |
| `merge_pr` | 12 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `list` | 8 | 0 | 0 | 0% |
| `get_pr_diff` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 7 | 0 | 0 | 0% |
| `get_job_log` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 1 | 0 | 16.7% |
| `get_check_runs` | 5 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 117 | 47.2% |
| `edit` | 55 | 22.2% |
| `open` | 44 | 17.7% |
| `search` | 17 | 6.9% |
| `verify` | 15 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 57.9% |
| `object-design` | 3 | 15.8% |
| `testing` | 3 | 15.8% |
| `pipeline-setup` | 1 | 5.3% |
| `web-search` | 1 | 5.3% |

## Last 30 days

123 sessions.

**Ran to an end without a report:** 15 of 123 sessions whose last run the core recorded as `completed` — 12.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**40,058,048 tokens** over 127 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 125 of 127 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 40,058,048 |
| messages per session | 28 | 94 | 157 | 191 | 4,827 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 39% |
| `engineer` | 42 | 34.1% |
| `atomaton` | 28 | 22.8% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 657 | 30 | 10 | 4.6% |
| `read` | 238 | 9 | 1 | 3.8% |
| `grep` | 149 | 4 | 0 | 2.7% |
| `edit` | 122 | 5 | 0 | 4.1% |
| `create_pr` | 83 | 30 | 0 | 36.1% |
| `commit_and_push` | 66 | 3 | 0 | 4.5% |
| `check_merge_readiness` | 65 | 0 | 0 | 0% |
| `merge_pr` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `fetch` | 40 | 5 | 0 | 12.5% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 0 | 0 | 0% |
| `write` | 18 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `list` | 14 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 1 | 0 | 10% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `update_pr` | 8 | 1 | 0 | 12.5% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `get_job_log` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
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
| `other` | 339 | 51.6% |
| `edit` | 150 | 22.8% |
| `open` | 79 | 12% |
| `verify` | 47 | 7.2% |
| `search` | 42 | 6.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 12 | 60% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `pipeline-setup` | 1 | 5% |
| `web-search` | 1 | 5% |

## Last year

123 sessions.

**Ran to an end without a report:** 15 of 123 sessions whose last run the core recorded as `completed` — 12.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**40,058,048 tokens** over 127 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 125 of 127 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 40,058,048 |
| messages per session | 28 | 94 | 157 | 191 | 4,827 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 39% |
| `engineer` | 42 | 34.1% |
| `atomaton` | 28 | 22.8% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 657 | 30 | 10 | 4.6% |
| `read` | 238 | 9 | 1 | 3.8% |
| `grep` | 149 | 4 | 0 | 2.7% |
| `edit` | 122 | 5 | 0 | 4.1% |
| `create_pr` | 83 | 30 | 0 | 36.1% |
| `commit_and_push` | 66 | 3 | 0 | 4.5% |
| `check_merge_readiness` | 65 | 0 | 0 | 0% |
| `merge_pr` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `fetch` | 40 | 5 | 0 | 12.5% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 0 | 0 | 0% |
| `write` | 18 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `list` | 14 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 1 | 0 | 10% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `update_pr` | 8 | 1 | 0 | 12.5% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `get_job_log` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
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
| `other` | 339 | 51.6% |
| `edit` | 150 | 22.8% |
| `open` | 79 | 12% |
| `verify` | 47 | 7.2% |
| `search` | 42 | 6.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 12 | 60% |
| `object-design` | 3 | 15% |
| `testing` | 3 | 15% |
| `pipeline-setup` | 1 | 5% |
| `web-search` | 1 | 5% |

## All time

123 sessions.

**Ran to an end without a report:** 15 of 123 sessions whose last run the core recorded as `completed` — 12.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**40,058,048 tokens** over 127 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 125 of 127 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 193,763 | 631,398 | 1,652,864 | 1,992,511 | 40,058,048 |
| messages per session | 28 | 94 | 157 | 191 | 4,827 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 39% |
| `engineer` | 42 | 34.1% |
| `atomaton` | 28 | 22.8% |
| `architect` | 5 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 657 | 30 | 10 | 4.6% |
| `read` | 238 | 9 | 1 | 3.8% |
| `grep` | 149 | 4 | 0 | 2.7% |
| `edit` | 122 | 5 | 0 | 4.1% |
| `create_pr` | 83 | 30 | 0 | 36.1% |
| `commit_and_push` | 66 | 3 | 0 | 4.5% |
| `check_merge_readiness` | 65 | 0 | 0 | 0% |
| `merge_pr` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 0 | 0 | 0% |
| `fetch` | 40 | 5 | 0 | 12.5% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 0 | 0 | 0% |
| `write` | 18 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 3 | 0 | 20% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `list` | 14 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 1 | 0 | 10% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `update_pr` | 8 | 1 | 0 | 12.5% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `get_job_log` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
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
| `other` | 339 | 51.6% |
| `edit` | 150 | 22.8% |
| `open` | 79 | 12% |
| `verify` | 47 | 7.2% |
| `search` | 42 | 6.4% |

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
| **Atomaton Validate PR** | (all) | 116 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Validate PR | `pr view` | 11 |
| Atomaton Validate PR | `api graphql` | 10 |
| Atomaton Validate PR | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 10 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 9 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 9 |
| Atomaton Validate PR | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 8 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 7 |
| Atomaton Validate PR | `workflow run` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `issue comment` | 1 |
| **Atomaton Patrol** | (all) | 55 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Patrol | `api graphql` | 10 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| **Atomaton Manual Comment** | (all) | 9 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |

Total: 180 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 13:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 14:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 15:00 | 3 | 84 | 16 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2026-12-24 16:00 | 10 | 184 | 20 | Atomaton Patrol: 96, Atomaton Validate PR: 53, Atomaton PR Closed: 7, Atomaton Check: 8, Atomaton Deploy Entry: 0, Atomaton Update: 17, Atomaton New Release: 3 |
| 2026-12-24 17:00 | 3 | 85 | 16 | Atomaton Patrol: 83, Atomaton New Release: 2 |
| 2026-12-24 18:00 | 11 | 142 | 23 | Atomaton Patrol: 17, Atomaton Manual Comment: 9, Atomaton Validate PR: 116 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-24 13:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 14:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 15:00 | unknown | unknown | unknown | unknown | unknown | unknown |
| 2026-12-24 16:00 | 4937 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 17:00 | 4934 / 5000 | 4977 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-24 18:00 | 4992 / 5000 | 4995 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51622314964#1** |  |  | 18 | 1 |  |  |
| 51622314964 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51622314964 | Atomaton Validate PR / machinery | `api repos/:repo/compare/382980b95386c19a6dd4466e0c322b9f1eddf8d1...fa5302e3c8ae20e6b90bfd951b53129e90c52766` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/check-runs` | 2 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `api repos/:repo/compare/382980b95386c19a6dd4466e0c322b9f1eddf8d1...fa5302e3c8ae20e6b90bfd951b53129e90c52766` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51622314964 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51622505234#1** |  |  | 8 | 0 |  |  |
| 51622505234 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/check-runs` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51622505234 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51622917740#1** |  |  | 35 | 3 |  |  |
| 51622917740 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51622917740 | Atomaton Validate PR / machinery | `api repos/:repo/compare/382980b95386c19a6dd4466e0c322b9f1eddf8d1...fa5302e3c8ae20e6b90bfd951b53129e90c52766` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/check-runs` | 2 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/statuses` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/compare/382980b95386c19a6dd4466e0c322b9f1eddf8d1...fa5302e3c8ae20e6b90bfd951b53129e90c52766` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/check-runs` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/statuses` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...fa5302e3c8ae20e6b90bfd951b53129e90c52766` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51622917740 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51623200603#1** |  |  | 7 | 0 |  |  |
| 51623200603 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51623200603 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/fa5302e3c8ae20e6b90bfd951b53129e90c52766/check-runs` | 1 |  |  |  |
| 51623200603 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51623200603 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51623200603 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51623200603 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51623200603 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **51623200420#1** |  |  | 0 | 0 |  |  |
| **51625593844#1** |  |  | 52 | 8 | 32 | 1 |
| 51625593844 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51625593844 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 16 |  |  |  |
| 51625593844 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51625593844 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51625593844 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51625593844 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51625593844 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51630539432#1** |  |  | 45 | 8 | 5 | 3 |
| 51630539432 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51630539432 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51630539432 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51630539432 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51630539432 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51630539432 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51630539432 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51630539432 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51631592336#1** |  |  | 2 | 0 |  |  |
| 51631592336 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51631592336 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51635242755#1** |  |  | 38 | 8 | 6 | 0 |
| 51635242755 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51635242755 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51635242755 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51635242755 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51635242755 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51635242755 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51635242755 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51640207906#1** |  |  | 17 | 0 | 3 | 2 |
| 51640207906 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51640207906 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51640207906 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51640207906 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51640207906 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51640207906 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51640207906 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51640694934#1** |  |  | 9 | 1 |  |  |
| 51640694934 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51640694934 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51640694934 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51640694934 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51640694934 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51641300895#1** |  |  | 8 | 1 |  |  |
| 51641300895 | Atomaton Validate PR / validate | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 2 |  |  |  |
| 51641300895 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51641300895 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51641300895 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51641300895 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51641300895 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51641300895 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51641746274#1** |  |  | 24 | 5 |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 2 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51641746274 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51641985936#1** |  |  | 8 | 1 |  |  |
| 51641985936 | Atomaton Validate PR / validate | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 2 |  |  |  |
| 51641985936 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51641985936 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51641985936 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51641985936 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51641985936 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51641985936 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51642297681#1** |  |  | 7 | 1 |  |  |
| 51642297681 | Atomaton Validate PR / validate | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 2 |  |  |  |
| 51642297681 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51642297681 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51642297681 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51642297681 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51642297681 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51642479749#1** |  |  | 8 | 1 |  |  |
| 51642479749 | Atomaton Validate PR / validate | `api repos/:repo/commits/a042f8eb93ace3568b7bd46a209990d0627de05f/check-runs` | 2 |  |  |  |
| 51642479749 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51642479749 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51642479749 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51642479749 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51642479749 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51642479749 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51642832762#1** |  |  | 8 | 1 |  |  |
| 51642832762 | Atomaton Validate PR / validate | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 2 |  |  |  |
| 51642832762 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51642832762 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51642832762 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51642832762 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51642832762 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51642832762 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51642970293#1** |  |  | 7 | 1 |  |  |
| 51642970293 | Atomaton Validate PR / validate | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 2 |  |  |  |
| 51642970293 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51642970293 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51642970293 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51642970293 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51642970293 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51643015323#1** |  |  | 7 | 1 |  |  |
| 51643015323 | Atomaton Validate PR / validate | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 2 |  |  |  |
| 51643015323 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51643015323 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51643015323 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51643015323 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51643015323 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51643372135#1** |  |  | 39 | 10 |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/commits/e34390973d1a0eb25d64bb445163d4e596a9ac7e/check-runs` | 2 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51643372135 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
