# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 64 | 0% | 61 | 572 | 6 | 8.1 |
| Last 30 days | 308 | 0% | 31 | 1,414 | 6 | 6.8 |
| Last year | 308 | 0% | 31 | 1,414 | 6 | 6.8 |
| All time | 308 | 0% | 31 | 1,414 | 6 | 6.8 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 308 |

## Last 7 days

26 sessions.

**Ran to an end without a report:** 4 of 26 sessions whose last run the core recorded as `completed` — 15.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**24,062,713 tokens** over 43 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 41 of 43 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 414,012 | 1,512,701 | 2,174,418 | 2,174,418 | 24,062,713 |
| messages per session | 74 | 150 | 164 | 164 | 2,028 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 10 | 38.5% |
| `engineer` | 8 | 30.8% |
| `atomaton` | 7 | 26.9% |
| `architect` | 1 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 209 | 1 | 0 | 0.5% |
| `bash` | 189 | 3 | 6 | 1.6% |
| `grep` | 85 | 4 | 0 | 4.7% |
| `fetch` | 54 | 1 | 0 | 1.9% |
| `check_merge_readiness` | 33 | 0 | 0 | 0% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `commit_and_push` | 22 | 0 | 0 | 0% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `edit` | 14 | 2 | 0 | 14.3% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `create_pr` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_pr_diff` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `update_pr` | 8 | 1 | 0 | 12.5% |
| `get_check_runs` | 7 | 1 | 0 | 14.3% |
| `list` | 7 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `get_job_log` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `get_issue_family` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 109 | 57.7% |
| `edit` | 51 | 27% |
| `open` | 19 | 10.1% |
| `verify` | 7 | 3.7% |
| `search` | 3 | 1.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 60.6% |
| `object-design` | 6 | 18.2% |
| `testing` | 6 | 18.2% |
| `invariant-shape` | 1 | 3% |

## Last 30 days

145 sessions.

**Ran to an end without a report:** 19 of 145 sessions whose last run the core recorded as `completed` — 13.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**63,491,402 tokens** over 169 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 165 of 169 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 252,455 | 853,896 | 2,018,215 | 2,174,418 | 63,491,402 |
| messages per session | 33 | 96 | 164 | 191 | 6,534 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 56 | 38.6% |
| `engineer` | 49 | 33.8% |
| `atomaton` | 34 | 23.4% |
| `architect` | 6 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 810 | 32 | 15 | 4% |
| `read` | 426 | 10 | 1 | 2.3% |
| `grep` | 217 | 8 | 0 | 3.7% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 93 | 0 | 0 | 0% |
| `create_pr` | 93 | 30 | 0 | 32.3% |
| `fetch` | 85 | 6 | 0 | 7.1% |
| `commit_and_push` | 84 | 3 | 0 | 3.6% |
| `merge_pr` | 51 | 0 | 0 | 0% |
| `request_close_issue` | 50 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 25 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `get_issue_comments` | 23 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `list_workflow_runs` | 16 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `update_pr` | 14 | 2 | 0 | 14.3% |
| `get_check_runs` | 13 | 1 | 0 | 7.7% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_job_log` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `get_issue_family` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 433 | 53.5% |
| `edit` | 187 | 23.1% |
| `open` | 92 | 11.4% |
| `verify` | 54 | 6.7% |
| `search` | 44 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 62.2% |
| `object-design` | 7 | 15.6% |
| `testing` | 7 | 15.6% |
| `invariant-shape` | 1 | 2.2% |
| `pipeline-setup` | 1 | 2.2% |
| `web-search` | 1 | 2.2% |

## Last year

145 sessions.

**Ran to an end without a report:** 19 of 145 sessions whose last run the core recorded as `completed` — 13.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**63,491,402 tokens** over 169 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 165 of 169 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 252,455 | 853,896 | 2,018,215 | 2,174,418 | 63,491,402 |
| messages per session | 33 | 96 | 164 | 191 | 6,534 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 56 | 38.6% |
| `engineer` | 49 | 33.8% |
| `atomaton` | 34 | 23.4% |
| `architect` | 6 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 810 | 32 | 15 | 4% |
| `read` | 426 | 10 | 1 | 2.3% |
| `grep` | 217 | 8 | 0 | 3.7% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 93 | 0 | 0 | 0% |
| `create_pr` | 93 | 30 | 0 | 32.3% |
| `fetch` | 85 | 6 | 0 | 7.1% |
| `commit_and_push` | 84 | 3 | 0 | 3.6% |
| `merge_pr` | 51 | 0 | 0 | 0% |
| `request_close_issue` | 50 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 25 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `get_issue_comments` | 23 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `list_workflow_runs` | 16 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `update_pr` | 14 | 2 | 0 | 14.3% |
| `get_check_runs` | 13 | 1 | 0 | 7.7% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_job_log` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `get_issue_family` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 433 | 53.5% |
| `edit` | 187 | 23.1% |
| `open` | 92 | 11.4% |
| `verify` | 54 | 6.7% |
| `search` | 44 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 62.2% |
| `object-design` | 7 | 15.6% |
| `testing` | 7 | 15.6% |
| `invariant-shape` | 1 | 2.2% |
| `pipeline-setup` | 1 | 2.2% |
| `web-search` | 1 | 2.2% |

## All time

149 sessions.

**Ran to an end without a report:** 19 of 145 sessions whose last run the core recorded as `completed` — 13.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**63,491,402 tokens** over 169 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 165 of 169 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 252,455 | 853,896 | 2,018,215 | 2,174,418 | 63,491,402 |
| messages per session | 32 | 96 | 164 | 191 | 6,552 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 59 | 39.6% |
| `engineer` | 50 | 33.6% |
| `atomaton` | 34 | 22.8% |
| `architect` | 6 | 4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 810 | 32 | 15 | 4% |
| `read` | 426 | 10 | 1 | 2.3% |
| `grep` | 217 | 8 | 0 | 3.7% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 93 | 0 | 0 | 0% |
| `create_pr` | 93 | 30 | 0 | 32.3% |
| `fetch` | 85 | 6 | 0 | 7.1% |
| `commit_and_push` | 84 | 3 | 0 | 3.6% |
| `merge_pr` | 51 | 0 | 0 | 0% |
| `request_close_issue` | 50 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 25 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `get_issue_comments` | 23 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `list_workflow_runs` | 16 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `update_pr` | 14 | 2 | 0 | 14.3% |
| `get_check_runs` | 13 | 1 | 0 | 7.7% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_job_log` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `get_issue_family` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 433 | 53.5% |
| `edit` | 187 | 23.1% |
| `open` | 92 | 11.4% |
| `verify` | 54 | 6.7% |
| `search` | 44 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 62.2% |
| `object-design` | 7 | 15.6% |
| `testing` | 7 | 15.6% |
| `invariant-shape` | 1 | 2.2% |
| `pipeline-setup` | 1 | 2.2% |
| `web-search` | 1 | 2.2% |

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
| `atomaton-github-mcp/check_merge_readiness` | 17 | 156 | 9.2 | `api graphql` 20, `api repos/:repo/actions/runs` 17, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 17, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/pulls/:n/files` 17, `pr view` 17, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/rules/branches/atomaton/issue-186` 7, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1 |
| `atomaton-github-mcp/merge_pr` | 3 | 99 | 33.0 | `api repos/:repo/issues/:n/comments` 26, `api graphql` 22, `api repos/:repo/issues/:n` 15, `api repos/:repo/actions/runs` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/pulls` 3, `api repos/:repo/pulls/:n/files` 3, `pr merge` 3, `pr view` 3, `workflow run` 3, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/rules/branches/atomaton/issue-186` 1 |
| `atomaton-github-mcp/request_close_issue` | 3 | 94 | 31.3 | `api graphql` 34, `api repos/:repo/issues/:n/comments` 33, `api repos/:repo/issues/:n` 9, `issue comment` 4, `run list` 4, `issue view` 3, `issue close` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `workflow run` 1 |
| `atomaton-github-mcp/commit_and_push` | 8 | 88 | 11.0 | `api graphql` 21, `api repos/:repo/issues/:n` 18, `api repos/:repo/issues/:n/comments` 18, `pr list` 8, `api repos/:repo/pulls/:n/files` 4, `run list` 4, `workflow run` 4, `api repos/:repo/actions/runs/:n/jobs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs` 1, `api repos/:repo/pulls` 1 |
| `atomaton-github-mcp/create_pr` | 4 | 72 | 18.0 | `api repos/:repo/issues/:n/comments` 17, `api graphql` 14, `api repos/:repo/issues/:n` 10, `api repos/:repo/collaborators` 4, `api repos/:repo/issues/comments/:n` 4, `api repos/:repo/pulls/:n/files` 4, `issue comment` 4, `pr create` 4, `run list` 4, `workflow run` 4, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 1, `api repos/:repo/pulls` 1 |
| `atomaton-github-mcp/get_issue_comments` | 15 | 64 | 4.3 | `api graphql` 49, `issue view` 15 |
| `atomaton-github-mcp/create_sub_issue` | 5 | 61 | 12.2 | `api graphql` 20, `api repos/:repo/issues/:n` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/collaborators` 5, `issue create` 5, `issue list` 5, `label create` 5, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-search-mcp/search_issues` | 8 | 39 | 4.9 | `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/issues` 14, `api rate_limit` 3 |
| `atomaton-mcp-server/launch_sub_agent` | 1 | 29 | 29.0 | `api graphql` 9, `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 5, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/git/ref/heads/atomaton/issue-186` 1, `issue comment` 1, `issue edit` 1, `label create` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/merge_base_into_branch` | 1 | 16 | 16.0 | `api graphql` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/pulls` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_issue` | 4 | 15 | 3.8 | `api graphql` 11, `issue view` 4 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/update_pr` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 4, `api graphql` 3, `api repos/:repo/collaborators` 1, `pr edit` 1, `pr view` 1 |
| `atomaton-github-mcp/get_pr` | 9 | 9 | 1.0 | `pr view` 9 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_pr_diff` | 5 | 5 | 1.0 | `api repos/:repo/pulls/:n` 5 |
| `atomaton-github-mcp/get_check_runs` | 3 | 3 | 1.0 | `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_job_log` | 3 | 3 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 3 |
| `atomaton-github-mcp/get_pr_reviews` | 3 | 3 | 1.0 | `pr view` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_branch` | 2 | 2 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1 |
| `atomaton-github-mcp/get_workflow_run` | 1 | 2 | 2.0 | `api repos/:repo/actions/runs/:n` 1, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 237 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 104 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 46 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 30 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 1333 |
| Atomaton Runner | `api graphql` | 337 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 309 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 211 |
| Atomaton Runner | `run list` | 99 |
| Atomaton Runner | `pr view` | 55 |
| Atomaton Runner | `api repos/:repo/rules/branches/atomaton/issue-186` | 33 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 24 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 21 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 20 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 18 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 17 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 17 |
| Atomaton Runner | `api rate_limit` | 16 |
| Atomaton Runner | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 16 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 11 |
| Atomaton Runner | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 11 |
| Atomaton Runner | `pr list` | 11 |
| Atomaton Runner | `api repos/:repo/collaborators` | 10 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` | 10 |
| Atomaton Runner | `workflow run` | 10 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` | 7 |
| Atomaton Runner | `api repos/:repo/pulls` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 7 |
| Atomaton Runner | `issue view` | 7 |
| Atomaton Runner | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 6 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` | 4 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 3 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` | 3 |
| Atomaton Runner | `issue comment` | 3 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/issue-192/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-192` | 1 |
| Atomaton Runner | `issue close` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `pr edit` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| **Atomaton Patrol** | (all) | 205 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 67 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 46 |
| Atomaton Patrol | `api graphql` | 39 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 12 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| **Atomaton Manual Comment** | (all) | 194 |
| Atomaton Manual Comment | `api graphql` | 49 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 41 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 30 |
| Atomaton Manual Comment | `run list` | 21 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 11 |
| Atomaton Manual Comment | `label create` | 7 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 6 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 5 |
| Atomaton Manual Comment | `issue create` | 5 |
| Atomaton Manual Comment | `issue list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Manual Comment | `issue comment` | 1 |
| Atomaton Manual Comment | `issue edit` | 1 |
| Atomaton Manual Comment | `pr list` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Validate PR** | (all) | 141 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 25 |
| Atomaton Validate PR | `api graphql` | 20 |
| Atomaton Validate PR | `run list` | 20 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 12 |
| Atomaton Validate PR | `pr view` | 10 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Validate PR | `issue comment` | 1 |
| **Atomaton Check** | (all) | 55 |
| Atomaton Check | `api repos/:repo/issues/:n` | 12 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 12 |
| Atomaton Check | `api graphql` | 9 |
| Atomaton Check | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 3 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Check | `pr view` | 3 |
| Atomaton Check | `run list` | 3 |
| Atomaton Check | `workflow run` | 3 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 1930 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 05:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-31 06:00 | 10 | 212 | 27 | Atomaton Patrol: 112, Atomaton Validate PR: 57, Atomaton PR Closed: 13, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton Update: 19, Atomaton New Release: 4 |
| 2026-12-31 07:00 | 4 | 201 | 53 | Atomaton Patrol: 96, Atomaton New Release: 2, Atomaton Manual Comment: 103 |
| 2026-12-31 08:00 | 4 | 236 | 57 | Atomaton Patrol: 98, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-31 09:00 | 21 | 1759 | 387 | Atomaton Patrol: 210, Atomaton Manual Comment: 194, Atomaton Validate PR: 141, Atomaton Check: 55, Atomaton Runner: 1157, Atomaton New Release: 2 |
| 2026-12-31 10:00 | 2 | 223 | 19 | Atomaton Runner: 176, Atomaton Patrol: 47 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 05:00 | 4986 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 06:00 | 4927 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4972 / 5000 | 4914 / 5000 |
| 2026-12-31 07:00 | 4923 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4957 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4738 / 5000 | 4811 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 10:00 | 4675 / 5000 | 4775 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52938914992#1** |  |  | 8 | 1 |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 2 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52937934699#1** |  |  | 179 | 20 | 22 | 23 |
| 52937934699 | Atomaton Runner / run | `api graphql` | 68 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 39 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 26 |  |  |  |
| 52937934699 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 5 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/pulls` | 5 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 52937934699 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` | 2 |  |  |  |
| 52937934699 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/git/refs` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 52937934699 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52939046078#1** |  |  | 19 | 0 |  |  |
| 52939046078 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52939046078 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52939046078 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52939412170#1** |  |  | 46 | 8 |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 2 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 52939412170 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52939602660#1** |  |  | 160 | 39 | 26 | 21 |
| 52939602660 | Atomaton Runner / run | `api graphql` | 41 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52939602660 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52939602660 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 5 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 3 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` | 3 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52939602660 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52939602660 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52940361493#1** |  |  | 158 | 70 | 39 | 15 |
| 52940361493 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52940361493 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 16 |  |  |  |
| 52940361493 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52940361493 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52940361493 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 67 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api graphql` | 30 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 12 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 8 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 1 |  |  |  |
| 52940361493 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
| 52940361493 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52941286862#1** |  |  | 8 | 1 |  |  |
| 52941286862 | Atomaton Validate PR / validate | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 2 |  |  |  |
| 52941286862 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52941286862 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52941286862 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52941286862 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52941286862 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52941286862 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52941361099#1** |  |  | 18 | 0 |  |  |
| 52941361099 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52941361099 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 1 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52941361099 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52940018914#1** |  |  | 182 | 37 | 52 | 36 |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 53 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 35 |  |  |  |
| 52940018914 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 52940018914 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 3 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 1 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52940018914 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52940018914 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52941450311#1** |  |  | 160 | 41 | 22 | 14 |
| 52941450311 | Atomaton Runner / run | `api graphql` | 33 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 31 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52941450311 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52941450311 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 7 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 6 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` | 5 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/commits/atomaton/issue-192/check-runs` | 1 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52941450311 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52941450311 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52941450311 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52942151192#1** |  |  | 19 | 4 |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 4 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 2 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52942151192 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| **52942404996#1** |  |  | 8 | 1 |  |  |
| 52942404996 | Atomaton Validate PR / validate | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 2 |  |  |  |
| 52942404996 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52942404996 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52942404996 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52942404996 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52942404996 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52942404996 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52942508251#1** |  |  | 18 | 0 |  |  |
| 52942508251 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52942508251 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 1 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52942508251 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52941958502#1** |  |  | 159 | 39 | 38 | 19 |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 38 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api graphql` | 33 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 30 |  |  |  |
| 52941958502 | Atomaton Runner / run | `run list` | 15 |  |  |  |
| 52941958502 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 3 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 1 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52941958502 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **52942946642#1** |  |  | 7 | 1 |  |  |
| 52942946642 | Atomaton Validate PR / validate | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 2 |  |  |  |
| 52942946642 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52942946642 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52942946642 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52942946642 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52942946642 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52942535327#1** |  |  | 143 | 41 | 23 | 16 |
| 52942535327 | Atomaton Runner / run | `api graphql` | 28 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52942535327 | Atomaton Runner / run | `run list` | 13 |  |  |  |
| 52942535327 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 6 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 6 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` | 4 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52942535327 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52942535327 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52942535327 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52943490851#1** |  |  | 45 | 10 |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 2 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52943490851 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52943594374#1** |  |  | 174 | 32 | 35 | 30 |
| 52943594374 | Atomaton Runner / run | `api graphql` | 37 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 36 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 31 |  |  |  |
| 52943594374 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52943594374 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 7 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` | 4 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-192` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 52943594374 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52943878031#1** |  |  | 176 | 19 | 33 | 36 |
| 52943878031 | Atomaton Runner / run | `api graphql` | 61 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 57 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 21 |  |  |  |
| 52943878031 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` | 2 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52943878031 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-186` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `pr view` | 1 |  |  |  |
| 52943878031 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52944708050#1** |  |  | 47 | 0 | 39 | 10 |
| 52944708050 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 30 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52944708050 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52944708050 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
