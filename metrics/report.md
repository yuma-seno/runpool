# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 148 | 2% | 67 | 763 | 8 | 10.3 |
| Last 30 days | 393 | 0.8% | 39 | 1,414 | 6 | 7.2 |
| Last year | 393 | 0.8% | 39 | 1,414 | 6 | 7.2 |
| All time | 393 | 0.8% | 39 | 1,414 | 6 | 7.2 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 390 |
| `failed` | 3 |

## Last 7 days

53 sessions.

**Ran to an end without a report:** 14 of 53 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**52,682,113 tokens** over 77 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.9% of that prompt was served from cache**, over the 75 of 77 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 461,393 | 1,691,936 | 3,269,361 | 3,269,361 | 52,682,113 |
| messages per session | 81 | 117 | 164 | 164 | 4,355 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 43.4% |
| `engineer` | 21 | 39.6% |
| `atomaton` | 8 | 15.1% |
| `architect` | 1 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 475 | 4 | 0 | 0.8% |
| `bash` | 456 | 10 | 9 | 2.2% |
| `grep` | 145 | 5 | 0 | 3.4% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 83 | 0 | 0 | 0% |
| `fetch` | 72 | 1 | 0 | 1.4% |
| `get_job_log` | 50 | 4 | 0 | 8% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 45 | 0 | 0 | 0% |
| `get_workflow_run` | 37 | 0 | 0 | 0% |
| `get_pr` | 32 | 0 | 0 | 0% |
| `create_pr` | 23 | 0 | 0 | 0% |
| `get_pr_diff` | 23 | 0 | 0 | 0% |
| `list_workflow_runs` | 20 | 0 | 0 | 0% |
| `update_pr` | 19 | 1 | 0 | 5.3% |
| `edit` | 15 | 2 | 0 | 13.3% |
| `get_issue` | 14 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `get_check_runs` | 11 | 1 | 0 | 9.1% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `search_issues` | 11 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 0 | 0 | 0% |
| `launch_sub_agent` | 8 | 0 | 0 | 0% |
| `get_branch` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate` | 5 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 1 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 289 | 63.4% |
| `edit` | 99 | 21.7% |
| `open` | 46 | 10.1% |
| `verify` | 12 | 2.6% |
| `search` | 10 | 2.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 44 | 48.4% |
| `testing` | 22 | 24.2% |
| `object-design` | 21 | 23.1% |
| `invariant-shape` | 4 | 4.4% |

## Last 30 days

173 sessions.

**Ran to an end without a report:** 29 of 173 sessions whose last run the core recorded as `completed` — 16.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**92,740,161 tokens** over 204 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.5% of that prompt was served from cache**, over the 200 of 204 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 306,429 | 903,122 | 2,174,418 | 3,269,361 | 92,740,161 |
| messages per session | 44 | 105 | 164 | 191 | 8,897 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 70 | 40.5% |
| `engineer` | 62 | 35.8% |
| `atomaton` | 35 | 20.2% |
| `architect` | 6 | 3.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,077 | 39 | 18 | 3.6% |
| `read` | 694 | 13 | 1 | 1.9% |
| `grep` | 283 | 9 | 0 | 3.2% |
| `check_merge_readiness` | 144 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `commit_and_push` | 107 | 3 | 0 | 2.8% |
| `fetch` | 106 | 6 | 0 | 5.7% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `get_issue_comments` | 55 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `get_pr` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 7 | 1 | 0 | 14.3% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 613 | 56.9% |
| `edit` | 235 | 21.8% |
| `open` | 119 | 11% |
| `verify` | 59 | 5.5% |
| `search` | 51 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 51% |
| `testing` | 23 | 22.1% |
| `object-design` | 22 | 21.2% |
| `invariant-shape` | 4 | 3.8% |
| `pipeline-setup` | 1 | 1% |
| `web-search` | 1 | 1% |

## Last year

173 sessions.

**Ran to an end without a report:** 29 of 173 sessions whose last run the core recorded as `completed` — 16.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**92,740,161 tokens** over 204 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.5% of that prompt was served from cache**, over the 200 of 204 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 306,429 | 903,122 | 2,174,418 | 3,269,361 | 92,740,161 |
| messages per session | 44 | 105 | 164 | 191 | 8,897 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 70 | 40.5% |
| `engineer` | 62 | 35.8% |
| `atomaton` | 35 | 20.2% |
| `architect` | 6 | 3.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,077 | 39 | 18 | 3.6% |
| `read` | 694 | 13 | 1 | 1.9% |
| `grep` | 283 | 9 | 0 | 3.2% |
| `check_merge_readiness` | 144 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `commit_and_push` | 107 | 3 | 0 | 2.8% |
| `fetch` | 106 | 6 | 0 | 5.7% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `get_issue_comments` | 55 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `get_pr` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 7 | 1 | 0 | 14.3% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 613 | 56.9% |
| `edit` | 235 | 21.8% |
| `open` | 119 | 11% |
| `verify` | 59 | 5.5% |
| `search` | 51 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 51% |
| `testing` | 23 | 22.1% |
| `object-design` | 22 | 21.2% |
| `invariant-shape` | 4 | 3.8% |
| `pipeline-setup` | 1 | 1% |
| `web-search` | 1 | 1% |

## All time

183 sessions.

**Ran to an end without a report:** 29 of 173 sessions whose last run the core recorded as `completed` — 16.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 10 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**92,740,161 tokens** over 204 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.5% of that prompt was served from cache**, over the 200 of 204 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 306,429 | 903,122 | 2,174,418 | 3,269,361 | 92,740,161 |
| messages per session | 39 | 101 | 164 | 191 | 8,962 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 79 | 43.2% |
| `engineer` | 63 | 34.4% |
| `atomaton` | 35 | 19.1% |
| `architect` | 6 | 3.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,077 | 39 | 18 | 3.6% |
| `read` | 694 | 13 | 1 | 1.9% |
| `grep` | 283 | 9 | 0 | 3.2% |
| `check_merge_readiness` | 144 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `commit_and_push` | 107 | 3 | 0 | 2.8% |
| `fetch` | 106 | 6 | 0 | 5.7% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `get_issue_comments` | 55 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `get_pr` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 7 | 1 | 0 | 14.3% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 613 | 56.9% |
| `edit` | 235 | 21.8% |
| `open` | 119 | 11% |
| `verify` | 59 | 5.5% |
| `search` | 51 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 51% |
| `testing` | 23 | 22.1% |
| `object-design` | 22 | 21.2% |
| `invariant-shape` | 4 | 3.8% |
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
| `atomaton-github-mcp/check_merge_readiness` | 52 | 508 | 9.8 | `api graphql` 89, `pr view` 54, `api repos/:repo/actions/runs` 52, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 52, `api repos/:repo/issues/:n/comments` 52, `api repos/:repo/pulls/:n/files` 52, `api repos/:repo/rules/branches/atomaton/issue-186` 41, `api repos/:repo/rules/branches/main` 11, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 25 | 459 | 18.4 | `api repos/:repo/issues/:n` 120, `api graphql` 112, `api repos/:repo/issues/:n/comments` 109, `pr list` 25, `api repos/:repo/collaborators/yuma-seno/permission` 17, `api repos/:repo/pulls/:n/files` 16, `run list` 16, `workflow run` 16, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 9 | 399 | 44.3 | `api graphql` 114, `api repos/:repo/issues/:n/comments` 100, `api repos/:repo/issues/:n` 79, `api repos/:repo/actions/runs` 9, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 9, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/pulls/:n/files` 9, `pr view` 9, `workflow run` 9, `api repos/:repo/pulls` 8, `pr merge` 8, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 3, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `issue comment` 1 |
| `atomaton-github-mcp/request_close_issue` | 8 | 346 | 43.3 | `api graphql` 153, `api repos/:repo/issues/:n/comments` 99, `api repos/:repo/issues/:n` 35, `issue comment` 14, `run list` 12, `issue view` 8, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1 |
| `atomaton-github-mcp/create_pr` | 10 | 271 | 27.1 | `api graphql` 75, `api repos/:repo/issues/:n/comments` 63, `api repos/:repo/issues/:n` 50, `api repos/:repo/collaborators` 10, `api repos/:repo/issues/comments/:n` 10, `api repos/:repo/pulls/:n/files` 10, `issue comment` 10, `pr create` 10, `run list` 10, `workflow run` 10, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 43 | 200 | 4.7 | `api graphql` 157, `issue view` 43 |
| `atomaton-github-mcp/update_pr` | 10 | 150 | 15.0 | `api repos/:repo/issues/:n` 50, `api repos/:repo/issues/:n/comments` 40, `api graphql` 30, `api repos/:repo/collaborators` 10, `pr edit` 10, `pr view` 10 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-search-mcp/search_issues` | 9 | 57 | 6.3 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 15, `api repos/:repo/issues/:n` 4, `api graphql` 3, `api rate_limit` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_workflow_run` | 25 | 50 | 2.0 | `api repos/:repo/actions/runs/:n` 25, `api repos/:repo/actions/runs/:n/jobs` 25 |
| `atomaton-github-mcp/get_issue` | 10 | 45 | 4.5 | `api graphql` 35, `issue view` 10 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/get_job_log` | 32 | 32 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 32 |
| `atomaton-github-mcp/get_pr` | 25 | 25 | 1.0 | `pr view` 25 |
| `atomaton-github-public-mcp/search_public_issues` | 10 | 20 | 2.0 | `api rate_limit` 10, `api search/issues` 10 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-mcp/get_pr_diff` | 18 | 18 | 1.0 | `api repos/:repo/pulls/:n` 18 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 12 | 12 | 1.0 | `api repos/:repo/actions/runs` 6, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_branch` | 6 | 6 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/get_check_runs` | 6 | 6 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 6 | 6 | 1.0 | `pr view` 6 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 430 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 310 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 96 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 45 | 0 | 0.0 |  |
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
| **Atomaton Validate PR** | (all) | 159 |
| Atomaton Validate PR | `release download` | 28 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 25 |
| Atomaton Validate PR | `pr view` | 20 |
| Atomaton Validate PR | `run list` | 12 |
| Atomaton Validate PR | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 7 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 7 |
| Atomaton Validate PR | `api graphql` | 6 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 6 |
| Atomaton Validate PR | `issue list` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...b628d15e6eac61875895124e30d344e2cc5ece1a` | 4 |
| Atomaton Validate PR | `workflow run` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/statuses` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/statuses` | 1 |
| **Atomaton Runner** | (all) | 112 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 30 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 23 |
| Atomaton Runner | `run list` | 16 |
| Atomaton Runner | `pr view` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 4 |
| Atomaton Runner | `api graphql` | 3 |
| Atomaton Runner | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 3 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 2 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 2 |
| Atomaton Runner | `workflow run` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Runner | `api repos/:repo/collaborators` | 1 |
| Atomaton Runner | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr list` | 1 |
| **Atomaton Patrol** | (all) | 86 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 34 |
| Atomaton Patrol | `api graphql` | 12 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| **Atomaton Check** | (all) | 21 |
| Atomaton Check | `api repos/:repo/issues/:n` | 4 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 1 |
| **Atomaton Update** | (all) | 21 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `api repos/:repo/issues/:n` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `issue comment` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 4 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 403 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 12:00 | 20 | 1810 | 392 | Atomaton Patrol: 240, Atomaton Validate PR: 87, Atomaton Runner: 1383, Atomaton Check: 98, Atomaton New Release: 2 |
| 2026-12-31 13:00 | 3 | 185 | 58 | Atomaton Patrol: 183, Atomaton New Release: 2 |
| 2026-12-31 14:00 | 38 | 2998 | 686 | Atomaton Manual Comment: 357, Atomaton Patrol: 330, Atomaton Validate PR: 270, Atomaton Check: 95, Atomaton Runner: 1837, Atomaton New Release: 2, Atomaton Merge Queue: 107 |
| 2026-12-31 15:00 | 10 | 721 | 149 | Atomaton Validate PR: 54, Atomaton Check: 15, Atomaton Runner: 441, Atomaton Patrol: 209, Atomaton New Release: 2 |
| 2026-12-31 16:00 | 3 | 85 | 12 | Atomaton Patrol: 83, Atomaton New Release: 2 |
| 2026-12-31 17:00 | 14 | 403 | 69 | Atomaton Patrol: 86, Atomaton Validate PR: 159, Atomaton Check: 21, Atomaton New Release: 4, Atomaton Runner: 112, Atomaton Deploy Entry: 0, Atomaton Update: 21 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 12:00 | 4700 / 5000 | 4817 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 13:00 | 4764 / 5000 | 4848 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 14:00 | 4733 / 5000 | 4805 / 5000 | 30 / 30 | 9 / 10 | unknown | unknown |
| 2026-12-31 15:00 | 4628 / 5000 | 4791 / 5000 | 29 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 16:00 | 4985 / 5000 | 4995 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 17:00 | 4818 / 5000 | 4962 / 5000 | 30 / 30 | 10 / 10 | 4979 / 5000 | 4945 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52987918186#1** |  |  | 169 | 31 | 34 | 32 |
| 52987918186 | Atomaton Runner / run | `api graphql` | 37 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 34 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 26 |  |  |  |
| 52987918186 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52987918186 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` | 7 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 7 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` | 4 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 52987918186 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52988453341#1** |  |  | 133 | 33 | 29 | 22 |
| 52988453341 | Atomaton Runner / run | `api graphql` | 46 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 23 |  |  |  |
| 52988453341 | Atomaton Runner / run | `run list` | 20 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api rate_limit` | 3 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `api search/issues` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52988453341 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52991345928#1** |  |  | 47 | 6 | 27 | 1 |
| 52991345928 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 11 |  |  |  |
| 52991345928 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52991345928 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52991345928 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52991345928 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52991345928 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52991345928 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52996064108#1** |  |  | 46 | 6 | 10 | 3 |
| 52996064108 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52996064108 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52996064108 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52996064108 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52996064108 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52996064108 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52996064108 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52996064108 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52997220178#1** |  |  | 2 | 0 |  |  |
| 52997220178 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52997220178 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53000268920#1** |  |  | 37 | 6 | 9 | 2 |
| 53000268920 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53000268920 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53000268920 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53000268920 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53000268920 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53000268920 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53000268920 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53004812398#1** |  |  | 45 | 6 | 4 | 2 |
| 53004812398 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53004812398 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53004812398 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53004812398 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53004812398 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53004812398 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53004812398 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53004812398 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53005793321#1** |  |  | 4 | 0 |  |  |
| 53005793321 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53005793321 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53005793321 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53005793321 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53005823090#1** |  |  | 21 | 1 |  |  |
| 53005823090 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53005823090 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53005823090 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53005823090 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53005823090 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53005823090 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53005916295#1** |  |  | 0 | 0 |  |  |
| **53005928072#1** |  |  | 18 | 1 |  |  |
| 53005928072 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53005928072 | Atomaton Validate PR / machinery | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...b628d15e6eac61875895124e30d344e2cc5ece1a` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 2 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...b628d15e6eac61875895124e30d344e2cc5ece1a` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53005928072 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53006084432#1** |  |  | 11 | 1 |  |  |
| 53006084432 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 1 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53006084432 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53007249646#1** |  |  | 32 | 7 |  |  |
| 53007249646 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53007249646 | Atomaton Validate PR / machinery | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...b628d15e6eac61875895124e30d344e2cc5ece1a` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 2 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/statuses` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...b628d15e6eac61875895124e30d344e2cc5ece1a` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53007249646 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53007827215#1** |  |  | 18 | 1 |  |  |
| 53007827215 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53007827215 | Atomaton Validate PR / machinery | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 2 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53007827215 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53007455913#1** |  |  | 112 | 33 | 22 | 7 |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 23 |  |  |  |
| 53007455913 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 53007455913 | Atomaton Runner / run | `pr view` | 7 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api graphql` | 3 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 3 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/compare/main...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 2 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 53007455913 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/commits/b628d15e6eac61875895124e30d344e2cc5ece1a/check-runs` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 53007455913 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **53008037889#1** |  |  | 10 | 0 |  |  |
| 53008037889 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 1 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53008037889 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53008119736#1** |  |  | 17 | 1 |  |  |
| 53008119736 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53008119736 | Atomaton Validate PR / machinery | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 2 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53008119736 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53009027210#1** |  |  | 33 | 6 |  |  |
| 53009027210 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53009027210 | Atomaton Validate PR / machinery | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 2 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/statuses` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53009027210 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53009110620#1** |  |  | 41 | 0 | 43 | 1 |
| 53009110620 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 33 |  |  |  |
| 53009110620 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53009110620 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53009110620 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53009110620 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53009110620 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53009101404#1** |  |  | 41 | 12 |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` | 2 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/statuses` | 1 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/compare/c41ba55d9ceba0bbf5563480d022ba71c56c2aff...12fc7a9ea1bfbcb15de7dea92a28feb179636920` | 1 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53009101404 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
