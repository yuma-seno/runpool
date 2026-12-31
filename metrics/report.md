# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 73 | 0% | 67 | 572 | 7 | 9.1 |
| Last 30 days | 317 | 0% | 32 | 1,414 | 6 | 7.0 |
| Last year | 317 | 0% | 32 | 1,414 | 6 | 7.0 |
| All time | 317 | 0% | 32 | 1,414 | 6 | 7.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 317 |

## Last 7 days

32 sessions.

**Ran to an end without a report:** 6 of 32 sessions whose last run the core recorded as `completed` — 18.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**25,117,714 tokens** over 46 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.9% of that prompt was served from cache**, over the 44 of 46 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 414,012 | 1,512,701 | 2,174,418 | 2,174,418 | 25,117,714 |
| messages per session | 74 | 143 | 164 | 164 | 2,439 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 12 | 37.5% |
| `reviewer` | 12 | 37.5% |
| `atomaton` | 7 | 21.9% |
| `architect` | 1 | 3.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 257 | 5 | 7 | 1.9% |
| `read` | 236 | 2 | 0 | 0.8% |
| `grep` | 90 | 4 | 0 | 4.4% |
| `fetch` | 66 | 1 | 0 | 1.5% |
| `load_skill` | 51 | 0 | 0 | 0% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `get_issue_comments` | 29 | 0 | 0 | 0% |
| `commit_and_push` | 28 | 0 | 0 | 0% |
| `get_job_log` | 17 | 1 | 0 | 5.9% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `edit` | 14 | 2 | 0 | 14.3% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_issue` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `update_pr` | 10 | 1 | 0 | 10% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 1 | 0 | 14.3% |
| `list` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 7 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `get_issue_family` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 145 | 56.4% |
| `edit` | 66 | 25.7% |
| `open` | 33 | 12.8% |
| `verify` | 9 | 3.5% |
| `search` | 4 | 1.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 26 | 51% |
| `object-design` | 12 | 23.5% |
| `testing` | 12 | 23.5% |
| `invariant-shape` | 1 | 2% |

## Last 30 days

151 sessions.

**Ran to an end without a report:** 21 of 151 sessions whose last run the core recorded as `completed` — 13.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**64,546,403 tokens** over 172 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the 168 of 172 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 254,623 | 830,707 | 2,018,215 | 2,174,418 | 64,546,403 |
| messages per session | 35 | 96 | 164 | 191 | 6,945 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 58 | 38.4% |
| `engineer` | 53 | 35.1% |
| `atomaton` | 34 | 22.5% |
| `architect` | 6 | 4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 878 | 34 | 16 | 3.9% |
| `read` | 453 | 11 | 1 | 2.4% |
| `grep` | 222 | 8 | 0 | 3.6% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 98 | 0 | 0 | 0% |
| `create_pr` | 97 | 30 | 0 | 30.9% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 90 | 3 | 0 | 3.3% |
| `load_skill` | 63 | 0 | 0 | 0% |
| `merge_pr` | 51 | 0 | 0 | 0% |
| `request_close_issue` | 50 | 0 | 0 | 0% |
| `get_issue` | 48 | 0 | 0 | 0% |
| `get_issue_comments` | 37 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 26 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `get_job_log` | 21 | 1 | 0 | 4.8% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `get_workflow_run` | 17 | 0 | 0 | 0% |
| `list_workflow_runs` | 17 | 0 | 0 | 0% |
| `update_pr` | 16 | 2 | 0 | 12.5% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `get_check_runs` | 13 | 1 | 0 | 7.7% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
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
| `other` | 469 | 53.4% |
| `edit` | 202 | 23% |
| `open` | 106 | 12.1% |
| `verify` | 56 | 6.4% |
| `search` | 45 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 34 | 54% |
| `object-design` | 13 | 20.6% |
| `testing` | 13 | 20.6% |
| `invariant-shape` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |
| `web-search` | 1 | 1.6% |

## Last year

151 sessions.

**Ran to an end without a report:** 21 of 151 sessions whose last run the core recorded as `completed` — 13.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**64,546,403 tokens** over 172 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the 168 of 172 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 254,623 | 830,707 | 2,018,215 | 2,174,418 | 64,546,403 |
| messages per session | 35 | 96 | 164 | 191 | 6,945 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 58 | 38.4% |
| `engineer` | 53 | 35.1% |
| `atomaton` | 34 | 22.5% |
| `architect` | 6 | 4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 878 | 34 | 16 | 3.9% |
| `read` | 453 | 11 | 1 | 2.4% |
| `grep` | 222 | 8 | 0 | 3.6% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 98 | 0 | 0 | 0% |
| `create_pr` | 97 | 30 | 0 | 30.9% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 90 | 3 | 0 | 3.3% |
| `load_skill` | 63 | 0 | 0 | 0% |
| `merge_pr` | 51 | 0 | 0 | 0% |
| `request_close_issue` | 50 | 0 | 0 | 0% |
| `get_issue` | 48 | 0 | 0 | 0% |
| `get_issue_comments` | 37 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 26 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `get_job_log` | 21 | 1 | 0 | 4.8% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `get_workflow_run` | 17 | 0 | 0 | 0% |
| `list_workflow_runs` | 17 | 0 | 0 | 0% |
| `update_pr` | 16 | 2 | 0 | 12.5% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `get_check_runs` | 13 | 1 | 0 | 7.7% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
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
| `other` | 469 | 53.4% |
| `edit` | 202 | 23% |
| `open` | 106 | 12.1% |
| `verify` | 56 | 6.4% |
| `search` | 45 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 34 | 54% |
| `object-design` | 13 | 20.6% |
| `testing` | 13 | 20.6% |
| `invariant-shape` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |
| `web-search` | 1 | 1.6% |

## All time

155 sessions.

**Ran to an end without a report:** 21 of 151 sessions whose last run the core recorded as `completed` — 13.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**64,546,403 tokens** over 172 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the 168 of 172 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 254,623 | 830,707 | 2,018,215 | 2,174,418 | 64,546,403 |
| messages per session | 34 | 96 | 164 | 191 | 6,963 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 61 | 39.4% |
| `engineer` | 54 | 34.8% |
| `atomaton` | 34 | 21.9% |
| `architect` | 6 | 3.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 878 | 34 | 16 | 3.9% |
| `read` | 453 | 11 | 1 | 2.4% |
| `grep` | 222 | 8 | 0 | 3.6% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 98 | 0 | 0 | 0% |
| `create_pr` | 97 | 30 | 0 | 30.9% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 90 | 3 | 0 | 3.3% |
| `load_skill` | 63 | 0 | 0 | 0% |
| `merge_pr` | 51 | 0 | 0 | 0% |
| `request_close_issue` | 50 | 0 | 0 | 0% |
| `get_issue` | 48 | 0 | 0 | 0% |
| `get_issue_comments` | 37 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 26 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `get_job_log` | 21 | 1 | 0 | 4.8% |
| `list` | 21 | 0 | 0 | 0% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 4 | 0 | 22.2% |
| `get_workflow_run` | 17 | 0 | 0 | 0% |
| `list_workflow_runs` | 17 | 0 | 0 | 0% |
| `update_pr` | 16 | 2 | 0 | 12.5% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `get_check_runs` | 13 | 1 | 0 | 7.7% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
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
| `other` | 469 | 53.4% |
| `edit` | 202 | 23% |
| `open` | 106 | 12.1% |
| `verify` | 56 | 6.4% |
| `search` | 45 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 34 | 54% |
| `object-design` | 13 | 20.6% |
| `testing` | 13 | 20.6% |
| `invariant-shape` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |
| `web-search` | 1 | 1.6% |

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
| `atomaton-github-mcp/check_merge_readiness` | 19 | 176 | 9.3 | `api graphql` 24, `api repos/:repo/actions/runs` 19, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 19, `api repos/:repo/issues/:n/comments` 19, `api repos/:repo/pulls/:n/files` 19, `pr view` 19, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/rules/branches/atomaton/issue-186` 9, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1 |
| `atomaton-github-mcp/commit_and_push` | 11 | 142 | 12.9 | `api graphql` 37, `api repos/:repo/issues/:n` 30, `api repos/:repo/issues/:n/comments` 29, `pr list` 11, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/pulls/:n/files` 5, `run list` 5, `workflow run` 5, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 3, `api repos/:repo/pulls` 3, `api repos/:repo/actions/runs/:n/jobs` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/create_pr` | 6 | 142 | 23.7 | `api graphql` 36, `api repos/:repo/issues/:n/comments` 33, `api repos/:repo/issues/:n` 24, `api repos/:repo/collaborators` 6, `api repos/:repo/issues/comments/:n` 6, `api repos/:repo/pulls/:n/files` 6, `issue comment` 6, `pr create` 6, `run list` 6, `workflow run` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 3, `api repos/:repo/pulls` 3, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 29 | 134 | 4.6 | `api graphql` 105, `issue view` 29 |
| `atomaton-github-mcp/merge_pr` | 3 | 99 | 33.0 | `api repos/:repo/issues/:n/comments` 26, `api graphql` 22, `api repos/:repo/issues/:n` 15, `api repos/:repo/actions/runs` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/pulls` 3, `api repos/:repo/pulls/:n/files` 3, `pr merge` 3, `pr view` 3, `workflow run` 3, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/rules/branches/atomaton/issue-186` 1 |
| `atomaton-github-mcp/request_close_issue` | 3 | 94 | 31.3 | `api graphql` 34, `api repos/:repo/issues/:n/comments` 33, `api repos/:repo/issues/:n` 9, `issue comment` 4, `run list` 4, `issue view` 3, `issue close` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `workflow run` 1 |
| `atomaton-github-mcp/create_sub_issue` | 5 | 61 | 12.2 | `api graphql` 20, `api repos/:repo/issues/:n` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/collaborators` 5, `issue create` 5, `issue list` 5, `label create` 5, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-mcp-server/launch_sub_agent` | 2 | 49 | 24.5 | `api graphql` 14, `api repos/:repo/issues/:n/comments` 11, `api repos/:repo/issues/:n` 9, `issue comment` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/ref/heads/atomaton/issue-186` 2, `workflow run` 2, `issue edit` 1, `label create` 1, `run list` 1, `workflow view` 1 |
| `atomaton-search-mcp/search_issues` | 8 | 39 | 4.9 | `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/issues` 14, `api rate_limit` 3 |
| `atomaton-github-mcp/update_pr` | 2 | 30 | 15.0 | `api repos/:repo/issues/:n` 10, `api repos/:repo/issues/:n/comments` 8, `api graphql` 6, `api repos/:repo/collaborators` 2, `pr edit` 2, `pr view` 2 |
| `atomaton-github-mcp/get_issue` | 6 | 25 | 4.2 | `api graphql` 19, `issue view` 6 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/merge_base_into_branch` | 1 | 16 | 16.0 | `api graphql` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/pulls` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_job_log` | 10 | 10 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 10 |
| `atomaton-github-mcp/get_pr` | 9 | 9 | 1.0 | `pr view` 9 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_workflow_run` | 3 | 6 | 2.0 | `api repos/:repo/actions/runs/:n` 3, `api repos/:repo/actions/runs/:n/jobs` 3 |
| `atomaton-github-mcp/get_pr_diff` | 5 | 5 | 1.0 | `api repos/:repo/pulls/:n` 5 |
| `atomaton-github-mcp/get_pr_reviews` | 4 | 4 | 1.0 | `pr view` 4 |
| `atomaton-github-mcp/get_check_runs` | 3 | 3 | 1.0 | `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_branch` | 2 | 2 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 259 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 144 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 50 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 39 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 4 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 1970 |
| Atomaton Runner | `api graphql` | 519 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 454 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 308 |
| Atomaton Runner | `run list` | 155 |
| Atomaton Runner | `pr view` | 72 |
| Atomaton Runner | `api repos/:repo/rules/branches/atomaton/issue-186` | 42 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 32 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 31 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 29 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 27 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 26 |
| Atomaton Runner | `api rate_limit` | 24 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 21 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 20 |
| Atomaton Runner | `issue view` | 17 |
| Atomaton Runner | `pr list` | 17 |
| Atomaton Runner | `api repos/:repo/collaborators` | 16 |
| Atomaton Runner | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 16 |
| Atomaton Runner | `workflow run` | 15 |
| Atomaton Runner | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 11 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` | 10 |
| Atomaton Runner | `api repos/:repo/pulls` | 9 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 9 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 9 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 8 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 7 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` | 7 |
| Atomaton Runner | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 6 |
| Atomaton Runner | `issue comment` | 6 |
| Atomaton Runner | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 4 |
| Atomaton Runner | `label create` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Runner | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `pr create` | 2 |
| Atomaton Runner | `pr edit` | 2 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/issue-192/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-192` | 1 |
| Atomaton Runner | `issue close` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| Atomaton Runner | `workflow view` | 1 |
| **Atomaton Validate PR** | (all) | 211 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 36 |
| Atomaton Validate PR | `api graphql` | 30 |
| Atomaton Validate PR | `run list` | 28 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 17 |
| Atomaton Validate PR | `pr view` | 15 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 11 |
| Atomaton Validate PR | `workflow run` | 9 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 6 |
| Atomaton Validate PR | `workflow view` | 6 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
| **Atomaton Patrol** | (all) | 162 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 76 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 32 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 5 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Check** | (all) | 134 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 34 |
| Atomaton Check | `api graphql` | 31 |
| Atomaton Check | `api repos/:repo/issues/:n` | 28 |
| Atomaton Check | `run list` | 6 |
| Atomaton Check | `workflow run` | 6 |
| Atomaton Check | `api repos/:repo/collaborators/yuma-seno/permission` | 5 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 5 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Check | `pr view` | 4 |
| Atomaton Check | `issue edit` | 2 |
| Atomaton Check | `label create` | 2 |
| Atomaton Check | `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e823d1dd245b79ed53726e6f0ee1ea984612bfab/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Check | `issue comment` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 2479 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 05:00 | 3 | 98 | 20 | Atomaton Patrol: 96, Atomaton New Release: 2 |
| 2026-12-31 06:00 | 10 | 212 | 27 | Atomaton Patrol: 112, Atomaton Validate PR: 57, Atomaton PR Closed: 13, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton Update: 19, Atomaton New Release: 4 |
| 2026-12-31 07:00 | 4 | 201 | 53 | Atomaton Patrol: 96, Atomaton New Release: 2, Atomaton Manual Comment: 103 |
| 2026-12-31 08:00 | 4 | 236 | 57 | Atomaton Patrol: 98, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-31 09:00 | 21 | 1759 | 387 | Atomaton Patrol: 210, Atomaton Manual Comment: 194, Atomaton Validate PR: 141, Atomaton Check: 55, Atomaton Runner: 1157, Atomaton New Release: 2 |
| 2026-12-31 10:00 | 20 | 1538 | 277 | Atomaton Runner: 1152, Atomaton Patrol: 162, Atomaton Validate PR: 124, Atomaton Check: 98, Atomaton New Release: 2 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 05:00 | 4986 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 06:00 | 4927 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4972 / 5000 | 4914 / 5000 |
| 2026-12-31 07:00 | 4923 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4957 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4738 / 5000 | 4811 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 10:00 | 4650 / 5000 | 4751 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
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
| **52944708050#1** |  |  | 107 | 29 | 78 | 21 |
| 52944708050 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 30 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52944708050 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 32 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api graphql` | 6 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52944708050 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52944708050 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52944708050 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52944934035#1** |  |  | 62 | 16 |  |  |
| 52944934035 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52944934035 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52944934035 | Atomaton Check / signal-validation | `api repos/:repo/commits/e823d1dd245b79ed53726e6f0ee1ea984612bfab/check-runs` | 1 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `api graphql` | 19 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `api repos/:repo/issues/:n/comments` | 17 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `api repos/:repo/issues/:n` | 12 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `issue edit` | 2 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `label create` | 2 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `run list` | 2 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `workflow run` | 2 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |  |  |  |
| 52944934035 | Atomaton Check / launch-gate | `issue comment` | 1 |  |  |  |
| **52944629458#1** |  |  | 142 | 36 | 57 | 27 |
| 52944629458 | Atomaton Runner / run | `api graphql` | 43 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 33 |  |  |  |
| 52944629458 | Atomaton Runner / run | `run list` | 20 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 16 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52944629458 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| 52944629458 | Atomaton Runner / run | `workflow view` | 1 |  |  |  |
| **52945685986#1** |  |  | 2 | 0 |  |  |
| 52945685986 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52945685986 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52946702639#1** |  |  | 8 | 1 |  |  |
| 52946702639 | Atomaton Validate PR / validate | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 2 |  |  |  |
| 52946702639 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52946702639 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52946702639 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52946702639 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52946702639 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52946702639 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52945764690#1** |  |  | 170 | 20 | -331 | -234 |
| 52945764690 | Atomaton Runner / run | `api graphql` | 67 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 37 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52945764690 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 52945764690 | Atomaton Runner / run | `issue view` | 5 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 3 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/pulls` | 3 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` | 2 |  |  |  |
| 52945764690 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52945764690 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52945764690 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52945764690 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52945764690 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 52945764690 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52946784829#1** |  |  | 18 | 0 |  |  |
| 52946784829 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52946784829 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 1 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52946784829 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52946805296#1** |  |  | 8 | 1 |  |  |
| 52946805296 | Atomaton Validate PR / validate | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 2 |  |  |  |
| 52946805296 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52946805296 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52946805296 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52946805296 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52946805296 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52946805296 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52946876600#1** |  |  | 18 | 0 |  |  |
| 52946876600 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52946876600 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 1 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52946876600 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52945788587#1** |  |  | 166 | 20 | -322 | -232 |
| 52945788587 | Atomaton Runner / run | `api graphql` | 63 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 38 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52945788587 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 52945788587 | Atomaton Runner / run | `issue view` | 4 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 3 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/pulls` | 3 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` | 2 |  |  |  |
| 52945788587 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52945788587 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52945788587 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52945788587 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52945788587 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 52945788587 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52947187737#1** |  |  | 46 | 8 |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 2 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 52947187737 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52947205913#1** |  |  | 46 | 8 |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 2 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 52947205913 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52947331450#1** |  |  | 161 | 39 | 35 | 36 |
| 52947331450 | Atomaton Runner / run | `api graphql` | 41 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52947331450 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52947331450 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 5 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 4 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` | 3 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52947331450 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52947331450 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52947328308#1** |  |  | 161 | 39 | 46 | 48 |
| 52947328308 | Atomaton Runner / run | `api graphql` | 41 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52947328308 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52947328308 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 5 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 3 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` | 3 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52947328308 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52947328308 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52948536047#1** |  |  | 8 | 1 |  |  |
| 52948536047 | Atomaton Validate PR / validate | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 2 |  |  |  |
| 52948536047 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52948536047 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52948536047 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52948536047 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52948536047 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52948536047 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52948651407#1** |  |  | 0 | 0 |  |  |
| **52947826283#1** |  |  | 176 | 39 | 49 | 33 |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 46 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 35 |  |  |  |
| 52947826283 | Atomaton Runner / run | `run list` | 15 |  |  |  |
| 52947826283 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 3 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 1 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52947826283 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52947826283 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52948689963#1** |  |  | 8 | 1 |  |  |
| 52948689963 | Atomaton Validate PR / validate | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 2 |  |  |  |
| 52948689963 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52948689963 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52948689963 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52948689963 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52948689963 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52948689963 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52948734525#1** |  |  | 55 | 0 | 64 | 9 |
| 52948734525 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52948734525 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 46 |  |  |  |
| 52948734525 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52948734525 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52948734525 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52948734525 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
