# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 55 | 0% | 52 | 572 | 6 | 8.1 |
| Last 30 days | 299 | 0% | 30 | 1,414 | 6 | 6.8 |
| Last year | 299 | 0% | 30 | 1,414 | 6 | 6.8 |
| All time | 299 | 0% | 30 | 1,414 | 6 | 6.8 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 299 |

## Last 7 days

24 sessions.

**Ran to an end without a report:** 4 of 24 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,700,423 tokens** over 37 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 35 of 37 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 339,742 | 1,691,936 | 2,174,418 | 2,174,418 | 19,700,423 |
| messages per session | 73 | 150 | 164 | 164 | 1,803 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 37.5% |
| `atomaton` | 7 | 29.2% |
| `engineer` | 7 | 29.2% |
| `architect` | 1 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 171 | 3 | 3 | 1.8% |
| `read` | 171 | 0 | 0 | 0% |
| `grep` | 79 | 3 | 0 | 3.8% |
| `fetch` | 54 | 1 | 0 | 1.9% |
| `load_skill` | 27 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `edit` | 13 | 2 | 0 | 15.4% |
| `create_pr` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 1 | 0 | 14.3% |
| `get_check_runs` | 6 | 1 | 0 | 16.7% |
| `get_job_log` | 6 | 0 | 0 | 0% |
| `get_pr_diff` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `request_close_issue` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 105 | 61.4% |
| `edit` | 48 | 28.1% |
| `open` | 13 | 7.6% |
| `verify` | 3 | 1.8% |
| `search` | 2 | 1.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 66.7% |
| `object-design` | 4 | 14.8% |
| `testing` | 4 | 14.8% |
| `invariant-shape` | 1 | 3.7% |

## Last 30 days

143 sessions.

**Ran to an end without a report:** 19 of 143 sessions whose last run the core recorded as `completed` — 13.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**59,129,112 tokens** over 163 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 159 of 163 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 227,747 | 814,611 | 2,018,215 | 2,174,418 | 59,129,112 |
| messages per session | 33 | 96 | 164 | 191 | 6,309 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 55 | 38.5% |
| `engineer` | 48 | 33.6% |
| `atomaton` | 34 | 23.8% |
| `architect` | 6 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 792 | 32 | 12 | 4% |
| `read` | 388 | 9 | 1 | 2.3% |
| `grep` | 211 | 7 | 0 | 3.3% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 93 | 30 | 0 | 32.3% |
| `check_merge_readiness` | 86 | 0 | 0 | 0% |
| `fetch` | 85 | 6 | 0 | 7.1% |
| `commit_and_push` | 82 | 3 | 0 | 3.7% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `load_skill` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_issue_comments` | 22 | 0 | 0 | 0% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 21 | 5 | 0 | 23.8% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_check_runs` | 12 | 1 | 0 | 8.3% |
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
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 429 | 54.2% |
| `edit` | 184 | 23.2% |
| `open` | 86 | 10.9% |
| `verify` | 50 | 6.3% |
| `search` | 43 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 26 | 66.7% |
| `object-design` | 5 | 12.8% |
| `testing` | 5 | 12.8% |
| `invariant-shape` | 1 | 2.6% |
| `pipeline-setup` | 1 | 2.6% |
| `web-search` | 1 | 2.6% |

## Last year

143 sessions.

**Ran to an end without a report:** 19 of 143 sessions whose last run the core recorded as `completed` — 13.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**59,129,112 tokens** over 163 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 159 of 163 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 227,747 | 814,611 | 2,018,215 | 2,174,418 | 59,129,112 |
| messages per session | 33 | 96 | 164 | 191 | 6,309 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 55 | 38.5% |
| `engineer` | 48 | 33.6% |
| `atomaton` | 34 | 23.8% |
| `architect` | 6 | 4.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 792 | 32 | 12 | 4% |
| `read` | 388 | 9 | 1 | 2.3% |
| `grep` | 211 | 7 | 0 | 3.3% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 93 | 30 | 0 | 32.3% |
| `check_merge_readiness` | 86 | 0 | 0 | 0% |
| `fetch` | 85 | 6 | 0 | 7.1% |
| `commit_and_push` | 82 | 3 | 0 | 3.7% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `load_skill` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_issue_comments` | 22 | 0 | 0 | 0% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 21 | 5 | 0 | 23.8% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_check_runs` | 12 | 1 | 0 | 8.3% |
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
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 429 | 54.2% |
| `edit` | 184 | 23.2% |
| `open` | 86 | 10.9% |
| `verify` | 50 | 6.3% |
| `search` | 43 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 26 | 66.7% |
| `object-design` | 5 | 12.8% |
| `testing` | 5 | 12.8% |
| `invariant-shape` | 1 | 2.6% |
| `pipeline-setup` | 1 | 2.6% |
| `web-search` | 1 | 2.6% |

## All time

147 sessions.

**Ran to an end without a report:** 19 of 143 sessions whose last run the core recorded as `completed` — 13.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**59,129,112 tokens** over 163 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 159 of 163 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 227,747 | 814,611 | 2,018,215 | 2,174,418 | 59,129,112 |
| messages per session | 31 | 96 | 164 | 191 | 6,327 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 58 | 39.5% |
| `engineer` | 49 | 33.3% |
| `atomaton` | 34 | 23.1% |
| `architect` | 6 | 4.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 792 | 32 | 12 | 4% |
| `read` | 388 | 9 | 1 | 2.3% |
| `grep` | 211 | 7 | 0 | 3.3% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 93 | 30 | 0 | 32.3% |
| `check_merge_readiness` | 86 | 0 | 0 | 0% |
| `fetch` | 85 | 6 | 0 | 7.1% |
| `commit_and_push` | 82 | 3 | 0 | 3.7% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `load_skill` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_issue_comments` | 22 | 0 | 0 | 0% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 21 | 5 | 0 | 23.8% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_check_runs` | 12 | 1 | 0 | 8.3% |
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
| `list_issues` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 429 | 54.2% |
| `edit` | 184 | 23.2% |
| `open` | 86 | 10.9% |
| `verify` | 50 | 6.3% |
| `search` | 43 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 26 | 66.7% |
| `object-design` | 5 | 12.8% |
| `testing` | 5 | 12.8% |
| `invariant-shape` | 1 | 2.6% |
| `pipeline-setup` | 1 | 2.6% |
| `web-search` | 1 | 2.6% |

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
| `atomaton-github-mcp/check_merge_readiness` | 10 | 86 | 8.6 | `api repos/:repo/actions/runs` 10, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/pulls/:n/files` 10, `api repos/:repo/rules/branches/main` 10, `pr view` 10, `api graphql` 6, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1 |
| `atomaton-github-mcp/merge_pr` | 2 | 49 | 24.5 | `api repos/:repo/issues/:n/comments` 13, `api graphql` 8, `api repos/:repo/issues/:n` 4, `api repos/:repo/actions/runs` 2, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/pulls` 2, `api repos/:repo/pulls/:n/files` 2, `api repos/:repo/rules/branches/main` 2, `pr merge` 2, `pr view` 2, `workflow run` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1 |
| `atomaton-search-mcp/search_issues` | 8 | 39 | 4.9 | `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/issues` 14, `api rate_limit` 3 |
| `atomaton-github-mcp/create_pr` | 3 | 36 | 12.0 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3 |
| `atomaton-github-mcp/get_issue_comments` | 9 | 34 | 3.8 | `api graphql` 25, `issue view` 9 |
| `atomaton-github-mcp/commit_and_push` | 5 | 20 | 4.0 | `pr list` 5, `api graphql` 3, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/pulls/:n/files` 2, `run list` 2, `workflow run` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/get_issue` | 4 | 15 | 3.8 | `api graphql` 11, `issue view` 4 |
| `atomaton-github-mcp/request_close_issue` | 2 | 15 | 7.5 | `api graphql` 4, `api repos/:repo/issues/:n` 3, `issue comment` 2, `issue view` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/issues/:n/comments` 1, `issue close` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-github-mcp/get_pr` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 3 | 3 | 1.0 | `pr view` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 2 | 2 | 1.0 | `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_diff` | 2 | 2 | 1.0 | `api repos/:repo/pulls/:n` 2 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-github-mcp/get_branch` | 1 | 1 | 1.0 | `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 1 | 1 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1 |
| `atomaton-files-mcp/read` | 170 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 71 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 39 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 30 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 63 |
| Atomaton Patrol | `api graphql` | 13 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 13 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Validate PR** | (all) | 54 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Validate PR | `api graphql` | 10 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 4 |
| Atomaton Validate PR | `pr view` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 2 |
| Atomaton Validate PR | `workflow run` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Manual Comment** | (all) | 14 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 2 |
| Atomaton Manual Comment | `api graphql` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |

Total: 131 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 04:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-31 05:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-31 06:00 | 10 | 212 | 27 | Atomaton Patrol: 112, Atomaton Validate PR: 57, Atomaton PR Closed: 13, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton Update: 19, Atomaton New Release: 4 |
| 2026-12-31 07:00 | 4 | 201 | 53 | Atomaton Patrol: 96, Atomaton New Release: 2, Atomaton Manual Comment: 103 |
| 2026-12-31 08:00 | 4 | 236 | 57 | Atomaton Patrol: 98, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-31 09:00 | 4 | 86 | 14 | Atomaton Patrol: 18, Atomaton Manual Comment: 14, Atomaton Validate PR: 54 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 04:00 | 4980 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 05:00 | 4986 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 06:00 | 4927 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4972 / 5000 | 4914 / 5000 |
| 2026-12-31 07:00 | 4923 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4957 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4954 / 5000 | 4979 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52915010515#1** |  |  | 0 | 0 |  |  |
| **52914926652#1** |  |  | 19 | 0 |  |  |
| 52914926652 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 52914926652 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52914926652 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 52914926652 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `api repos/:repo/statuses/af07831f188efecfb8883ba5f3d1877815e08b22` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 52914926652 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **52915022797#1** |  |  | 18 | 1 |  |  |
| 52915022797 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52915022797 | Atomaton Validate PR / machinery | `api repos/:repo/compare/01fb86a57d7e22c0c95e77ebe2f9f224a9d1e8ac...af07831f188efecfb8883ba5f3d1877815e08b22` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/check-runs` | 2 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `api repos/:repo/compare/01fb86a57d7e22c0c95e77ebe2f9f224a9d1e8ac...af07831f188efecfb8883ba5f3d1877815e08b22` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52915022797 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52915176659#1** |  |  | 7 | 0 |  |  |
| 52915176659 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52915176659 | Atomaton Check / signal-validation | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/check-runs` | 1 |  |  |  |
| 52915176659 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52915176659 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52915176659 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52915176659 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52915176659 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52916063859#1** |  |  | 39 | 5 |  |  |
| 52916063859 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52916063859 | Atomaton Validate PR / machinery | `api repos/:repo/compare/01fb86a57d7e22c0c95e77ebe2f9f224a9d1e8ac...af07831f188efecfb8883ba5f3d1877815e08b22` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/check-runs` | 2 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/statuses` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/compare/01fb86a57d7e22c0c95e77ebe2f9f224a9d1e8ac...af07831f188efecfb8883ba5f3d1877815e08b22` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/check-runs` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/statuses` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...af07831f188efecfb8883ba5f3d1877815e08b22` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52916063859 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **52916312086#1** |  |  | 0 | 0 |  |  |
| **52916312358#1** |  |  | 13 | 1 |  |  |
| 52916312358 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52916312358 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52916312358 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52916312358 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52916312358 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52916312358 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 52916312358 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/af07831f188efecfb8883ba5f3d1877815e08b22/check-runs` | 1 |  |  |  |
| 52916312358 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52916312358 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52916312358 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| **52917647221#1** |  |  | 60 | 10 | 38 | 3 |
| 52917647221 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52917647221 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 18 |  |  |  |
| 52917647221 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52917647221 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52917647221 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52917647221 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52917647221 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52920532307#1** |  |  | 52 | 10 | 6 | 5 |
| 52920532307 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52920532307 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52920532307 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52920532307 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52920532307 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52920532307 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52920532307 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52920532307 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52921541826#1** |  |  | 2 | 0 |  |  |
| 52921541826 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52921541826 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52924189351#1** |  |  | 44 | 10 | 5 | 2 |
| 52924189351 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52924189351 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52924189351 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52924189351 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52924189351 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52924189351 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52924189351 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52925862005#1** |  |  | 103 | 33 | 25 | 14 |
| 52925862005 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 52925862005 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52925862005 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52925862005 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52925862005 | Atomaton Manual Comment / parse | `api graphql` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 21 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api graphql` | 20 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 16 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `run list` | 12 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `label create` | 2 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52925862005 | Atomaton Manual Comment / run | `pr list` | 1 |  |  |  |
| **52928334203#1** |  |  | 53 | 10 | 9 | 3 |
| 52928334203 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52928334203 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52928334203 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52928334203 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52928334203 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52928334203 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52928334203 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52928334203 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52929635664#1** |  |  | 2 | 0 |  |  |
| 52929635664 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52929635664 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52930607642#1** |  |  | 136 | 37 | 29 | 13 |
| 52930607642 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 52930607642 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52930607642 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52930607642 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52930607642 | Atomaton Manual Comment / parse | `api graphql` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 33 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api graphql` | 25 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `run list` | 20 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `label create` | 2 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `issue view` | 1 |  |  |  |
| 52930607642 | Atomaton Manual Comment / run | `pr list` | 1 |  |  |  |
| **52932092461#1** |  |  | 45 | 10 | 6 | 2 |
| 52932092461 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52932092461 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 52932092461 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52932092461 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52932092461 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52932092461 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52932092461 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52936351557#1** |  |  | 18 | 0 | 3 | 4 |
| 52936351557 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52936351557 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52936351557 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52936351557 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52936351557 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52936351557 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52936351557 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52937453339#1** |  |  | 14 | 5 |  |  |
| 52937453339 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 52937453339 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52937453339 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52937453339 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52937453339 | Atomaton Manual Comment / parse | `api graphql` | 1 |  |  |  |
| 52937453339 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **52938914992#1** |  |  | 8 | 1 |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 2 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52938914992 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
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
