# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-02.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 140 | 2.9% | 80 | 763 | 8 | 10.8 |
| Last 30 days | 417 | 1% | 41 | 1,414 | 7 | 7.5 |
| Last year | 417 | 1% | 41 | 1,414 | 7 | 7.5 |
| All time | 417 | 1% | 41 | 1,414 | 7 | 7.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 413 |
| `failed` | 4 |

## Last 7 days

56 sessions.

**Ran to an end without a report:** 18 of 55 sessions whose last run the core recorded as `completed` — 32.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**58,089,791 tokens** over 65 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**83.6% of that prompt was served from cache**, over the 64 of 65 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 584,145 | 2,018,215 | 3,984,376 | 3,984,376 | 58,089,791 |
| messages per session | 81 | 114 | 190 | 190 | 4,719 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 27 | 48.2% |
| `engineer` | 23 | 41.1% |
| `atomaton` | 5 | 8.9% |
| `architect` | 1 | 1.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 661 | 4 | 0 | 0.6% |
| `bash` | 432 | 16 | 7 | 3.7% |
| `grep` | 173 | 4 | 0 | 2.3% |
| `load_skill` | 109 | 0 | 0 | 0% |
| `check_merge_readiness` | 82 | 0 | 0 | 0% |
| `get_job_log` | 64 | 4 | 0 | 6.3% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `fetch` | 61 | 1 | 0 | 1.6% |
| `commit_and_push` | 40 | 0 | 0 | 0% |
| `get_pr` | 39 | 0 | 0 | 0% |
| `get_workflow_run` | 39 | 0 | 0 | 0% |
| `edit` | 37 | 2 | 0 | 5.4% |
| `get_pr_diff` | 23 | 0 | 0 | 0% |
| `list_workflow_runs` | 19 | 0 | 0 | 0% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `get_check_runs` | 10 | 0 | 0 | 0% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `glob` | 10 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `get_branch` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `merge_pr` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `hand_off_after_ci` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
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
| `other` | 290 | 67.1% |
| `edit` | 71 | 16.4% |
| `open` | 41 | 9.5% |
| `verify` | 18 | 4.2% |
| `search` | 12 | 2.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 43.1% |
| `testing` | 26 | 23.9% |
| `object-design` | 25 | 22.9% |
| `invariant-shape` | 11 | 10.1% |

## Last 30 days

186 sessions.

**Ran to an end without a report:** 33 of 185 sessions whose last run the core recorded as `completed` — 17.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**107,353,019 tokens** over 214 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.3% of that prompt was served from cache**, over the 210 of 214 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 326,137 | 1,053,832 | 3,268,448 | 3,984,376 | 107,353,019 |
| messages per session | 49 | 106 | 190 | 191 | 10,145 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 77 | 41.4% |
| `engineer` | 67 | 36% |
| `atomaton` | 36 | 19.4% |
| `architect` | 6 | 3.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,127 | 46 | 18 | 4.1% |
| `read` | 946 | 13 | 1 | 1.4% |
| `grep` | 347 | 10 | 0 | 2.9% |
| `edit` | 165 | 7 | 0 | 4.2% |
| `check_merge_readiness` | 156 | 0 | 0 | 0% |
| `load_skill` | 133 | 0 | 0 | 0% |
| `commit_and_push` | 116 | 3 | 0 | 2.6% |
| `fetch` | 114 | 7 | 0 | 6.1% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 77 | 0 | 0 | 0% |
| `get_job_log` | 71 | 4 | 0 | 5.6% |
| `get_issue` | 58 | 0 | 0 | 0% |
| `merge_pr` | 58 | 0 | 0 | 0% |
| `request_close_issue` | 56 | 0 | 0 | 0% |
| `get_pr` | 54 | 0 | 0 | 0% |
| `get_workflow_run` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 44 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 32 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 28 | 0 | 0 | 0% |
| `update_pr` | 27 | 2 | 0 | 7.4% |
| `write` | 23 | 0 | 0 | 0% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `glob` | 21 | 1 | 0 | 4.8% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 14 | 6 | 0 | 42.9% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `hand_off_after_ci` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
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
| `other` | 651 | 57.8% |
| `edit` | 237 | 21% |
| `open` | 120 | 10.6% |
| `verify` | 65 | 5.8% |
| `search` | 54 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 47.4% |
| `testing` | 29 | 21.8% |
| `object-design` | 28 | 21.1% |
| `invariant-shape` | 11 | 8.3% |
| `pipeline-setup` | 1 | 0.8% |
| `web-search` | 1 | 0.8% |

## Last year

186 sessions.

**Ran to an end without a report:** 33 of 185 sessions whose last run the core recorded as `completed` — 17.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**107,353,019 tokens** over 214 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.3% of that prompt was served from cache**, over the 210 of 214 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 326,137 | 1,053,832 | 3,268,448 | 3,984,376 | 107,353,019 |
| messages per session | 49 | 106 | 190 | 191 | 10,145 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 77 | 41.4% |
| `engineer` | 67 | 36% |
| `atomaton` | 36 | 19.4% |
| `architect` | 6 | 3.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,127 | 46 | 18 | 4.1% |
| `read` | 946 | 13 | 1 | 1.4% |
| `grep` | 347 | 10 | 0 | 2.9% |
| `edit` | 165 | 7 | 0 | 4.2% |
| `check_merge_readiness` | 156 | 0 | 0 | 0% |
| `load_skill` | 133 | 0 | 0 | 0% |
| `commit_and_push` | 116 | 3 | 0 | 2.6% |
| `fetch` | 114 | 7 | 0 | 6.1% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 77 | 0 | 0 | 0% |
| `get_job_log` | 71 | 4 | 0 | 5.6% |
| `get_issue` | 58 | 0 | 0 | 0% |
| `merge_pr` | 58 | 0 | 0 | 0% |
| `request_close_issue` | 56 | 0 | 0 | 0% |
| `get_pr` | 54 | 0 | 0 | 0% |
| `get_workflow_run` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 44 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 32 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 28 | 0 | 0 | 0% |
| `update_pr` | 27 | 2 | 0 | 7.4% |
| `write` | 23 | 0 | 0 | 0% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `glob` | 21 | 1 | 0 | 4.8% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 14 | 6 | 0 | 42.9% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `hand_off_after_ci` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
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
| `other` | 651 | 57.8% |
| `edit` | 237 | 21% |
| `open` | 120 | 10.6% |
| `verify` | 65 | 5.8% |
| `search` | 54 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 47.4% |
| `testing` | 29 | 21.8% |
| `object-design` | 28 | 21.1% |
| `invariant-shape` | 11 | 8.3% |
| `pipeline-setup` | 1 | 0.8% |
| `web-search` | 1 | 0.8% |

## All time

206 sessions.

**Ran to an end without a report:** 33 of 185 sessions whose last run the core recorded as `completed` — 17.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 20 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**107,353,019 tokens** over 214 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.3% of that prompt was served from cache**, over the 210 of 214 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 326,137 | 1,053,832 | 3,268,448 | 3,984,376 | 107,353,019 |
| messages per session | 41 | 105 | 164 | 191 | 10,261 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 46.6% |
| `engineer` | 68 | 33% |
| `atomaton` | 36 | 17.5% |
| `architect` | 6 | 2.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,127 | 46 | 18 | 4.1% |
| `read` | 946 | 13 | 1 | 1.4% |
| `grep` | 347 | 10 | 0 | 2.9% |
| `edit` | 165 | 7 | 0 | 4.2% |
| `check_merge_readiness` | 156 | 0 | 0 | 0% |
| `load_skill` | 133 | 0 | 0 | 0% |
| `commit_and_push` | 116 | 3 | 0 | 2.6% |
| `fetch` | 114 | 7 | 0 | 6.1% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 77 | 0 | 0 | 0% |
| `get_job_log` | 71 | 4 | 0 | 5.6% |
| `get_issue` | 58 | 0 | 0 | 0% |
| `merge_pr` | 58 | 0 | 0 | 0% |
| `request_close_issue` | 56 | 0 | 0 | 0% |
| `get_pr` | 54 | 0 | 0 | 0% |
| `get_workflow_run` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 44 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 32 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 28 | 0 | 0 | 0% |
| `update_pr` | 27 | 2 | 0 | 7.4% |
| `write` | 23 | 0 | 0 | 0% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `glob` | 21 | 1 | 0 | 4.8% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 14 | 6 | 0 | 42.9% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `hand_off_after_ci` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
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
| `other` | 651 | 57.8% |
| `edit` | 237 | 21% |
| `open` | 120 | 10.6% |
| `verify` | 65 | 5.8% |
| `search` | 54 | 4.8% |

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
| `atomaton-github-mcp/commit_and_push` | 33 | 567 | 17.2 | `api repos/:repo/issues/:n` 155, `api repos/:repo/issues/:n/comments` 140, `api graphql` 120, `pr list` 33, `api repos/:repo/pulls/:n/files` 25, `run list` 23, `workflow run` 23, `api repos/:repo/collaborators/yuma-seno/permission` 18, `api repos/:repo/actions/runs/:n/jobs` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 10 | 434 | 43.4 | `api graphql` 120, `api repos/:repo/issues/:n/comments` 110, `api repos/:repo/issues/:n` 87, `api repos/:repo/actions/runs` 10, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 10, `api repos/:repo/pulls/:n/files` 10, `pr view` 10, `workflow run` 10, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/pulls` 9, `pr merge` 9, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/46a4072b9a8622abcb16fda01681c54915936273/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...46a4072b9a8622abcb16fda01681c54915936273` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/refs/heads/atomaton/issue-210` 1, `issue comment` 1 |
| `atomaton-github-mcp/request_close_issue` | 9 | 356 | 39.6 | `api graphql` 156, `api repos/:repo/issues/:n/comments` 100, `api repos/:repo/issues/:n` 38, `issue comment` 15, `run list` 12, `issue view` 9, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` 1 |
| `atomaton-github-mcp/create_pr` | 11 | 294 | 26.7 | `api graphql` 80, `api repos/:repo/issues/:n/comments` 69, `api repos/:repo/issues/:n` 55, `api repos/:repo/collaborators` 11, `api repos/:repo/issues/comments/:n` 11, `api repos/:repo/pulls/:n/files` 11, `issue comment` 11, `pr create` 11, `run list` 11, `workflow run` 11, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 64 | 264 | 4.1 | `api graphql` 200, `issue view` 64 |
| `atomaton-github-mcp/update_pr` | 12 | 172 | 14.3 | `api repos/:repo/issues/:n` 58, `api repos/:repo/issues/:n/comments` 46, `api graphql` 32, `api repos/:repo/collaborators` 12, `pr edit` 12, `pr view` 12 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-search-mcp/search_issues` | 11 | 85 | 7.7 | `api repos/:repo/issues/:n/comments` 49, `api repos/:repo/issues` 20, `api repos/:repo/issues/:n` 7, `api graphql` 4, `api rate_limit` 4, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-github-mcp/get_issue` | 15 | 64 | 4.3 | `api graphql` 49, `issue view` 15 |
| `atomaton-github-mcp/get_workflow_run` | 31 | 62 | 2.0 | `api repos/:repo/actions/runs/:n` 31, `api repos/:repo/actions/runs/:n/jobs` 31 |
| `atomaton-github-mcp/get_job_log` | 45 | 45 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 45 |
| `atomaton-github-mcp/hand_off_after_ci` | 6 | 39 | 6.5 | `api repos/:repo/issues/:n` 15, `api repos/:repo/issues/:n/comments` 9, `issue comment` 6, `pr view` 6, `api graphql` 3 |
| `atomaton-github-mcp/get_pr` | 38 | 38 | 1.0 | `pr view` 38 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/get_pr_diff` | 26 | 27 | 1.0 | `api repos/:repo/pulls/:n` 26, `api repos/:repo/pulls/:n/files` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 13 | 26 | 2.0 | `api rate_limit` 13, `api search/issues` 13 |
| `atomaton-github-public-mcp/read_public_thread` | 9 | 21 | 2.3 | `api repos/:repo/issues/:n` 9, `api repos/:repo/issues/:n/comments` 9, `api repos/:repo/pulls/:n/reviews` 3 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 16 | 16 | 1.0 | `api repos/:repo/actions/runs` 10, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-mcp/get_pr_reviews` | 15 | 15 | 1.0 | `pr view` 15 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_prs` | 6 | 11 | 1.8 | `pr list` 6, `api graphql` 5 |
| `atomaton-github-mcp/get_branch` | 8 | 8 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/issue-210` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1, `api repos/:repo/branches/atomaton/update-v0.45.56` 1 |
| `atomaton-github-mcp/get_check_runs` | 7 | 7 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/list_pr_review_comments` | 4 | 4 | 1.0 | `api repos/:repo/pulls/:n/comments` 4 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 1024 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 382 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 180 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 53 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 45 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 33 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 13 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 9 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 9 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Validate PR** | (all) | 60 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 13 |
| Atomaton Validate PR | `release download` | 9 |
| Atomaton Validate PR | `pr view` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/d5c31ba770a852f78ba69a82eb786c026e0d0638/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Validate PR | `issue list` | 3 |
| Atomaton Validate PR | `workflow run` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/ed14c5fa71a67c3d416a768f8e5e54754cdab53f/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/4ce083ce9c12e5ef4df5ce51b492ff93edfc072e...d5c31ba770a852f78ba69a82eb786c026e0d0638` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/d5c31ba770a852f78ba69a82eb786c026e0d0638/statuses` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/4ce083ce9c12e5ef4df5ce51b492ff93edfc072e...ed14c5fa71a67c3d416a768f8e5e54754cdab53f` | 1 |
| **Atomaton Patrol** | (all) | 40 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api graphql` | 10 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 1 |

Total: 100 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-02 04:00 | 5 | 125 | 0 | Atomaton Patrol: 74, Atomaton Manual Comment: 2, Atomaton Sub-Issue Closed: 47, Atomaton New Release: 2 |
| 2027-01-02 05:00 | 3 | 53 | 0 | Atomaton Patrol: 51, Atomaton New Release: 2 |
| 2027-01-02 06:00 | 3 | 55 | 0 | Atomaton Patrol: 53, Atomaton New Release: 2 |
| 2027-01-02 07:00 | 3 | 53 | 0 | Atomaton Patrol: 51, Atomaton New Release: 2 |
| 2027-01-02 08:00 | 3 | 54 | 0 | Atomaton Patrol: 52, Atomaton New Release: 2 |
| 2027-01-02 09:00 | 4 | 78 | 10 | Atomaton Patrol: 18, Atomaton Validate PR: 60 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-02 04:00 | 4813 / 5000 | 4961 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 05:00 | 4984 / 5000 | 4986 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 06:00 | 4987 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 07:00 | 4985 / 5000 | 4998 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 08:00 | 4992 / 5000 | 4995 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 09:00 | 4991 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53246010035#1** |  |  | 47 | 0 |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / branch-guard | `api graphql` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / prune | `api graphql` | 3 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 24 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 7 |  |  |  |
| 53246010035 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 2 |  |  |  |
| **53246009315#1** |  |  | 2 | 0 |  |  |
| 53246009315 | Atomaton Manual Comment / parse | `api graphql` | 1 |  |  |  |
| 53246009315 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **53246614057#1** |  |  | 2 | 0 |  |  |
| 53246614057 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53246614057 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53248684342#1** |  |  | 23 | 0 | 5 | 2 |
| 53248684342 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53248684342 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53248684342 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53248684342 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53248684342 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53248684342 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53248684342 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53248684342 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| 53248684342 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 53248684342 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53248684342 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53248684342 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| **53251712060#1** |  |  | 29 | 0 | 4 | 4 |
| 53251712060 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53251712060 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53251712060 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53251712060 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53251712060 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53251712060 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53251712060 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53251712060 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53251712060 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53251712060 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53251712060 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53251712060 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53252451982#1** |  |  | 2 | 0 |  |  |
| 53252451982 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53252451982 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53254680983#1** |  |  | 22 | 0 | 4 | 2 |
| 53254680983 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53254680983 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53254680983 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53254680983 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53254680983 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53254680983 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53254680983 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53254680983 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53254680983 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53254680983 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53254680983 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53254680983 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53257914200#1** |  |  | 31 | 0 | 8 | 2 |
| 53257914200 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53257914200 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53257914200 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53257914200 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53257914200 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53257914200 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53257914200 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53257914200 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53257914200 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| 53257914200 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53257914200 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53257914200 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53257914200 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| **53259055364#1** |  |  | 2 | 0 |  |  |
| 53259055364 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53259055364 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53261201376#1** |  |  | 22 | 0 | 4 | 0 |
| 53261201376 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53261201376 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53261201376 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53261201376 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53261201376 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53261201376 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53261201376 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53261201376 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53261201376 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53261201376 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53261201376 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53261201376 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53263773322#1** |  |  | 29 | 0 | 4 | 0 |
| 53263773322 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53263773322 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53263773322 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53263773322 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53263773322 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53263773322 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53263773322 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53263773322 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53263773322 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53263773322 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53263773322 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53263773322 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53264458033#1** |  |  | 2 | 0 |  |  |
| 53264458033 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53264458033 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53266703720#1** |  |  | 22 | 0 | 8 | 2 |
| 53266703720 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53266703720 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53266703720 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53266703720 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53266703720 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53266703720 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53266703720 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53266703720 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53266703720 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53266703720 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53266703720 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53266703720 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53269879440#1** |  |  | 30 | 0 | 6 | 4 |
| 53269879440 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53269879440 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53269879440 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53269879440 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53269879440 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53269879440 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53269879440 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53269879440 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53269879440 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53269879440 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53269879440 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53269879440 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53269879440 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53270716045#1** |  |  | 2 | 0 |  |  |
| 53270716045 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53270716045 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53272740451#1** |  |  | 22 | 0 | 10 | 4 |
| 53272740451 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53272740451 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53272740451 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53272740451 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53272740451 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53272740451 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53272740451 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53272740451 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53272740451 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53272740451 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53272740451 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53272740451 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53275860896#1** |  |  | 18 | 0 | 3 | 3 |
| 53275860896 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53275860896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53275860896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53275860896 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53275860896 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53275860896 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53275860896 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53276703832#1** |  |  | 15 | 1 |  |  |
| 53276703832 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `api repos/:repo/commits/d5c31ba770a852f78ba69a82eb786c026e0d0638/check-runs` | 2 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `api repos/:repo/compare/4ce083ce9c12e5ef4df5ce51b492ff93edfc072e...d5c31ba770a852f78ba69a82eb786c026e0d0638` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53276703832 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53277601429#1** |  |  | 30 | 8 |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/commits/d5c31ba770a852f78ba69a82eb786c026e0d0638/check-runs` | 2 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/commits/d5c31ba770a852f78ba69a82eb786c026e0d0638/statuses` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/compare/4ce083ce9c12e5ef4df5ce51b492ff93edfc072e...d5c31ba770a852f78ba69a82eb786c026e0d0638` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53277601429 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53278006479#1** |  |  | 15 | 1 |  |  |
| 53278006479 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `api repos/:repo/commits/ed14c5fa71a67c3d416a768f8e5e54754cdab53f/check-runs` | 2 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `api repos/:repo/compare/4ce083ce9c12e5ef4df5ce51b492ff93edfc072e...ed14c5fa71a67c3d416a768f8e5e54754cdab53f` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53278006479 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
