# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-02.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 138 | 2.2% | 80 | 763 | 8 | 10.8 |
| Last 30 days | 415 | 0.7% | 41 | 1,414 | 6 | 7.5 |
| Last year | 415 | 0.7% | 41 | 1,414 | 6 | 7.5 |
| All time | 415 | 0.7% | 41 | 1,414 | 6 | 7.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 412 |
| `failed` | 3 |

## Last 7 days

54 sessions.

**Ran to an end without a report:** 17 of 54 sessions whose last run the core recorded as `completed` — 31.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**58,089,791 tokens** over 65 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**83.6% of that prompt was served from cache**, over the 64 of 65 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 584,145 | 2,018,215 | 3,984,376 | 3,984,376 | 58,089,791 |
| messages per session | 81 | 114 | 190 | 190 | 4,542 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 26 | 48.1% |
| `engineer` | 22 | 40.7% |
| `atomaton` | 5 | 9.3% |
| `architect` | 1 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 602 | 4 | 0 | 0.7% |
| `bash` | 421 | 13 | 7 | 3.1% |
| `grep` | 169 | 4 | 0 | 2.4% |
| `load_skill` | 109 | 0 | 0 | 0% |
| `check_merge_readiness` | 82 | 0 | 0 | 0% |
| `get_job_log` | 64 | 4 | 0 | 6.3% |
| `get_issue_comments` | 61 | 0 | 0 | 0% |
| `fetch` | 60 | 1 | 0 | 1.7% |
| `commit_and_push` | 39 | 0 | 0 | 0% |
| `get_workflow_run` | 39 | 0 | 0 | 0% |
| `get_pr` | 38 | 0 | 0 | 0% |
| `edit` | 33 | 2 | 0 | 6.1% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list_workflow_runs` | 19 | 0 | 0 | 0% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `get_check_runs` | 10 | 0 | 0 | 0% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `get_branch` | 9 | 0 | 0 | 0% |
| `glob` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `merge_pr` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `hand_off_after_ci` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 1 | 0% |
| `list_pr_review_comments` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 284 | 67.5% |
| `edit` | 71 | 16.9% |
| `open` | 41 | 9.7% |
| `verify` | 14 | 3.3% |
| `search` | 11 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 43.1% |
| `testing` | 26 | 23.9% |
| `object-design` | 25 | 22.9% |
| `invariant-shape` | 11 | 10.1% |

## Last 30 days

184 sessions.

**Ran to an end without a report:** 32 of 184 sessions whose last run the core recorded as `completed` — 17.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**107,353,019 tokens** over 214 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.3% of that prompt was served from cache**, over the 210 of 214 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 326,137 | 1,053,832 | 3,268,448 | 3,984,376 | 107,353,019 |
| messages per session | 47 | 106 | 190 | 191 | 9,968 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 76 | 41.3% |
| `engineer` | 66 | 35.9% |
| `atomaton` | 36 | 19.6% |
| `architect` | 6 | 3.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,116 | 43 | 18 | 3.9% |
| `read` | 887 | 13 | 1 | 1.5% |
| `grep` | 343 | 10 | 0 | 2.9% |
| `edit` | 161 | 7 | 0 | 4.3% |
| `check_merge_readiness` | 156 | 0 | 0 | 0% |
| `load_skill` | 133 | 0 | 0 | 0% |
| `commit_and_push` | 115 | 3 | 0 | 2.6% |
| `fetch` | 113 | 7 | 0 | 6.2% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 76 | 0 | 0 | 0% |
| `get_job_log` | 71 | 4 | 0 | 5.6% |
| `get_issue` | 58 | 0 | 0 | 0% |
| `merge_pr` | 58 | 0 | 0 | 0% |
| `request_close_issue` | 56 | 0 | 0 | 0% |
| `get_pr` | 53 | 0 | 0 | 0% |
| `get_workflow_run` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 32 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 28 | 0 | 0 | 0% |
| `update_pr` | 27 | 2 | 0 | 7.4% |
| `write` | 23 | 0 | 0 | 0% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `glob` | 20 | 1 | 0 | 5% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 14 | 6 | 0 | 42.9% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `hand_off_after_ci` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_pr_review_comments` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 645 | 57.8% |
| `edit` | 237 | 21.2% |
| `open` | 120 | 10.8% |
| `verify` | 61 | 5.5% |
| `search` | 53 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 47.4% |
| `testing` | 29 | 21.8% |
| `object-design` | 28 | 21.1% |
| `invariant-shape` | 11 | 8.3% |
| `pipeline-setup` | 1 | 0.8% |
| `web-search` | 1 | 0.8% |

## Last year

184 sessions.

**Ran to an end without a report:** 32 of 184 sessions whose last run the core recorded as `completed` — 17.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**107,353,019 tokens** over 214 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.3% of that prompt was served from cache**, over the 210 of 214 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 326,137 | 1,053,832 | 3,268,448 | 3,984,376 | 107,353,019 |
| messages per session | 47 | 106 | 190 | 191 | 9,968 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 76 | 41.3% |
| `engineer` | 66 | 35.9% |
| `atomaton` | 36 | 19.6% |
| `architect` | 6 | 3.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,116 | 43 | 18 | 3.9% |
| `read` | 887 | 13 | 1 | 1.5% |
| `grep` | 343 | 10 | 0 | 2.9% |
| `edit` | 161 | 7 | 0 | 4.3% |
| `check_merge_readiness` | 156 | 0 | 0 | 0% |
| `load_skill` | 133 | 0 | 0 | 0% |
| `commit_and_push` | 115 | 3 | 0 | 2.6% |
| `fetch` | 113 | 7 | 0 | 6.2% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 76 | 0 | 0 | 0% |
| `get_job_log` | 71 | 4 | 0 | 5.6% |
| `get_issue` | 58 | 0 | 0 | 0% |
| `merge_pr` | 58 | 0 | 0 | 0% |
| `request_close_issue` | 56 | 0 | 0 | 0% |
| `get_pr` | 53 | 0 | 0 | 0% |
| `get_workflow_run` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 32 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 28 | 0 | 0 | 0% |
| `update_pr` | 27 | 2 | 0 | 7.4% |
| `write` | 23 | 0 | 0 | 0% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `glob` | 20 | 1 | 0 | 5% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 14 | 6 | 0 | 42.9% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `hand_off_after_ci` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_pr_review_comments` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 645 | 57.8% |
| `edit` | 237 | 21.2% |
| `open` | 120 | 10.8% |
| `verify` | 61 | 5.5% |
| `search` | 53 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 47.4% |
| `testing` | 29 | 21.8% |
| `object-design` | 28 | 21.1% |
| `invariant-shape` | 11 | 8.3% |
| `pipeline-setup` | 1 | 0.8% |
| `web-search` | 1 | 0.8% |

## All time

203 sessions.

**Ran to an end without a report:** 32 of 184 sessions whose last run the core recorded as `completed` — 17.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 19 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**107,353,019 tokens** over 214 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.3% of that prompt was served from cache**, over the 210 of 214 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 326,137 | 1,053,832 | 3,268,448 | 3,984,376 | 107,353,019 |
| messages per session | 41 | 105 | 164 | 191 | 10,079 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 94 | 46.3% |
| `engineer` | 67 | 33% |
| `atomaton` | 36 | 17.7% |
| `architect` | 6 | 3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,116 | 43 | 18 | 3.9% |
| `read` | 887 | 13 | 1 | 1.5% |
| `grep` | 343 | 10 | 0 | 2.9% |
| `edit` | 161 | 7 | 0 | 4.3% |
| `check_merge_readiness` | 156 | 0 | 0 | 0% |
| `load_skill` | 133 | 0 | 0 | 0% |
| `commit_and_push` | 115 | 3 | 0 | 2.6% |
| `fetch` | 113 | 7 | 0 | 6.2% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 76 | 0 | 0 | 0% |
| `get_job_log` | 71 | 4 | 0 | 5.6% |
| `get_issue` | 58 | 0 | 0 | 0% |
| `merge_pr` | 58 | 0 | 0 | 0% |
| `request_close_issue` | 56 | 0 | 0 | 0% |
| `get_pr` | 53 | 0 | 0 | 0% |
| `get_workflow_run` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 32 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 28 | 0 | 0 | 0% |
| `update_pr` | 27 | 2 | 0 | 7.4% |
| `write` | 23 | 0 | 0 | 0% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `glob` | 20 | 1 | 0 | 5% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 14 | 6 | 0 | 42.9% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `hand_off_after_ci` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_pr_review_comments` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 645 | 57.8% |
| `edit` | 237 | 21.2% |
| `open` | 120 | 10.8% |
| `verify` | 61 | 5.5% |
| `search` | 53 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 47.4% |
| `testing` | 29 | 21.8% |
| `object-design` | 28 | 21.1% |
| `invariant-shape` | 11 | 8.3% |
| `pipeline-setup` | 1 | 0.8% |
| `web-search` | 1 | 0.8% |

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
| `atomaton-github-mcp/check_merge_readiness` | 66 | 629 | 9.5 | `api graphql` 93, `api repos/:repo/pulls/:n/files` 70, `pr view` 68, `api repos/:repo/actions/runs` 66, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 66, `api repos/:repo/issues/:n/comments` 66, `api repos/:repo/rules/branches/atomaton/issue-186` 41, `api repos/:repo/rules/branches/main` 25, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` 3, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 3, `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/compare/main...12fc7a9ea1bfbcb15de7dea92a28feb179636920` 3, `api repos/:repo/compare/main...1b437a8863df7d9de515e815c46342c091b72d97` 3, `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/compare/main...11e8d49be601a1a869aaa09f7ca44ea1a4597069` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/46a4072b9a8622abcb16fda01681c54915936273/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` 1, `api repos/:repo/commits/e751837b1004f45f7893caa8d4341a1e4030c505/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...46a4072b9a8622abcb16fda01681c54915936273` 1, `api repos/:repo/compare/main...b0a38e8199175731b632383dec9e3669e65232a8` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/compare/main...e751837b1004f45f7893caa8d4341a1e4030c505` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 32 | 555 | 17.3 | `api repos/:repo/issues/:n` 151, `api repos/:repo/issues/:n/comments` 136, `api graphql` 120, `pr list` 32, `api repos/:repo/pulls/:n/files` 24, `run list` 22, `workflow run` 22, `api repos/:repo/collaborators/yuma-seno/permission` 18, `api repos/:repo/actions/runs/:n/jobs` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 10 | 434 | 43.4 | `api graphql` 120, `api repos/:repo/issues/:n/comments` 110, `api repos/:repo/issues/:n` 87, `api repos/:repo/actions/runs` 10, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 10, `api repos/:repo/pulls/:n/files` 10, `pr view` 10, `workflow run` 10, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/pulls` 9, `pr merge` 9, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/46a4072b9a8622abcb16fda01681c54915936273/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...46a4072b9a8622abcb16fda01681c54915936273` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/refs/heads/atomaton/issue-210` 1, `issue comment` 1 |
| `atomaton-github-mcp/request_close_issue` | 9 | 356 | 39.6 | `api graphql` 156, `api repos/:repo/issues/:n/comments` 100, `api repos/:repo/issues/:n` 38, `issue comment` 15, `run list` 12, `issue view` 9, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` 1 |
| `atomaton-github-mcp/create_pr` | 11 | 294 | 26.7 | `api graphql` 80, `api repos/:repo/issues/:n/comments` 69, `api repos/:repo/issues/:n` 55, `api repos/:repo/collaborators` 11, `api repos/:repo/issues/comments/:n` 11, `api repos/:repo/pulls/:n/files` 11, `issue comment` 11, `pr create` 11, `run list` 11, `workflow run` 11, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 63 | 261 | 4.1 | `api graphql` 198, `issue view` 63 |
| `atomaton-github-mcp/update_pr` | 12 | 172 | 14.3 | `api repos/:repo/issues/:n` 58, `api repos/:repo/issues/:n/comments` 46, `api graphql` 32, `api repos/:repo/collaborators` 12, `pr edit` 12, `pr view` 12 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-search-mcp/search_issues` | 11 | 85 | 7.7 | `api repos/:repo/issues/:n/comments` 49, `api repos/:repo/issues` 20, `api repos/:repo/issues/:n` 7, `api graphql` 4, `api rate_limit` 4, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-github-mcp/get_issue` | 15 | 64 | 4.3 | `api graphql` 49, `issue view` 15 |
| `atomaton-github-mcp/get_workflow_run` | 31 | 62 | 2.0 | `api repos/:repo/actions/runs/:n` 31, `api repos/:repo/actions/runs/:n/jobs` 31 |
| `atomaton-github-mcp/get_job_log` | 45 | 45 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 45 |
| `atomaton-github-mcp/get_pr` | 37 | 37 | 1.0 | `pr view` 37 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/hand_off_after_ci` | 5 | 34 | 6.8 | `api repos/:repo/issues/:n` 13, `api repos/:repo/issues/:n/comments` 8, `issue comment` 5, `pr view` 5, `api graphql` 3 |
| `atomaton-github-mcp/get_pr_diff` | 25 | 25 | 1.0 | `api repos/:repo/pulls/:n` 25 |
| `atomaton-github-public-mcp/search_public_issues` | 12 | 24 | 2.0 | `api rate_limit` 12, `api search/issues` 12 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 16 | 16 | 1.0 | `api repos/:repo/actions/runs` 10, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-public-mcp/read_public_thread` | 7 | 15 | 2.1 | `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 7, `api repos/:repo/pulls/:n/reviews` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 14 | 14 | 1.0 | `pr view` 14 |
| `atomaton-github-mcp/list_prs` | 6 | 11 | 1.8 | `pr list` 6, `api graphql` 5 |
| `atomaton-github-mcp/get_branch` | 8 | 8 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/issue-210` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1, `api repos/:repo/branches/atomaton/update-v0.45.56` 1 |
| `atomaton-github-mcp/get_check_runs` | 7 | 7 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/list_pr_review_comments` | 3 | 3 | 1.0 | `api repos/:repo/pulls/:n/comments` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 925 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 374 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 172 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 52 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 45 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 13 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 71 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 19 |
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
| **Atomaton Validate PR** | (all) | 67 |
| Atomaton Validate PR | `release download` | 13 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 12 |
| Atomaton Validate PR | `pr view` | 9 |
| Atomaton Validate PR | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...8f0e142a2d4087263eda2b922836f73e5d6ff1ea` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Validate PR | `issue list` | 3 |
| Atomaton Validate PR | `workflow run` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/efd596573c20863c7e6138b8e59a31c75d78cea1/check-runs` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/statuses` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...efd596573c20863c7e6138b8e59a31c75d78cea1` | 1 |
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
| **Atomaton Check** | (all) | 10 |
| Atomaton Check | `api repos/:repo/issues/:n` | 2 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 6 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 2 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `issue list` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 175 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 22:00 | 7 | 168 | 20 | Atomaton Validate PR: 43, Atomaton PR Closed: 14, Atomaton Deploy Entry: 0, Atomaton Check: 9, Atomaton Patrol: 100, Atomaton New Release: 2 |
| 2027-01-01 23:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-02 00:00 | 8 | 129 | 14 | Atomaton Patrol: 82, Atomaton New Release: 6, Atomaton Validate PR: 19, Atomaton Deploy Entry: 0, Atomaton Check: 0, Atomaton Update: 22 |
| 2027-01-02 01:00 | 7 | 168 | 21 | Atomaton Validate PR: 43, Atomaton Patrol: 99, Atomaton Check: 10, Atomaton PR Closed: 14, Atomaton New Release: 2, Atomaton Deploy Entry: 0 |
| 2027-01-02 02:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-02 03:00 | 10 | 175 | 18 | Atomaton Patrol: 71, Atomaton Validate PR: 67, Atomaton Check: 10, Atomaton Deploy Entry: 0, Atomaton New Release: 6, Atomaton Update: 21 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 22:00 | 4925 / 5000 | 4987 / 5000 | 30 / 30 | 10 / 10 | 4923 / 5000 | 4869 / 5000 |
| 2027-01-01 23:00 | 4986 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 00:00 | 4986 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | 4962 / 5000 | 4964 / 5000 |
| 2027-01-02 01:00 | 4923 / 5000 | 4979 / 5000 | 30 / 30 | 10 / 10 | 4935 / 5000 | 4906 / 5000 |
| 2027-01-02 02:00 | 4989 / 5000 | 4995 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 03:00 | 4894 / 5000 | 4972 / 5000 | 29 / 30 | 10 / 10 | 4789 / 5000 | 4905 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53226047306#1** |  |  | 10 | 1 |  |  |
| 53226047306 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `api repos/:repo/commits/7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d/check-runs` | 1 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53226047306 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53226774286#1** |  |  | 43 | 7 |  |  |
| 53226774286 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53226774286 | Atomaton Validate PR / machinery | `api repos/:repo/compare/e5593eee26b3639e3fb6f33e073fc92cacae99d4...7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/commits/7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d/check-runs` | 2 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/commits/7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d/statuses` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/compare/e5593eee26b3639e3fb6f33e073fc92cacae99d4...7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d/check-runs` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d/statuses` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53226774286 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **53226938470#1** |  |  | 61 | 6 | 39 | 4 |
| 53226938470 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53226938470 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53226938470 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 17 |  |  |  |
| 53226938470 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53226938470 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53226938470 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53226938470 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53226938470 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53226948430#1** |  |  | 0 | 0 |  |  |
| **53226948929#1** |  |  | 14 | 1 |  |  |
| 53226948929 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53226948929 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/7c6374185f3a43d60b54cbf5d0f330b0d2c77d3d/check-runs` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53226948929 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53226948929 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/pulls/:n` | 1 |  |  |  |
| 53226948929 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **53227690351#1** |  |  | 2 | 0 |  |  |
| 53227690351 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53227690351 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53230076316#1** |  |  | 38 | 6 | 12 | 1 |
| 53230076316 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53230076316 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 53230076316 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53230076316 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53230076316 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53230076316 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53230076316 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53233401609#1** |  |  | 45 | 6 | 4 | 1 |
| 53233401609 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53233401609 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53233401609 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53233401609 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53233401609 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53233401609 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53233401609 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53233401609 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53234396912#1** |  |  | 2 | 0 |  |  |
| 53234396912 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53234396912 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53236361711#1** |  |  | 37 | 6 | 8 | 2 |
| 53236361711 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53236361711 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53236361711 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53236361711 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53236361711 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53236361711 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53236361711 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53239600552#1** |  |  | 45 | 6 | 4 | 2 |
| 53239600552 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53239600552 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53239600552 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53239600552 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53239600552 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53239600552 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53239600552 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53239600552 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53240435785#1** |  |  | 2 | 0 |  |  |
| 53240435785 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53240435785 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53241546881#1** |  |  | 4 | 0 |  |  |
| 53241546881 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53241546881 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53241546881 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53241546881 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53241590448#1** |  |  | 0 | 0 |  |  |
| **53241563907#1** |  |  | 21 | 1 |  |  |
| 53241563907 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53241563907 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53241563907 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53241563907 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53241563907 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53241563907 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53241599930#1** |  |  | 19 | 1 |  |  |
| 53241599930 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53241599930 | Atomaton Validate PR / machinery | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...8f0e142a2d4087263eda2b922836f73e5d6ff1ea` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/check-runs` | 2 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...8f0e142a2d4087263eda2b922836f73e5d6ff1ea` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53241599930 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53241685999#1** |  |  | 10 | 1 |  |  |
| 53241685999 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/check-runs` | 1 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53241685999 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53242278680#1** |  |  | 33 | 8 |  |  |
| 53242278680 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53242278680 | Atomaton Validate PR / machinery | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...8f0e142a2d4087263eda2b922836f73e5d6ff1ea` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/check-runs` | 2 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/commits/8f0e142a2d4087263eda2b922836f73e5d6ff1ea/statuses` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...8f0e142a2d4087263eda2b922836f73e5d6ff1ea` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53242278680 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53242593720#1** |  |  | 26 | 0 | 21 | 1 |
| 53242593720 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 18 |  |  |  |
| 53242593720 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53242593720 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53242593720 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53242593720 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53242593720 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53242683925#1** |  |  | 15 | 1 |  |  |
| 53242683925 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `api repos/:repo/commits/efd596573c20863c7e6138b8e59a31c75d78cea1/check-runs` | 2 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `api repos/:repo/compare/0952702909daab06a0b4ac6a451ef599921cec8c...efd596573c20863c7e6138b8e59a31c75d78cea1` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53242683925 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
