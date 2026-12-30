# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-30.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 51 | 0% | 46 | 572 | 5 | 7.5 |
| Last 30 days | 294 | 0% | 30 | 1,414 | 6 | 6.8 |
| Last year | 294 | 0% | 30 | 1,414 | 6 | 6.8 |
| All time | 294 | 0% | 30 | 1,414 | 6 | 6.8 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 294 |

## Last 7 days

22 sessions.

**Ran to an end without a report:** 3 of 22 sessions whose last run the core recorded as `completed` — 13.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**17,442,949 tokens** over 34 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 33 of 34 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 339,742 | 886,685 | 2,174,418 | 2,174,418 | 17,442,949 |
| messages per session | 71 | 150 | 164 | 164 | 1,648 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 8 | 36.4% |
| `atomaton` | 7 | 31.8% |
| `engineer` | 6 | 27.3% |
| `architect` | 1 | 4.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 149 | 0 | 0 | 0% |
| `bash` | 147 | 3 | 3 | 2% |
| `grep` | 80 | 3 | 0 | 3.8% |
| `fetch` | 48 | 1 | 0 | 2.1% |
| `check_merge_readiness` | 25 | 0 | 0 | 0% |
| `load_skill` | 22 | 0 | 0 | 0% |
| `commit_and_push` | 19 | 0 | 0 | 0% |
| `edit` | 13 | 2 | 0 | 15.4% |
| `get_issue_comments` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_pr` | 11 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `get_issue` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 1 | 0 | 16.7% |
| `get_pr_diff` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 92 | 62.6% |
| `edit` | 45 | 30.6% |
| `open` | 8 | 5.4% |
| `search` | 2 | 1.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 17 | 77.3% |
| `object-design` | 2 | 9.1% |
| `testing` | 2 | 9.1% |
| `invariant-shape` | 1 | 4.5% |

## Last 30 days

140 sessions.

**Ran to an end without a report:** 17 of 140 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**56,871,638 tokens** over 160 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 157 of 160 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 227,747 | 814,611 | 2,018,215 | 2,174,418 | 56,871,638 |
| messages per session | 32 | 96 | 164 | 191 | 6,110 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 54 | 38.6% |
| `engineer` | 47 | 33.6% |
| `atomaton` | 33 | 23.6% |
| `architect` | 6 | 4.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 763 | 32 | 12 | 4.2% |
| `read` | 366 | 9 | 1 | 2.5% |
| `grep` | 208 | 7 | 0 | 3.4% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 92 | 30 | 0 | 32.6% |
| `check_merge_readiness` | 85 | 0 | 0 | 0% |
| `commit_and_push` | 81 | 3 | 0 | 3.7% |
| `fetch` | 79 | 6 | 0 | 7.6% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 45 | 0 | 0 | 0% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_issue_comments` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_check_runs` | 12 | 1 | 0 | 8.3% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 411 | 53.9% |
| `edit` | 181 | 23.7% |
| `open` | 81 | 10.6% |
| `verify` | 47 | 6.2% |
| `search` | 43 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 72.7% |
| `object-design` | 3 | 9.1% |
| `testing` | 3 | 9.1% |
| `invariant-shape` | 1 | 3% |
| `pipeline-setup` | 1 | 3% |
| `web-search` | 1 | 3% |

## Last year

140 sessions.

**Ran to an end without a report:** 17 of 140 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**56,871,638 tokens** over 160 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 157 of 160 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 227,747 | 814,611 | 2,018,215 | 2,174,418 | 56,871,638 |
| messages per session | 32 | 96 | 164 | 191 | 6,110 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 54 | 38.6% |
| `engineer` | 47 | 33.6% |
| `atomaton` | 33 | 23.6% |
| `architect` | 6 | 4.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 763 | 32 | 12 | 4.2% |
| `read` | 366 | 9 | 1 | 2.5% |
| `grep` | 208 | 7 | 0 | 3.4% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 92 | 30 | 0 | 32.6% |
| `check_merge_readiness` | 85 | 0 | 0 | 0% |
| `commit_and_push` | 81 | 3 | 0 | 3.7% |
| `fetch` | 79 | 6 | 0 | 7.6% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 45 | 0 | 0 | 0% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_issue_comments` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_check_runs` | 12 | 1 | 0 | 8.3% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 411 | 53.9% |
| `edit` | 181 | 23.7% |
| `open` | 81 | 10.6% |
| `verify` | 47 | 6.2% |
| `search` | 43 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 72.7% |
| `object-design` | 3 | 9.1% |
| `testing` | 3 | 9.1% |
| `invariant-shape` | 1 | 3% |
| `pipeline-setup` | 1 | 3% |
| `web-search` | 1 | 3% |

## All time

143 sessions.

**Ran to an end without a report:** 17 of 140 sessions whose last run the core recorded as `completed` — 12.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**56,871,638 tokens** over 160 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 157 of 160 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 227,747 | 814,611 | 2,018,215 | 2,174,418 | 56,871,638 |
| messages per session | 29 | 96 | 164 | 191 | 6,125 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 57 | 39.9% |
| `engineer` | 47 | 32.9% |
| `atomaton` | 33 | 23.1% |
| `architect` | 6 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 763 | 32 | 12 | 4.2% |
| `read` | 366 | 9 | 1 | 2.5% |
| `grep` | 208 | 7 | 0 | 3.4% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 92 | 30 | 0 | 32.6% |
| `check_merge_readiness` | 85 | 0 | 0 | 0% |
| `commit_and_push` | 81 | 3 | 0 | 3.7% |
| `fetch` | 79 | 6 | 0 | 7.6% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 45 | 0 | 0 | 0% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `get_issue_comments` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_check_runs` | 12 | 1 | 0 | 8.3% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 411 | 53.9% |
| `edit` | 181 | 23.7% |
| `open` | 81 | 10.6% |
| `verify` | 47 | 6.2% |
| `search` | 43 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 72.7% |
| `object-design` | 3 | 9.1% |
| `testing` | 3 | 9.1% |
| `invariant-shape` | 1 | 3% |
| `pipeline-setup` | 1 | 3% |
| `web-search` | 1 | 3% |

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
- `on-demand-audit`
- `project-bootstrap`
- `reference-repos`
- `screenshot`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`

## GitHub API calls

### By MCP tool, all records

A `@untrusted` row is counted from a file the run's shell commands can write.

| tool | times called | API calls | per call | by endpoint |
| --- | --- | --- | --- | --- |
| `atomaton-github-mcp/check_merge_readiness` | 9 | 78 | 8.7 | `api repos/:repo/actions/runs` 9, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 9, `api repos/:repo/issues/:n/comments` 9, `api repos/:repo/pulls/:n/files` 9, `api repos/:repo/rules/branches/main` 9, `pr view` 9, `api graphql` 6, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 3, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1 |
| `atomaton-github-mcp/merge_pr` | 2 | 49 | 24.5 | `api repos/:repo/issues/:n/comments` 13, `api graphql` 8, `api repos/:repo/issues/:n` 4, `api repos/:repo/actions/runs` 2, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/pulls` 2, `api repos/:repo/pulls/:n/files` 2, `api repos/:repo/rules/branches/main` 2, `pr merge` 2, `pr view` 2, `workflow run` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1 |
| `atomaton-search-mcp/search_issues` | 8 | 39 | 4.9 | `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/issues` 14, `api rate_limit` 3 |
| `atomaton-github-mcp/create_pr` | 3 | 36 | 12.0 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3 |
| `atomaton-github-mcp/get_issue_comments` | 9 | 34 | 3.8 | `api graphql` 25, `issue view` 9 |
| `atomaton-github-mcp/commit_and_push` | 5 | 20 | 4.0 | `pr list` 5, `api graphql` 3, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/pulls/:n/files` 2, `run list` 2, `workflow run` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/request_close_issue` | 2 | 15 | 7.5 | `api graphql` 4, `api repos/:repo/issues/:n` 3, `issue comment` 2, `issue view` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/issues/:n/comments` 1, `issue close` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_issue` | 3 | 11 | 3.7 | `api graphql` 8, `issue view` 3 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-github-mcp/get_pr` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-github-mcp/get_pr_reviews` | 3 | 3 | 1.0 | `pr view` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 2 | 2 | 1.0 | `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_diff` | 2 | 2 | 1.0 | `api repos/:repo/pulls/:n` 2 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 1 | 1 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1 |
| `atomaton-files-mcp/read` | 170 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 55 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 39 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 255 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 56 |
| Atomaton Runner | `run list` | 33 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 26 |
| Atomaton Runner | `pr view` | 24 |
| Atomaton Runner | `api graphql` | 13 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 12 |
| Atomaton Runner | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 11 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 11 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 7 |
| Atomaton Runner | `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` | 7 |
| Atomaton Runner | `api rate_limit` | 6 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 5 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 5 |
| Atomaton Runner | `workflow run` | 5 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Runner | `api repos/:repo/issues` | 4 |
| Atomaton Runner | `issue view` | 3 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Runner | `api repos/:repo/collaborators` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 2 |
| Atomaton Runner | `pr list` | 2 |
| Atomaton Runner | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api search/issues` | 1 |
| Atomaton Runner | `label create` | 1 |
| **Atomaton Validate PR** | (all) | 167 |
| Atomaton Validate PR | `release download` | 32 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 25 |
| Atomaton Validate PR | `pr view` | 22 |
| Atomaton Validate PR | `run list` | 12 |
| Atomaton Validate PR | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 9 |
| Atomaton Validate PR | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 7 |
| Atomaton Validate PR | `api graphql` | 6 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 6 |
| Atomaton Validate PR | `issue list` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...33941cf3271daa25a8b153493d36c3c0ee25d3f1` | 4 |
| Atomaton Validate PR | `workflow run` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/statuses` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/statuses` | 1 |
| **Atomaton Patrol** | (all) | 97 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 38 |
| Atomaton Patrol | `api graphql` | 13 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 13 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Update** | (all) | 16 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton Check** | (all) | 13 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 1 |
| **Atomaton New Release** | (all) | 4 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 552 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-30 13:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-30 14:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-30 15:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-30 16:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-30 17:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-30 18:00 | 16 | 552 | 92 | Atomaton Patrol: 97, Atomaton Validate PR: 167, Atomaton Check: 13, Atomaton Runner: 255, Atomaton New Release: 4, Atomaton Deploy Entry: 0, Atomaton Update: 16 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-30 13:00 | 4926 / 5000 | 4973 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 14:00 | 4987 / 5000 | 4995 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 15:00 | 4984 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 16:00 | 4988 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 17:00 | 4990 / 5000 | 4988 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 18:00 | 4878 / 5000 | 4954 / 5000 | 29 / 30 | 10 / 10 | 4988 / 5000 | 4964 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52792631525#1** |  |  | 44 | 10 | 5 | 3 |
| 52792631525 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52792631525 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52792631525 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52792631525 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52792631525 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52792631525 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52792631525 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52798083418#1** |  |  | 52 | 10 | 7 | 5 |
| 52798083418 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52798083418 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52798083418 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52798083418 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52798083418 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52798083418 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52798083418 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52798083418 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52799335986#1** |  |  | 2 | 0 |  |  |
| 52799335986 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52799335986 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52803398189#1** |  |  | 44 | 10 | 9 | 4 |
| 52803398189 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52803398189 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52803398189 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52803398189 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52803398189 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52803398189 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52803398189 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52803398189 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52809011729#1** |  |  | 52 | 10 | 8 | 3 |
| 52809011729 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52809011729 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52809011729 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52809011729 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52809011729 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52809011729 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52809011729 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52809011729 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52810426959#1** |  |  | 4 | 0 |  |  |
| 52810426959 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 52810426959 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52810426959 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 52810426959 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **52810527891#1** |  |  | 0 | 0 |  |  |
| **52810467278#1** |  |  | 16 | 0 |  |  |
| 52810467278 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 52810467278 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 52810467278 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 52810467278 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **52810541623#1** |  |  | 18 | 1 |  |  |
| 52810541623 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52810541623 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...33941cf3271daa25a8b153493d36c3c0ee25d3f1` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 2 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...33941cf3271daa25a8b153493d36c3c0ee25d3f1` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52810541623 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52810765691#1** |  |  | 6 | 0 |  |  |
| 52810765691 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52810765691 | Atomaton Check / signal-validation | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 1 |  |  |  |
| 52810765691 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52810765691 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52810765691 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52810765691 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52811811342#1** |  |  | 32 | 7 |  |  |
| 52811811342 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52811811342 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...33941cf3271daa25a8b153493d36c3c0ee25d3f1` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 2 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/statuses` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...33941cf3271daa25a8b153493d36c3c0ee25d3f1` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52811811342 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52812747425#1** |  |  | 18 | 1 |  |  |
| 52812747425 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52812747425 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 2 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52812747425 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52812924509#1** |  |  | 7 | 0 |  |  |
| 52812924509 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52812924509 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52812924509 | Atomaton Check / signal-validation | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 1 |  |  |  |
| 52812924509 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52812924509 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52812924509 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52812924509 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52812015700#1** |  |  | 123 | 28 | 33 | 13 |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 31 |  |  |  |
| 52812015700 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |  |  |
| 52812015700 | Atomaton Runner / run | `pr view` | 12 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api graphql` | 8 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/issues` | 4 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api rate_limit` | 3 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 3 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `issue view` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/commits/33941cf3271daa25a8b153493d36c3c0ee25d3f1/check-runs` | 1 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52812015700 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52812015700 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| **52813065853#1** |  |  | 17 | 1 |  |  |
| 52813065853 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52813065853 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 2 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52813065853 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **52813953046#1** |  |  | 4 | 0 |  |  |
| 52813953046 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52813953046 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52813953046 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| **52812941660#1** |  |  | 132 | 26 | -89 | 8 |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 52812941660 | Atomaton Runner / run | `run list` | 17 |  |  |  |
| 52812941660 | Atomaton Runner / run | `pr view` | 12 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 11 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 8 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 8 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 7 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api graphql` | 5 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 5 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` | 5 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api rate_limit` | 3 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52812941660 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` | 1 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52812941660 | Atomaton Runner / run | `api search/issues` | 1 |  |  |  |
| 52812941660 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| **52814002193#1** |  |  | 32 | 6 |  |  |
| 52814002193 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52814002193 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 2 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/statuses` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52814002193 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **52814009240#1** |  |  | 46 | 12 |  |  |
| 52814009240 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52814009240 | Atomaton Validate PR / machinery | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` | 2 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/statuses` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/compare/425679f2ed48d883fde98b8f933d47f99cd14909...b25085798460ce807bf0be9dca0dfa820b52774f` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52814009240 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52814106420#1** |  |  | 45 | 0 | 45 | 4 |
| 52814106420 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52814106420 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 37 |  |  |  |
| 52814106420 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52814106420 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52814106420 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52814106420 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
