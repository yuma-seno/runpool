# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 137 | 2.2% | 65 | 763 | 8 | 10.3 |
| Last 30 days | 382 | 0.8% | 38 | 1,414 | 6 | 7.2 |
| Last year | 382 | 0.8% | 38 | 1,414 | 6 | 7.2 |
| All time | 382 | 0.8% | 38 | 1,414 | 6 | 7.2 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 379 |
| `failed` | 3 |

## Last 7 days

49 sessions.

**Ran to an end without a report:** 14 of 49 sessions whose last run the core recorded as `completed` — 28.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,309,770 tokens** over 73 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.7% of that prompt was served from cache**, over the 71 of 73 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 449,714 | 1,617,222 | 3,269,361 | 3,269,361 | 48,309,770 |
| messages per session | 81 | 132 | 164 | 164 | 4,090 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 21 | 42.9% |
| `engineer` | 20 | 40.8% |
| `atomaton` | 7 | 14.3% |
| `architect` | 1 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 434 | 10 | 9 | 2.3% |
| `read` | 427 | 4 | 0 | 0.9% |
| `grep` | 142 | 5 | 0 | 3.5% |
| `load_skill` | 90 | 0 | 0 | 0% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `fetch` | 71 | 1 | 0 | 1.4% |
| `get_job_log` | 50 | 4 | 0 | 8% |
| `get_issue_comments` | 46 | 0 | 0 | 0% |
| `commit_and_push` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 37 | 0 | 0 | 0% |
| `get_pr` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 23 | 0 | 0 | 0% |
| `create_pr` | 22 | 0 | 0 | 0% |
| `update_pr` | 19 | 1 | 0 | 5.3% |
| `list_workflow_runs` | 18 | 0 | 0 | 0% |
| `edit` | 15 | 2 | 0 | 13.3% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_check_runs` | 11 | 1 | 0 | 9.1% |
| `search_issues` | 11 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 0 | 0 | 0% |
| `get_issue_family` | 8 | 0 | 3 | 0% |
| `get_branch` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 5 | 1 | 0 | 20% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 1 | 0 | 1 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 274 | 63.1% |
| `edit` | 96 | 22.1% |
| `open` | 44 | 10.1% |
| `verify` | 12 | 2.8% |
| `search` | 8 | 1.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 43 | 47.8% |
| `testing` | 22 | 24.4% |
| `object-design` | 21 | 23.3% |
| `invariant-shape` | 4 | 4.4% |

## Last 30 days

169 sessions.

**Ran to an end without a report:** 29 of 169 sessions whose last run the core recorded as `completed` — 17.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**88,367,818 tokens** over 200 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 196 of 200 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 303,894 | 903,122 | 2,174,418 | 3,269,361 | 88,367,818 |
| messages per session | 44 | 105 | 164 | 191 | 8,632 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 68 | 40.2% |
| `engineer` | 61 | 36.1% |
| `atomaton` | 34 | 20.1% |
| `architect` | 6 | 3.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,055 | 39 | 18 | 3.7% |
| `read` | 646 | 13 | 1 | 2% |
| `grep` | 280 | 9 | 0 | 3.2% |
| `check_merge_readiness` | 139 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `commit_and_push` | 106 | 3 | 0 | 2.8% |
| `fetch` | 105 | 6 | 0 | 5.7% |
| `create_pr` | 103 | 30 | 0 | 29.1% |
| `load_skill` | 103 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_issue_comments` | 54 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr` | 42 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 31 | 2 | 0 | 6.5% |
| `list_workflow_runs` | 28 | 0 | 0 | 0% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 24 | 5 | 0 | 20.8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 20 | 4 | 0 | 20% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_issue_family` | 8 | 0 | 3 | 0% |
| `list_prs` | 7 | 1 | 0 | 14.3% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 598 | 56.7% |
| `edit` | 232 | 22% |
| `open` | 117 | 11.1% |
| `verify` | 59 | 5.6% |
| `search` | 49 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 52 | 50.5% |
| `testing` | 23 | 22.3% |
| `object-design` | 22 | 21.4% |
| `invariant-shape` | 4 | 3.9% |
| `pipeline-setup` | 1 | 1% |
| `web-search` | 1 | 1% |

## Last year

169 sessions.

**Ran to an end without a report:** 29 of 169 sessions whose last run the core recorded as `completed` — 17.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**88,367,818 tokens** over 200 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 196 of 200 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 303,894 | 903,122 | 2,174,418 | 3,269,361 | 88,367,818 |
| messages per session | 44 | 105 | 164 | 191 | 8,632 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 68 | 40.2% |
| `engineer` | 61 | 36.1% |
| `atomaton` | 34 | 20.1% |
| `architect` | 6 | 3.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,055 | 39 | 18 | 3.7% |
| `read` | 646 | 13 | 1 | 2% |
| `grep` | 280 | 9 | 0 | 3.2% |
| `check_merge_readiness` | 139 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `commit_and_push` | 106 | 3 | 0 | 2.8% |
| `fetch` | 105 | 6 | 0 | 5.7% |
| `create_pr` | 103 | 30 | 0 | 29.1% |
| `load_skill` | 103 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_issue_comments` | 54 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr` | 42 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 31 | 2 | 0 | 6.5% |
| `list_workflow_runs` | 28 | 0 | 0 | 0% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 24 | 5 | 0 | 20.8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 20 | 4 | 0 | 20% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_issue_family` | 8 | 0 | 3 | 0% |
| `list_prs` | 7 | 1 | 0 | 14.3% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 598 | 56.7% |
| `edit` | 232 | 22% |
| `open` | 117 | 11.1% |
| `verify` | 59 | 5.6% |
| `search` | 49 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 52 | 50.5% |
| `testing` | 23 | 22.3% |
| `object-design` | 22 | 21.4% |
| `invariant-shape` | 4 | 3.9% |
| `pipeline-setup` | 1 | 1% |
| `web-search` | 1 | 1% |

## All time

174 sessions.

**Ran to an end without a report:** 29 of 169 sessions whose last run the core recorded as `completed` — 17.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**88,367,818 tokens** over 200 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 196 of 200 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 303,894 | 903,122 | 2,174,418 | 3,269,361 | 88,367,818 |
| messages per session | 41 | 101 | 164 | 191 | 8,672 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 72 | 41.4% |
| `engineer` | 62 | 35.6% |
| `atomaton` | 34 | 19.5% |
| `architect` | 6 | 3.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,055 | 39 | 18 | 3.7% |
| `read` | 646 | 13 | 1 | 2% |
| `grep` | 280 | 9 | 0 | 3.2% |
| `check_merge_readiness` | 139 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `commit_and_push` | 106 | 3 | 0 | 2.8% |
| `fetch` | 105 | 6 | 0 | 5.7% |
| `create_pr` | 103 | 30 | 0 | 29.1% |
| `load_skill` | 103 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_issue_comments` | 54 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr` | 42 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 31 | 2 | 0 | 6.5% |
| `list_workflow_runs` | 28 | 0 | 0 | 0% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `launch_sub_agent` | 24 | 5 | 0 | 20.8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 20 | 4 | 0 | 20% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_issue_family` | 8 | 0 | 3 | 0% |
| `list_prs` | 7 | 1 | 0 | 14.3% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 598 | 56.7% |
| `edit` | 232 | 22% |
| `open` | 117 | 11.1% |
| `verify` | 59 | 5.6% |
| `search` | 49 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 52 | 50.5% |
| `testing` | 23 | 22.3% |
| `object-design` | 22 | 21.4% |
| `invariant-shape` | 4 | 3.9% |
| `pipeline-setup` | 1 | 1% |
| `web-search` | 1 | 1% |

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
| `atomaton-github-mcp/check_merge_readiness` | 51 | 499 | 9.8 | `api graphql` 88, `pr view` 53, `api repos/:repo/actions/runs` 51, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 51, `api repos/:repo/issues/:n/comments` 51, `api repos/:repo/pulls/:n/files` 51, `api repos/:repo/rules/branches/atomaton/issue-186` 41, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 24 | 446 | 18.6 | `api repos/:repo/issues/:n` 116, `api graphql` 112, `api repos/:repo/issues/:n/comments` 105, `pr list` 24, `api repos/:repo/collaborators/yuma-seno/permission` 17, `api repos/:repo/pulls/:n/files` 15, `run list` 15, `workflow run` 15, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 5, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/request_close_issue` | 8 | 346 | 43.3 | `api graphql` 153, `api repos/:repo/issues/:n/comments` 99, `api repos/:repo/issues/:n` 35, `issue comment` 14, `run list` 12, `issue view` 8, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1 |
| `atomaton-github-mcp/merge_pr` | 8 | 344 | 43.0 | `api repos/:repo/issues/:n/comments` 90, `api graphql` 89, `api repos/:repo/issues/:n` 71, `api repos/:repo/actions/runs` 8, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 8, `api repos/:repo/collaborators/yuma-seno/permission` 8, `api repos/:repo/pulls/:n/files` 8, `pr view` 8, `workflow run` 8, `api repos/:repo/pulls` 7, `pr merge` 7, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `issue comment` 1 |
| `atomaton-github-mcp/create_pr` | 10 | 271 | 27.1 | `api graphql` 75, `api repos/:repo/issues/:n/comments` 63, `api repos/:repo/issues/:n` 50, `api repos/:repo/collaborators` 10, `api repos/:repo/issues/comments/:n` 10, `api repos/:repo/pulls/:n/files` 10, `issue comment` 10, `pr create` 10, `run list` 10, `workflow run` 10, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 43 | 200 | 4.7 | `api graphql` 157, `issue view` 43 |
| `atomaton-github-mcp/update_pr` | 10 | 150 | 15.0 | `api repos/:repo/issues/:n` 50, `api repos/:repo/issues/:n/comments` 40, `api graphql` 30, `api repos/:repo/collaborators` 10, `pr edit` 10, `pr view` 10 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-search-mcp/search_issues` | 9 | 57 | 6.3 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 15, `api repos/:repo/issues/:n` 4, `api graphql` 3, `api rate_limit` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_workflow_run` | 25 | 50 | 2.0 | `api repos/:repo/actions/runs/:n` 25, `api repos/:repo/actions/runs/:n/jobs` 25 |
| `atomaton-github-mcp/get_issue` | 9 | 40 | 4.4 | `api graphql` 31, `issue view` 9 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/get_job_log` | 32 | 32 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 32 |
| `atomaton-github-mcp/get_pr` | 25 | 25 | 1.0 | `pr view` 25 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/get_pr_diff` | 17 | 17 | 1.0 | `api repos/:repo/pulls/:n` 17 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 12 | 12 | 1.0 | `api repos/:repo/actions/runs` 6, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_branch` | 6 | 6 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/get_check_runs` | 6 | 6 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 5 | 5 | 1.0 | `pr view` 5 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 403 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 301 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 93 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 44 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 26 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 1976 |
| Atomaton Runner | `api graphql` | 474 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 416 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 333 |
| Atomaton Runner | `run list` | 156 |
| Atomaton Runner | `pr view` | 89 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 54 |
| Atomaton Runner | `api repos/:repo/rules/branches/atomaton/issue-186` | 52 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 37 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 32 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 31 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 29 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 28 |
| Atomaton Runner | `api rate_limit` | 27 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 21 |
| Atomaton Runner | `pr list` | 18 |
| Atomaton Runner | `api repos/:repo/collaborators` | 16 |
| Atomaton Runner | `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` | 16 |
| Atomaton Runner | `workflow run` | 15 |
| Atomaton Runner | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 14 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 12 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 12 |
| Atomaton Runner | `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` | 10 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` | 9 |
| Atomaton Runner | `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` | 6 |
| Atomaton Runner | `issue comment` | 6 |
| Atomaton Runner | `api repos/:repo/pulls` | 4 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 3 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 3 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `issue close` | 2 |
| Atomaton Runner | `issue view` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `pr edit` | 2 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/issue-186/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-201` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| Atomaton Runner | `search code` | 1 |
| **Atomaton Validate PR** | (all) | 308 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 56 |
| Atomaton Validate PR | `api graphql` | 51 |
| Atomaton Validate PR | `run list` | 44 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 29 |
| Atomaton Validate PR | `pr view` | 20 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 11 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 11 |
| Atomaton Validate PR | `workflow run` | 11 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 10 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 9 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 5 |
| Atomaton Validate PR | `workflow view` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` | 2 |
| Atomaton Validate PR | `issue comment` | 1 |
| **Atomaton Patrol** | (all) | 271 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 90 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 70 |
| Atomaton Patrol | `api graphql` | 55 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 5 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 5 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 1 |
| **Atomaton Merge Queue** | (all) | 107 |
| Atomaton Merge Queue | `api repos/:repo/issues/:n/comments` | 26 |
| Atomaton Merge Queue | `api graphql` | 25 |
| Atomaton Merge Queue | `api repos/:repo/issues/:n` | 23 |
| Atomaton Merge Queue | `pr view` | 6 |
| Atomaton Merge Queue | `api repos/:repo/pulls` | 3 |
| Atomaton Merge Queue | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Merge Queue | `api repos/:repo/actions/runs` | 2 |
| Atomaton Merge Queue | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Merge Queue | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Merge Queue | `api repos/:repo/rules/branches/atomaton/issue-186` | 2 |
| Atomaton Merge Queue | `issue comment` | 2 |
| Atomaton Merge Queue | `workflow run` | 2 |
| Atomaton Merge Queue | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Merge Queue | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 1 |
| Atomaton Merge Queue | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 1 |
| Atomaton Merge Queue | `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` | 1 |
| Atomaton Merge Queue | `api repos/:repo/compare/atomaton/issue-186...68283e4fab65eac33ecf5e3e4978dd4b2e9d0110` | 1 |
| Atomaton Merge Queue | `api repos/:repo/git/refs/heads/atomaton/issue-196` | 1 |
| Atomaton Merge Queue | `api repos/:repo/merges` | 1 |
| Atomaton Merge Queue | `pr merge` | 1 |
| Atomaton Merge Queue | `run list` | 1 |
| **Atomaton Check** | (all) | 95 |
| Atomaton Check | `api repos/:repo/issues/:n` | 20 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 20 |
| Atomaton Check | `api graphql` | 15 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 6 |
| Atomaton Check | `pr view` | 6 |
| Atomaton Check | `api repos/:repo/collaborators/yuma-seno/permission` | 5 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 5 |
| Atomaton Check | `run list` | 5 |
| Atomaton Check | `workflow run` | 5 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Check | `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` | 1 |

Total: 2757 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 10:00 | 39 | 3438 | 715 | Atomaton Runner: 2685, Atomaton Patrol: 330, Atomaton Validate PR: 251, Atomaton Check: 170, Atomaton New Release: 2 |
| 2026-12-31 11:00 | 25 | 2069 | 468 | Atomaton Patrol: 323, Atomaton Validate PR: 140, Atomaton Check: 91, Atomaton Runner: 1459, Atomaton New Release: 2, Atomaton Sub-Issue Closed: 51, Atomaton Manual Comment: 3 |
| 2026-12-31 12:00 | 20 | 1810 | 392 | Atomaton Patrol: 240, Atomaton Validate PR: 87, Atomaton Runner: 1383, Atomaton Check: 98, Atomaton New Release: 2 |
| 2026-12-31 13:00 | 3 | 185 | 58 | Atomaton Patrol: 183, Atomaton New Release: 2 |
| 2026-12-31 14:00 | 38 | 2998 | 686 | Atomaton Manual Comment: 357, Atomaton Patrol: 330, Atomaton Validate PR: 270, Atomaton Check: 95, Atomaton Runner: 1837, Atomaton New Release: 2, Atomaton Merge Queue: 107 |
| 2026-12-31 15:00 | 6 | 247 | 38 | Atomaton Validate PR: 54, Atomaton Check: 0, Atomaton Runner: 139, Atomaton Patrol: 54 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 10:00 | 4565 / 5000 | 4728 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 11:00 | 4422 / 5000 | 4668 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 12:00 | 4700 / 5000 | 4817 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 13:00 | 4764 / 5000 | 4848 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 14:00 | 4733 / 5000 | 4805 / 5000 | 30 / 30 | 9 / 10 | unknown | unknown |
| 2026-12-31 15:00 | 4709 / 5000 | 4842 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52982015269#1** |  |  | 155 | 38 | -210 | 24 |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 35 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api graphql` | 33 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 30 |  |  |  |
| 52982015269 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 52982015269 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 3 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` | 1 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52982015269 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **52982469310#1** |  |  | 45 | 10 |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` | 2 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52982469310 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52982516847#1** |  |  | 146 | 43 | 47 | 26 |
| 52982516847 | Atomaton Runner / run | `api graphql` | 28 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52982516847 | Atomaton Runner / run | `run list` | 13 |  |  |  |
| 52982516847 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 6 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 6 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` | 4 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52982516847 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52982516847 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52982516847 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52983128876#1** |  |  | 7 | 1 |  |  |
| 52983128876 | Atomaton Validate PR / validate | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 2 |  |  |  |
| 52983128876 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52983128876 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52983128876 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52983128876 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52983128876 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52982693658#1** |  |  | 177 | 33 | 50 | 29 |
| 52982693658 | Atomaton Runner / run | `api graphql` | 37 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 37 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 31 |  |  |  |
| 52982693658 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52982693658 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` | 7 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` | 4 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-201` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 52982693658 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52983489806#1** |  |  | 45 | 10 |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 2 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52983489806 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52983133443#1** |  |  | 125 | 24 | 30 | 22 |
| 52983133443 | Atomaton Runner / run | `api graphql` | 44 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |  |  |
| 52983133443 | Atomaton Runner / run | `run list` | 8 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` | 2 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52983133443 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/commits/atomaton/issue-186/check-runs` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52983133443 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52983668521#1** |  |  | 151 | 25 | 28 | 22 |
| 52983668521 | Atomaton Runner / run | `api graphql` | 33 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 31 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 30 |  |  |  |
| 52983668521 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52983668521 | Atomaton Runner / run | `run list` | 8 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 5 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` | 3 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52983668521 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52983668521 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52983668521 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52983668521 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52984023310#1** |  |  | 51 | 13 |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/issues/:n` | 12 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api graphql` | 11 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `issue comment` | 2 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `pr view` | 2 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/merges` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/pulls` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `run list` | 1 |  |  |  |
| 52984023310 | Atomaton Merge Queue / advance | `workflow run` | 1 |  |  |  |
| **52984117737#1** |  |  | 8 | 1 |  |  |
| 52984117737 | Atomaton Validate PR / validate | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 2 |  |  |  |
| 52984117737 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52984117737 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52984117737 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52984117737 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52984117737 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52984117737 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52984271591#1** |  |  | 18 | 0 |  |  |
| 52984271591 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52984271591 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 1 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52984271591 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52985312227#1** |  |  | 29 | 5 |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 2 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52985312227 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52985445665#1** |  |  | 56 | 17 |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/issues/:n/comments` | 15 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api graphql` | 14 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/issues/:n` | 11 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `pr view` | 4 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/pulls` | 2 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/commits/68283e4fab65eac33ecf5e3e4978dd4b2e9d0110/check-runs` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/compare/atomaton/issue-186...68283e4fab65eac33ecf5e3e4978dd4b2e9d0110` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/git/refs/heads/atomaton/issue-196` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `pr merge` | 1 |  |  |  |
| 52985445665 | Atomaton Merge Queue / advance | `workflow run` | 1 |  |  |  |
| **52985550325#1** |  |  | 152 | 24 | 17 | 23 |
| 52985550325 | Atomaton Runner / run | `api graphql` | 64 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 21 |  |  |  |
| 52985550325 | Atomaton Runner / run | `run list` | 8 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` | 2 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52985550325 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `pr view` | 1 |  |  |  |
| 52985550325 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52986565500#1** |  |  | 8 | 1 |  |  |
| 52986565500 | Atomaton Validate PR / validate | `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` | 2 |  |  |  |
| 52986565500 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52986565500 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52986565500 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52986565500 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52986565500 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52986565500 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52986652330#1** |  |  | 0 | 0 |  |  |
| **52985919095#1** |  |  | 139 | 27 | 28 | 22 |
| 52985919095 | Atomaton Runner / run | `api graphql` | 46 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 29 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 52985919095 | Atomaton Runner / run | `run list` | 17 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 6 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52985919095 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52985919095 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52985919095 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52985919095 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 52985919095 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52986975328#1** |  |  | 54 | 0 | 42 | 3 |
| 52986975328 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52986975328 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 36 |  |  |  |
| 52986975328 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52986975328 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52986975328 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52986975328 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52986975328 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52987102302#1** |  |  | 7 | 1 |  |  |
| 52987102302 | Atomaton Validate PR / validate | `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` | 2 |  |  |  |
| 52987102302 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52987102302 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52987102302 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52987102302 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52987102302 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52987704935#1** |  |  | 39 | 9 |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api graphql` | 8 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` | 2 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52987704935 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
