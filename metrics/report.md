# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-01.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 128 | 2.3% | 82 | 763 | 8 | 10.3 |
| Last 30 days | 405 | 0.7% | 40 | 1,414 | 7 | 7.3 |
| Last year | 405 | 0.7% | 40 | 1,414 | 7 | 7.3 |
| All time | 405 | 0.7% | 40 | 1,414 | 7 | 7.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 402 |
| `failed` | 3 |

## Last 7 days

51 sessions.

**Ran to an end without a report:** 16 of 51 sessions whose last run the core recorded as `completed` — 31.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**55,510,643 tokens** over 63 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**83.6% of that prompt was served from cache**, over the 62 of 63 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 584,145 | 1,879,734 | 3,984,376 | 3,984,376 | 55,510,643 |
| messages per session | 81 | 112 | 137 | 137 | 4,115 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 47.1% |
| `engineer` | 21 | 41.2% |
| `atomaton` | 5 | 9.8% |
| `architect` | 1 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 533 | 4 | 0 | 0.8% |
| `bash` | 413 | 12 | 7 | 2.9% |
| `grep` | 148 | 3 | 0 | 2% |
| `load_skill` | 93 | 0 | 0 | 0% |
| `check_merge_readiness` | 77 | 0 | 0 | 0% |
| `fetch` | 59 | 1 | 0 | 1.7% |
| `get_issue_comments` | 52 | 0 | 0 | 0% |
| `get_job_log` | 51 | 4 | 0 | 7.8% |
| `commit_and_push` | 36 | 0 | 0 | 0% |
| `get_pr` | 35 | 0 | 0 | 0% |
| `get_workflow_run` | 34 | 0 | 0 | 0% |
| `get_pr_diff` | 20 | 0 | 0 | 0% |
| `edit` | 19 | 2 | 0 | 10.5% |
| `list_workflow_runs` | 18 | 0 | 0 | 0% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `update_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `get_check_runs` | 10 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `launch_sub_agent` | 8 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `request_close_issue` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `search_public_issues` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 1 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_pr_review_comments` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 278 | 67.3% |
| `edit` | 71 | 17.2% |
| `open` | 41 | 9.9% |
| `verify` | 12 | 2.9% |
| `search` | 11 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 43 | 46.2% |
| `testing` | 22 | 23.7% |
| `object-design` | 21 | 22.6% |
| `invariant-shape` | 7 | 7.5% |

## Last 30 days

181 sessions.

**Ran to an end without a report:** 31 of 181 sessions whose last run the core recorded as `completed` — 17.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**104,773,871 tokens** over 212 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.4% of that prompt was served from cache**, over the 208 of 212 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 313,829 | 1,052,378 | 3,268,448 | 3,984,376 | 104,773,871 |
| messages per session | 47 | 105 | 164 | 191 | 9,541 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 74 | 40.9% |
| `engineer` | 65 | 35.9% |
| `atomaton` | 36 | 19.9% |
| `architect` | 6 | 3.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,108 | 42 | 18 | 3.8% |
| `read` | 818 | 13 | 1 | 1.6% |
| `grep` | 322 | 9 | 0 | 2.8% |
| `check_merge_readiness` | 151 | 0 | 0 | 0% |
| `edit` | 147 | 7 | 0 | 4.8% |
| `load_skill` | 117 | 0 | 0 | 0% |
| `commit_and_push` | 112 | 3 | 0 | 2.7% |
| `fetch` | 112 | 7 | 0 | 6.3% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 67 | 0 | 0 | 0% |
| `get_job_log` | 58 | 4 | 0 | 6.9% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `get_issue` | 55 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_pr` | 50 | 0 | 0 | 0% |
| `get_workflow_run` | 46 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 31 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 26 | 0 | 0 | 0% |
| `update_pr` | 26 | 2 | 0 | 7.7% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `glob` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_pr_reviews` | 8 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `list_pr_review_comments` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 639 | 57.7% |
| `edit` | 237 | 21.4% |
| `open` | 120 | 10.8% |
| `verify` | 59 | 5.3% |
| `search` | 53 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 59 | 50.4% |
| `testing` | 25 | 21.4% |
| `object-design` | 24 | 20.5% |
| `invariant-shape` | 7 | 6% |
| `pipeline-setup` | 1 | 0.9% |
| `web-search` | 1 | 0.9% |

## Last year

181 sessions.

**Ran to an end without a report:** 31 of 181 sessions whose last run the core recorded as `completed` — 17.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**104,773,871 tokens** over 212 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.4% of that prompt was served from cache**, over the 208 of 212 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 313,829 | 1,052,378 | 3,268,448 | 3,984,376 | 104,773,871 |
| messages per session | 47 | 105 | 164 | 191 | 9,541 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 74 | 40.9% |
| `engineer` | 65 | 35.9% |
| `atomaton` | 36 | 19.9% |
| `architect` | 6 | 3.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,108 | 42 | 18 | 3.8% |
| `read` | 818 | 13 | 1 | 1.6% |
| `grep` | 322 | 9 | 0 | 2.8% |
| `check_merge_readiness` | 151 | 0 | 0 | 0% |
| `edit` | 147 | 7 | 0 | 4.8% |
| `load_skill` | 117 | 0 | 0 | 0% |
| `commit_and_push` | 112 | 3 | 0 | 2.7% |
| `fetch` | 112 | 7 | 0 | 6.3% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 67 | 0 | 0 | 0% |
| `get_job_log` | 58 | 4 | 0 | 6.9% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `get_issue` | 55 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_pr` | 50 | 0 | 0 | 0% |
| `get_workflow_run` | 46 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 31 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 26 | 0 | 0 | 0% |
| `update_pr` | 26 | 2 | 0 | 7.7% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `glob` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_pr_reviews` | 8 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `list_pr_review_comments` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 639 | 57.7% |
| `edit` | 237 | 21.4% |
| `open` | 120 | 10.8% |
| `verify` | 59 | 5.3% |
| `search` | 53 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 59 | 50.4% |
| `testing` | 25 | 21.4% |
| `object-design` | 24 | 20.5% |
| `invariant-shape` | 7 | 6% |
| `pipeline-setup` | 1 | 0.9% |
| `web-search` | 1 | 0.9% |

## All time

200 sessions.

**Ran to an end without a report:** 31 of 181 sessions whose last run the core recorded as `completed` — 17.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 19 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**104,773,871 tokens** over 212 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.4% of that prompt was served from cache**, over the 208 of 212 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 313,829 | 1,052,378 | 3,268,448 | 3,984,376 | 104,773,871 |
| messages per session | 39 | 105 | 164 | 191 | 9,652 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 92 | 46% |
| `engineer` | 66 | 33% |
| `atomaton` | 36 | 18% |
| `architect` | 6 | 3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,108 | 42 | 18 | 3.8% |
| `read` | 818 | 13 | 1 | 1.6% |
| `grep` | 322 | 9 | 0 | 2.8% |
| `check_merge_readiness` | 151 | 0 | 0 | 0% |
| `edit` | 147 | 7 | 0 | 4.8% |
| `load_skill` | 117 | 0 | 0 | 0% |
| `commit_and_push` | 112 | 3 | 0 | 2.7% |
| `fetch` | 112 | 7 | 0 | 6.3% |
| `create_pr` | 105 | 30 | 0 | 28.6% |
| `get_issue_comments` | 67 | 0 | 0 | 0% |
| `get_job_log` | 58 | 4 | 0 | 6.9% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `get_issue` | 55 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_pr` | 50 | 0 | 0 | 0% |
| `get_workflow_run` | 46 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 31 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `list` | 26 | 0 | 0 | 0% |
| `update_pr` | 26 | 2 | 0 | 7.7% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `glob` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 16 | 0 | 0 | 0% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `list_prs` | 10 | 1 | 0 | 10% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_pr_reviews` | 8 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `list_pr_review_comments` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 639 | 57.7% |
| `edit` | 237 | 21.4% |
| `open` | 120 | 10.8% |
| `verify` | 59 | 5.3% |
| `search` | 53 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 59 | 50.4% |
| `testing` | 25 | 21.4% |
| `object-design` | 24 | 20.5% |
| `invariant-shape` | 7 | 6% |
| `pipeline-setup` | 1 | 0.9% |
| `web-search` | 1 | 0.9% |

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
| `atomaton-github-mcp/check_merge_readiness` | 64 | 611 | 9.5 | `api graphql` 91, `api repos/:repo/pulls/:n/files` 68, `pr view` 66, `api repos/:repo/actions/runs` 64, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 64, `api repos/:repo/issues/:n/comments` 64, `api repos/:repo/rules/branches/atomaton/issue-186` 41, `api repos/:repo/rules/branches/main` 23, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` 3, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 3, `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/compare/main...12fc7a9ea1bfbcb15de7dea92a28feb179636920` 3, `api repos/:repo/compare/main...1b437a8863df7d9de515e815c46342c091b72d97` 3, `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/compare/main...11e8d49be601a1a869aaa09f7ca44ea1a4597069` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b0a38e8199175731b632383dec9e3669e65232a8` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 29 | 504 | 17.4 | `api repos/:repo/issues/:n` 133, `api repos/:repo/issues/:n/comments` 121, `api graphql` 114, `pr list` 29, `api repos/:repo/pulls/:n/files` 21, `run list` 19, `workflow run` 19, `api repos/:repo/collaborators/yuma-seno/permission` 18, `api repos/:repo/actions/runs/:n/jobs` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 9 | 399 | 44.3 | `api graphql` 114, `api repos/:repo/issues/:n/comments` 100, `api repos/:repo/issues/:n` 79, `api repos/:repo/actions/runs` 9, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 9, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/pulls/:n/files` 9, `pr view` 9, `workflow run` 9, `api repos/:repo/pulls` 8, `pr merge` 8, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 3, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `issue comment` 1 |
| `atomaton-github-mcp/request_close_issue` | 8 | 346 | 43.3 | `api graphql` 153, `api repos/:repo/issues/:n/comments` 99, `api repos/:repo/issues/:n` 35, `issue comment` 14, `run list` 12, `issue view` 8, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1 |
| `atomaton-github-mcp/create_pr` | 11 | 294 | 26.7 | `api graphql` 80, `api repos/:repo/issues/:n/comments` 69, `api repos/:repo/issues/:n` 55, `api repos/:repo/collaborators` 11, `api repos/:repo/issues/comments/:n` 11, `api repos/:repo/pulls/:n/files` 11, `issue comment` 11, `pr create` 11, `run list` 11, `workflow run` 11, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 59 | 249 | 4.2 | `api graphql` 190, `issue view` 59 |
| `atomaton-github-mcp/update_pr` | 10 | 150 | 15.0 | `api repos/:repo/issues/:n` 50, `api repos/:repo/issues/:n/comments` 40, `api graphql` 30, `api repos/:repo/collaborators` 10, `pr edit` 10, `pr view` 10 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-search-mcp/search_issues` | 11 | 85 | 7.7 | `api repos/:repo/issues/:n/comments` 49, `api repos/:repo/issues` 20, `api repos/:repo/issues/:n` 7, `api graphql` 4, `api rate_limit` 4, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-github-mcp/get_workflow_run` | 28 | 56 | 2.0 | `api repos/:repo/actions/runs/:n` 28, `api repos/:repo/actions/runs/:n/jobs` 28 |
| `atomaton-github-mcp/get_issue` | 13 | 56 | 4.3 | `api graphql` 43, `issue view` 13 |
| `atomaton-github-mcp/get_job_log` | 37 | 37 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 37 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/get_pr` | 34 | 34 | 1.0 | `pr view` 34 |
| `atomaton-github-public-mcp/search_public_issues` | 12 | 24 | 2.0 | `api rate_limit` 12, `api search/issues` 12 |
| `atomaton-github-mcp/get_pr_diff` | 23 | 23 | 1.0 | `api repos/:repo/pulls/:n` 23 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 15 | 15 | 1.0 | `api repos/:repo/actions/runs` 9, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-public-mcp/read_public_thread` | 7 | 15 | 2.1 | `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 7, `api repos/:repo/pulls/:n/reviews` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 11 | 11 | 1.0 | `pr view` 11 |
| `atomaton-github-mcp/list_prs` | 6 | 11 | 1.8 | `pr list` 6, `api graphql` 5 |
| `atomaton-github-mcp/hand_off_after_ci` | 2 | 10 | 5.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 2, `issue comment` 2, `pr view` 2 |
| `atomaton-github-mcp/get_branch` | 8 | 8 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/issue-210` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1, `api repos/:repo/branches/atomaton/update-v0.45.56` 1 |
| `atomaton-github-mcp/get_check_runs` | 7 | 7 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_pr_review_comments` | 2 | 2 | 1.0 | `api repos/:repo/pulls/:n/comments` 2 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 880 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 374 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 162 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 52 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 45 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 13 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 13 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 9 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 312 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 79 |
| Atomaton Runner | `api graphql` | 61 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 45 |
| Atomaton Runner | `run list` | 25 |
| Atomaton Runner | `pr view` | 12 |
| Atomaton Runner | `issue view` | 8 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 7 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Runner | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 6 |
| Atomaton Runner | `pr list` | 6 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 5 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 5 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 5 |
| Atomaton Runner | `api rate_limit` | 4 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...11e8d49be601a1a869aaa09f7ca44ea1a4597069` | 4 |
| Atomaton Runner | `workflow run` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Runner | `api repos/:repo/collaborators` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` | 2 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-210` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr create` | 1 |
| **Atomaton Validate PR** | (all) | 137 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 32 |
| Atomaton Validate PR | `run list` | 16 |
| Atomaton Validate PR | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 14 |
| Atomaton Validate PR | `pr view` | 11 |
| Atomaton Validate PR | `api graphql` | 9 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 8 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 7 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/e751837b1004f45f7893caa8d4341a1e4030c505/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Validate PR | `issue comment` | 1 |
| **Atomaton Entry** | (all) | 108 |
| Atomaton Entry | `api graphql` | 30 |
| Atomaton Entry | `api repos/:repo/issues/:n/comments` | 30 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 21 |
| Atomaton Entry | `run list` | 12 |
| Atomaton Entry | `api rate_limit` | 2 |
| Atomaton Entry | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Entry | `issue view` | 2 |
| Atomaton Entry | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Entry | `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` | 1 |
| Atomaton Entry | `api repos/:repo/issues` | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Entry | `label create` | 1 |
| Atomaton Entry | `pr list` | 1 |
| Atomaton Entry | `workflow run` | 1 |
| **Atomaton Check** | (all) | 39 |
| Atomaton Check | `api repos/:repo/issues/:n` | 9 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 9 |
| Atomaton Check | `api graphql` | 3 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 3 |
| Atomaton Check | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 3 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Check | `pr view` | 3 |
| Atomaton Check | `run list` | 3 |
| Atomaton Check | `workflow run` | 3 |
| **Atomaton Patrol** | (all) | 38 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 8 |
| Atomaton Patrol | `api rate_limit` | 7 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api graphql` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 636 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 15:00 | 10 | 211 | 23 | Atomaton Patrol: 98, Atomaton Validate PR: 62, Atomaton PR Closed: 14, Atomaton Check: 10, Atomaton Deploy Entry: 0, Atomaton New Release: 4, Atomaton Update: 23 |
| 2027-01-01 16:00 | 10 | 207 | 22 | Atomaton Patrol: 98, Atomaton Validate PR: 62, Atomaton PR Closed: 14, Atomaton Check: 9, Atomaton Deploy Entry: 0, Atomaton New Release: 4, Atomaton Update: 20 |
| 2027-01-01 17:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 18:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 19:00 | 14 | 626 | 118 | Atomaton Patrol: 82, Atomaton New Release: 2, Atomaton Entry: 108, Atomaton Validate PR: 96, Atomaton Runner: 312, Atomaton Check: 26 |
| 2027-01-01 20:00 | 6 | 55 | 9 | Atomaton Validate PR: 41, Atomaton Check: 13, Atomaton Patrol: 1 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 15:00 | 4935 / 5000 | 4990 / 5000 | 30 / 30 | 10 / 10 | 4882 / 5000 | 4951 / 5000 |
| 2027-01-01 16:00 | 4931 / 5000 | 4984 / 5000 | 30 / 30 | 10 / 10 | 4968 / 5000 | 4940 / 5000 |
| 2027-01-01 17:00 | 4932 / 5000 | 4989 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 18:00 | 4982 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 19:00 | 4912 / 5000 | 4940 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 20:00 | unknown | unknown | unknown | unknown | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53181156660#1** |  |  | 36 | 6 | 4 | 2 |
| 53181156660 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53181156660 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53181156660 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53181156660 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53181156660 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53181156660 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53181156660 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53184883573#1** |  |  | 45 | 6 | 8 | 5 |
| 53184883573 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53184883573 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53184883573 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53184883573 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53184883573 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53184883573 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53184883573 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53184883573 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53185552651#1** |  |  | 2 | 0 |  |  |
| 53185552651 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53185552651 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53188440757#1** |  |  | 37 | 6 | 7 | 0 |
| 53188440757 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53188440757 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53188440757 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53188440757 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53188440757 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53188440757 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53188440757 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53188646405#1** |  |  | 108 | 26 | 14 | 18 |
| 53188646405 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53188646405 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api graphql` | 30 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/issues/:n` | 19 |  |  |  |
| 53188646405 | Atomaton Entry / run | `run list` | 12 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api rate_limit` | 2 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 53188646405 | Atomaton Entry / run | `issue view` | 2 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/issues` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `label create` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `pr list` | 1 |  |  |  |
| 53188646405 | Atomaton Entry / run | `workflow run` | 1 |  |  |  |
| **53189567471#1** |  |  | 9 | 1 |  |  |
| 53189567471 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53189567471 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53189636845#1** |  |  | 13 | 0 |  |  |
| 53189636845 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53189636845 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 1 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53189636845 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53189125553#1** |  |  | 97 | 18 | 17 | 17 |
| 53189125553 | Atomaton Runner / run | `api graphql` | 25 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 53189125553 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 53189125553 | Atomaton Runner / run | `pr list` | 4 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-210` | 2 |  |  |  |
| 53189125553 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53189125553 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 53189125553 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 53189125553 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **53189892064#1** |  |  | 41 | 9 |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 53189892064 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53190093832#1** |  |  | 9 | 1 |  |  |
| 53190093832 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53190093832 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53190156975#1** |  |  | 13 | 0 |  |  |
| 53190156975 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53190156975 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 1 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53190156975 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53190384571#1** |  |  | 28 | 7 |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53190384571 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53191597623#1** |  |  | 9 | 1 |  |  |
| 53191597623 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53191597623 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53189981544#1** |  |  | 215 | 43 | 42 | 20 |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 54 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 27 |  |  |  |
| 53189981544 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 53189981544 | Atomaton Runner / run | `pr view` | 12 |  |  |  |
| 53189981544 | Atomaton Runner / run | `issue view` | 8 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 6 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 5 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 5 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/compare/main...11e8d49be601a1a869aaa09f7ca44ea1a4597069` | 4 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 3 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 3 |  |  |  |
| 53189981544 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53189981544 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-210` | 1 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53189981544 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53189981544 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| **53191650920#1** |  |  | 13 | 0 |  |  |
| 53191650920 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53191650920 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 1 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53191650920 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53191820738#1** |  |  | 8 | 1 |  |  |
| 53191820738 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53191820738 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53191820738 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53191820738 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53191820738 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53191820738 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53191820738 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **53191929128#1** |  |  | 24 | 7 |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/commits/11e8d49be601a1a869aaa09f7ca44ea1a4597069/check-runs` | 2 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53191929128 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53192059601#1** |  |  | 9 | 1 |  |  |
| 53192059601 | Atomaton Validate PR / validate | `api repos/:repo/commits/e751837b1004f45f7893caa8d4341a1e4030c505/check-runs` | 2 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53192059601 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53192136774#1** |  |  | 0 | 0 |  |  |
| **53192170478#1** |  |  | 1 | 0 |  |  |
| 53192170478 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
