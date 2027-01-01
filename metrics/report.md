# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-01.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 125 | 2.4% | 76 | 763 | 8 | 10.3 |
| Last 30 days | 396 | 0.8% | 39 | 1,414 | 6 | 7.2 |
| Last year | 396 | 0.8% | 39 | 1,414 | 6 | 7.2 |
| All time | 396 | 0.8% | 39 | 1,414 | 6 | 7.2 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 393 |
| `failed` | 3 |

## Last 7 days

48 sessions.

**Ran to an end without a report:** 14 of 48 sessions whose last run the core recorded as `completed` — 29.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,534,640 tokens** over 61 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**85.2% of that prompt was served from cache**, over the 59 of 61 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 538,721 | 1,727,438 | 3,269,361 | 3,269,361 | 48,534,640 |
| messages per session | 81 | 112 | 143 | 143 | 3,823 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 22 | 45.8% |
| `engineer` | 19 | 39.6% |
| `atomaton` | 6 | 12.5% |
| `architect` | 1 | 2.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 471 | 4 | 0 | 0.8% |
| `bash` | 396 | 9 | 7 | 2.3% |
| `grep` | 128 | 3 | 0 | 2.3% |
| `load_skill` | 82 | 0 | 0 | 0% |
| `check_merge_readiness` | 74 | 0 | 0 | 0% |
| `fetch` | 66 | 0 | 0 | 0% |
| `get_issue_comments` | 50 | 0 | 0 | 0% |
| `get_job_log` | 47 | 4 | 0 | 8.5% |
| `commit_and_push` | 33 | 0 | 0 | 0% |
| `get_workflow_run` | 32 | 0 | 0 | 0% |
| `get_pr` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 0 | 0 | 0% |
| `list_workflow_runs` | 17 | 0 | 0 | 0% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `search_issues` | 11 | 0 | 0 | 0% |
| `search_public_issues` | 11 | 6 | 0 | 54.5% |
| `edit` | 9 | 2 | 0 | 22.2% |
| `get_check_runs` | 9 | 0 | 0 | 0% |
| `merge_pr` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_branch` | 7 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `list` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `glob` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 1 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 266 | 67.2% |
| `edit` | 69 | 17.4% |
| `open` | 40 | 10.1% |
| `verify` | 12 | 3% |
| `search` | 9 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 39 | 47.6% |
| `testing` | 20 | 24.4% |
| `object-design` | 19 | 23.2% |
| `invariant-shape` | 4 | 4.9% |

## Last 30 days

175 sessions.

**Ran to an end without a report:** 29 of 175 sessions whose last run the core recorded as `completed` — 16.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**95,760,455 tokens** over 207 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.3% of that prompt was served from cache**, over the 203 of 207 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 310,110 | 1,029,671 | 2,174,418 | 3,269,361 | 95,760,455 |
| messages per session | 46 | 105 | 164 | 191 | 9,050 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 71 | 40.6% |
| `engineer` | 63 | 36% |
| `atomaton` | 35 | 20% |
| `architect` | 6 | 3.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,091 | 39 | 18 | 3.6% |
| `read` | 720 | 13 | 1 | 1.8% |
| `grep` | 291 | 9 | 0 | 3.1% |
| `check_merge_readiness` | 147 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `fetch` | 111 | 6 | 0 | 5.4% |
| `commit_and_push` | 108 | 3 | 0 | 2.8% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `get_issue_comments` | 60 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 53 | 0 | 0 | 0% |
| `get_pr` | 45 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `search_issues` | 15 | 0 | 0 | 0% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 1 | 0 | 12.5% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 627 | 57.5% |
| `edit` | 235 | 21.5% |
| `open` | 119 | 10.9% |
| `verify` | 59 | 5.4% |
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

175 sessions.

**Ran to an end without a report:** 29 of 175 sessions whose last run the core recorded as `completed` — 16.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**95,760,455 tokens** over 207 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.3% of that prompt was served from cache**, over the 203 of 207 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 310,110 | 1,029,671 | 2,174,418 | 3,269,361 | 95,760,455 |
| messages per session | 46 | 105 | 164 | 191 | 9,050 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 71 | 40.6% |
| `engineer` | 63 | 36% |
| `atomaton` | 35 | 20% |
| `architect` | 6 | 3.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,091 | 39 | 18 | 3.6% |
| `read` | 720 | 13 | 1 | 1.8% |
| `grep` | 291 | 9 | 0 | 3.1% |
| `check_merge_readiness` | 147 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `fetch` | 111 | 6 | 0 | 5.4% |
| `commit_and_push` | 108 | 3 | 0 | 2.8% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `get_issue_comments` | 60 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 53 | 0 | 0 | 0% |
| `get_pr` | 45 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `search_issues` | 15 | 0 | 0 | 0% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 1 | 0 | 12.5% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 627 | 57.5% |
| `edit` | 235 | 21.5% |
| `open` | 119 | 10.9% |
| `verify` | 59 | 5.4% |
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

186 sessions.

**Ran to an end without a report:** 29 of 175 sessions whose last run the core recorded as `completed` — 16.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 11 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**95,760,455 tokens** over 207 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.3% of that prompt was served from cache**, over the 203 of 207 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 310,110 | 1,029,671 | 2,174,418 | 3,269,361 | 95,760,455 |
| messages per session | 41 | 101 | 164 | 191 | 9,120 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 81 | 43.5% |
| `engineer` | 64 | 34.4% |
| `atomaton` | 35 | 18.8% |
| `architect` | 6 | 3.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,091 | 39 | 18 | 3.6% |
| `read` | 720 | 13 | 1 | 1.8% |
| `grep` | 291 | 9 | 0 | 3.1% |
| `check_merge_readiness` | 147 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `fetch` | 111 | 6 | 0 | 5.4% |
| `commit_and_push` | 108 | 3 | 0 | 2.8% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `get_issue_comments` | 60 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 53 | 0 | 0 | 0% |
| `get_pr` | 45 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 1 | 0 | 5.9% |
| `search_issues` | 15 | 0 | 0 | 0% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 1 | 0 | 12.5% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 627 | 57.5% |
| `edit` | 235 | 21.5% |
| `open` | 119 | 10.9% |
| `verify` | 59 | 5.4% |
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
| `atomaton-github-mcp/check_merge_readiness` | 57 | 548 | 9.6 | `api graphql` 89, `pr view` 59, `api repos/:repo/actions/runs` 57, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 57, `api repos/:repo/issues/:n/comments` 57, `api repos/:repo/pulls/:n/files` 57, `api repos/:repo/rules/branches/atomaton/issue-186` 41, `api repos/:repo/rules/branches/main` 16, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` 3, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/compare/main...12fc7a9ea1bfbcb15de7dea92a28feb179636920` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 26 | 470 | 18.1 | `api repos/:repo/issues/:n` 124, `api graphql` 112, `api repos/:repo/issues/:n/comments` 112, `pr list` 26, `api repos/:repo/collaborators/yuma-seno/permission` 17, `api repos/:repo/pulls/:n/files` 17, `run list` 17, `workflow run` 17, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 9 | 399 | 44.3 | `api graphql` 114, `api repos/:repo/issues/:n/comments` 100, `api repos/:repo/issues/:n` 79, `api repos/:repo/actions/runs` 9, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 9, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/pulls/:n/files` 9, `pr view` 9, `workflow run` 9, `api repos/:repo/pulls` 8, `pr merge` 8, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 3, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `issue comment` 1 |
| `atomaton-github-mcp/request_close_issue` | 8 | 346 | 43.3 | `api graphql` 153, `api repos/:repo/issues/:n/comments` 99, `api repos/:repo/issues/:n` 35, `issue comment` 14, `run list` 12, `issue view` 8, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1 |
| `atomaton-github-mcp/create_pr` | 10 | 271 | 27.1 | `api graphql` 75, `api repos/:repo/issues/:n/comments` 63, `api repos/:repo/issues/:n` 50, `api repos/:repo/collaborators` 10, `api repos/:repo/issues/comments/:n` 10, `api repos/:repo/pulls/:n/files` 10, `issue comment` 10, `pr create` 10, `run list` 10, `workflow run` 10, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 47 | 212 | 4.5 | `api graphql` 165, `issue view` 47 |
| `atomaton-github-mcp/update_pr` | 10 | 150 | 15.0 | `api repos/:repo/issues/:n` 50, `api repos/:repo/issues/:n/comments` 40, `api graphql` 30, `api repos/:repo/collaborators` 10, `pr edit` 10, `pr view` 10 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-search-mcp/search_issues` | 10 | 79 | 7.9 | `api repos/:repo/issues/:n/comments` 46, `api repos/:repo/issues` 19, `api repos/:repo/issues/:n` 6, `api rate_limit` 4, `api graphql` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-github-mcp/get_workflow_run` | 25 | 50 | 2.0 | `api repos/:repo/actions/runs/:n` 25, `api repos/:repo/actions/runs/:n/jobs` 25 |
| `atomaton-github-mcp/get_issue` | 11 | 48 | 4.4 | `api graphql` 37, `issue view` 11 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/get_job_log` | 32 | 32 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 32 |
| `atomaton-github-mcp/get_pr` | 28 | 28 | 1.0 | `pr view` 28 |
| `atomaton-github-mcp/get_pr_diff` | 20 | 20 | 1.0 | `api repos/:repo/pulls/:n` 20 |
| `atomaton-github-public-mcp/search_public_issues` | 10 | 20 | 2.0 | `api rate_limit` 10, `api search/issues` 10 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 13 | 13 | 1.0 | `api repos/:repo/actions/runs` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-public-mcp/read_public_thread` | 5 | 11 | 2.2 | `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/pulls/:n/reviews` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_branch` | 6 | 6 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/get_check_runs` | 6 | 6 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 628 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 346 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 116 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 50 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 45 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 278 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 75 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 45 |
| Atomaton Runner | `run list` | 32 |
| Atomaton Runner | `pr view` | 18 |
| Atomaton Runner | `api graphql` | 17 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 11 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 10 |
| Atomaton Runner | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 9 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` | 6 |
| Atomaton Runner | `api rate_limit` | 5 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 5 |
| Atomaton Runner | `issue view` | 5 |
| Atomaton Runner | `workflow run` | 5 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Runner | `api repos/:repo/issues` | 4 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 3 |
| Atomaton Runner | `api repos/:repo/collaborators` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 2 |
| Atomaton Runner | `pr list` | 2 |
| Atomaton Runner | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `label create` | 1 |
| **Atomaton Validate PR** | (all) | 181 |
| Atomaton Validate PR | `release download` | 33 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 26 |
| Atomaton Validate PR | `pr view` | 23 |
| Atomaton Validate PR | `run list` | 12 |
| Atomaton Validate PR | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 11 |
| Atomaton Validate PR | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 9 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 8 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 7 |
| Atomaton Validate PR | `issue list` | 7 |
| Atomaton Validate PR | `api graphql` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...c04cb5c5710ba4d76829c1bd5d5703c06d44a661` | 4 |
| Atomaton Validate PR | `workflow run` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/statuses` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/statuses` | 1 |
| **Atomaton Patrol** | (all) | 88 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 36 |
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
| **Atomaton Update** | (all) | 19 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `api repos/:repo/issues/:n` | 2 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton Check** | (all) | 18 |
| Atomaton Check | `api repos/:repo/issues/:n` | 4 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 1 |
| **Atomaton New Release** | (all) | 4 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 588 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 00:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 01:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 02:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 03:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 04:00 | 3 | 85 | 12 | Atomaton Patrol: 83, Atomaton New Release: 2 |
| 2027-01-01 05:00 | 16 | 588 | 104 | Atomaton Patrol: 88, Atomaton Validate PR: 181, Atomaton Check: 18, Atomaton Runner: 278, Atomaton Update: 19, Atomaton New Release: 4, Atomaton Deploy Entry: 0 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 00:00 | 4985 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 01:00 | 4980 / 5000 | 4986 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 02:00 | 4989 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 03:00 | 4990 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 04:00 | 4979 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 05:00 | 4775 / 5000 | 4956 / 5000 | 30 / 30 | 10 / 10 | 4986 / 5000 | 4953 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53082997131#1** |  |  | 37 | 6 | 10 | 3 |
| 53082997131 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53082997131 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53082997131 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53082997131 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53082997131 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53082997131 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53082997131 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53086017199#1** |  |  | 45 | 6 | 10 | 3 |
| 53086017199 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53086017199 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53086017199 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53086017199 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53086017199 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53086017199 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53086017199 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53086017199 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53086901142#1** |  |  | 2 | 0 |  |  |
| 53086901142 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53086901142 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53088986077#1** |  |  | 38 | 6 | 6 | 2 |
| 53088986077 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53088986077 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53088986077 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 53088986077 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53088986077 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53088986077 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53088986077 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53092109639#1** |  |  | 44 | 6 | 5 | 7 |
| 53092109639 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53092109639 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53092109639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53092109639 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53092109639 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53092109639 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53092109639 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53092875004#1** |  |  | 4 | 0 |  |  |
| 53092875004 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53092875004 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53092875004 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53092875004 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53092916864#1** |  |  | 0 | 0 |  |  |
| **53092891298#1** |  |  | 19 | 1 |  |  |
| 53092891298 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53092891298 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53092891298 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53092891298 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53092891298 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53092891298 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53092925554#1** |  |  | 18 | 1 |  |  |
| 53092925554 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53092925554 | Atomaton Validate PR / machinery | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...c04cb5c5710ba4d76829c1bd5d5703c06d44a661` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 2 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...c04cb5c5710ba4d76829c1bd5d5703c06d44a661` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53092925554 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53093045495#1** |  |  | 9 | 0 |  |  |
| 53093045495 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 1 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53093045495 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53093606895#1** |  |  | 32 | 7 |  |  |
| 53093606895 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53093606895 | Atomaton Validate PR / machinery | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...c04cb5c5710ba4d76829c1bd5d5703c06d44a661` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 2 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/statuses` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...c04cb5c5710ba4d76829c1bd5d5703c06d44a661` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53093606895 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53094291326#1** |  |  | 18 | 1 |  |  |
| 53094291326 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53094291326 | Atomaton Validate PR / machinery | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 2 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53094291326 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53094375210#1** |  |  | 9 | 0 |  |  |
| 53094375210 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 1 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53094375210 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53094400403#1** |  |  | 17 | 1 |  |  |
| 53094400403 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53094400403 | Atomaton Validate PR / machinery | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 2 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53094400403 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53093733716#1** |  |  | 150 | 29 | 50 | 10 |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 49 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 25 |  |  |  |
| 53093733716 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api graphql` | 10 |  |  |  |
| 53093733716 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/issues` | 4 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api rate_limit` | 3 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 3 |  |  |  |
| 53093733716 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 53093733716 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` | 2 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 53093733716 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/commits/c04cb5c5710ba4d76829c1bd5d5703c06d44a661/check-runs` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53093733716 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| **53094854799#1** |  |  | 17 | 1 |  |  |
| 53094854799 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53094854799 | Atomaton Validate PR / machinery | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 2 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53094854799 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53094888126#1** |  |  | 49 | 12 |  |  |
| 53094888126 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53094888126 | Atomaton Validate PR / machinery | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 3 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/statuses` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53094888126 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53094435040#1** |  |  | 128 | 38 | 41 | 6 |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 20 |  |  |  |
| 53094435040 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 53094435040 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api graphql` | 7 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 7 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 6 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` | 4 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 2 |  |  |  |
| 53094435040 | Atomaton Runner / run | `issue view` | 2 |  |  |  |
| 53094435040 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53094435040 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| **53095026503#1** |  |  | 44 | 0 | 42 | 2 |
| 53095026503 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53095026503 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 36 |  |  |  |
| 53095026503 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53095026503 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53095026503 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53095026503 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53095009963#1** |  |  | 30 | 7 |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` | 2 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/statuses` | 1 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/compare/03bd0b708985ccf33730e3bda44f9272ebe173c5...f664d92900bfd2af93e064518a0fdcaf943d454a` | 1 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53095009963 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
