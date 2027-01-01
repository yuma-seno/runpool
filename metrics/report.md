# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-01.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 129 | 2.3% | 80 | 763 | 8 | 10.3 |
| Last 30 days | 401 | 0.7% | 39 | 1,414 | 6 | 7.3 |
| Last year | 401 | 0.7% | 39 | 1,414 | 6 | 7.3 |
| All time | 401 | 0.7% | 39 | 1,414 | 6 | 7.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 398 |
| `failed` | 3 |

## Last 7 days

51 sessions.

**Ran to an end without a report:** 15 of 51 sessions whose last run the core recorded as `completed` — 29.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,837,578 tokens** over 61 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**85.3% of that prompt was served from cache**, over the 60 of 61 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 538,721 | 1,727,438 | 3,269,361 | 3,269,361 | 48,837,578 |
| messages per session | 80 | 110 | 143 | 143 | 4,002 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 47.1% |
| `engineer` | 20 | 39.2% |
| `atomaton` | 6 | 11.8% |
| `architect` | 1 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 500 | 4 | 0 | 0.8% |
| `bash` | 413 | 12 | 7 | 2.9% |
| `grep` | 137 | 3 | 0 | 2.2% |
| `load_skill` | 85 | 0 | 0 | 0% |
| `check_merge_readiness` | 76 | 0 | 0 | 0% |
| `fetch` | 67 | 1 | 0 | 1.5% |
| `get_issue_comments` | 52 | 0 | 0 | 0% |
| `get_job_log` | 47 | 4 | 0 | 8.5% |
| `commit_and_push` | 35 | 0 | 0 | 0% |
| `get_pr` | 34 | 0 | 0 | 0% |
| `get_workflow_run` | 32 | 0 | 0 | 0% |
| `get_pr_diff` | 19 | 0 | 0 | 0% |
| `list_workflow_runs` | 17 | 0 | 0 | 0% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `search_issues` | 11 | 0 | 0 | 0% |
| `search_public_issues` | 11 | 6 | 0 | 54.5% |
| `get_check_runs` | 10 | 0 | 0 | 0% |
| `edit` | 9 | 2 | 0 | 22.2% |
| `merge_pr` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_branch` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `list` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `glob` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 1 | 0% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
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
| `japanese` | 42 | 49.4% |
| `testing` | 20 | 23.5% |
| `object-design` | 19 | 22.4% |
| `invariant-shape` | 4 | 4.7% |

## Last 30 days

178 sessions.

**Ran to an end without a report:** 30 of 178 sessions whose last run the core recorded as `completed` — 16.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**96,063,393 tokens** over 208 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.3% of that prompt was served from cache**, over the 204 of 208 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 310,110 | 1,029,671 | 2,174,418 | 3,269,361 | 96,063,393 |
| messages per session | 47 | 105 | 164 | 191 | 9,229 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 73 | 41% |
| `engineer` | 64 | 36% |
| `atomaton` | 35 | 19.7% |
| `architect` | 6 | 3.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,108 | 42 | 18 | 3.8% |
| `read` | 749 | 13 | 1 | 1.7% |
| `grep` | 300 | 9 | 0 | 3% |
| `check_merge_readiness` | 149 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `fetch` | 112 | 7 | 0 | 6.3% |
| `commit_and_push` | 110 | 3 | 0 | 2.7% |
| `load_skill` | 107 | 0 | 0 | 0% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 53 | 0 | 0 | 0% |
| `get_pr` | 49 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 15 | 0 | 0 | 0% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 1 | 0 | 12.5% |
| `get_pr_reviews` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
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
| `japanese` | 56 | 52.3% |
| `testing` | 23 | 21.5% |
| `object-design` | 22 | 20.6% |
| `invariant-shape` | 4 | 3.7% |
| `pipeline-setup` | 1 | 0.9% |
| `web-search` | 1 | 0.9% |

## Last year

178 sessions.

**Ran to an end without a report:** 30 of 178 sessions whose last run the core recorded as `completed` — 16.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**96,063,393 tokens** over 208 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.3% of that prompt was served from cache**, over the 204 of 208 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 310,110 | 1,029,671 | 2,174,418 | 3,269,361 | 96,063,393 |
| messages per session | 47 | 105 | 164 | 191 | 9,229 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 73 | 41% |
| `engineer` | 64 | 36% |
| `atomaton` | 35 | 19.7% |
| `architect` | 6 | 3.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,108 | 42 | 18 | 3.8% |
| `read` | 749 | 13 | 1 | 1.7% |
| `grep` | 300 | 9 | 0 | 3% |
| `check_merge_readiness` | 149 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `fetch` | 112 | 7 | 0 | 6.3% |
| `commit_and_push` | 110 | 3 | 0 | 2.7% |
| `load_skill` | 107 | 0 | 0 | 0% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 53 | 0 | 0 | 0% |
| `get_pr` | 49 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 15 | 0 | 0 | 0% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 1 | 0 | 12.5% |
| `get_pr_reviews` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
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
| `japanese` | 56 | 52.3% |
| `testing` | 23 | 21.5% |
| `object-design` | 22 | 20.6% |
| `invariant-shape` | 4 | 3.7% |
| `pipeline-setup` | 1 | 0.9% |
| `web-search` | 1 | 0.9% |

## All time

196 sessions.

**Ran to an end without a report:** 30 of 178 sessions whose last run the core recorded as `completed` — 16.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 18 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**96,063,393 tokens** over 208 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**87.3% of that prompt was served from cache**, over the 204 of 208 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 310,110 | 1,029,671 | 2,174,418 | 3,269,361 | 96,063,393 |
| messages per session | 38 | 101 | 164 | 191 | 9,334 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 90 | 45.9% |
| `engineer` | 65 | 33.2% |
| `atomaton` | 35 | 17.9% |
| `architect` | 6 | 3.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,108 | 42 | 18 | 3.8% |
| `read` | 749 | 13 | 1 | 1.7% |
| `grep` | 300 | 9 | 0 | 3% |
| `check_merge_readiness` | 149 | 0 | 0 | 0% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `fetch` | 112 | 7 | 0 | 6.3% |
| `commit_and_push` | 110 | 3 | 0 | 2.7% |
| `load_skill` | 107 | 0 | 0 | 0% |
| `create_pr` | 104 | 30 | 0 | 28.8% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `merge_pr` | 57 | 0 | 0 | 0% |
| `request_close_issue` | 55 | 0 | 0 | 0% |
| `get_job_log` | 54 | 4 | 0 | 7.4% |
| `get_issue` | 53 | 0 | 0 | 0% |
| `get_pr` | 49 | 0 | 0 | 0% |
| `get_workflow_run` | 44 | 0 | 0 | 0% |
| `get_pr_diff` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 37 | 2 | 0 | 5.4% |
| `list_workflow_runs` | 30 | 0 | 0 | 0% |
| `launch_sub_agent` | 28 | 5 | 0 | 17.9% |
| `update_pr` | 25 | 2 | 0 | 8% |
| `write` | 23 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 4 | 0 | 19% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 18 | 1 | 0 | 5.6% |
| `search_issues` | 15 | 0 | 0 | 0% |
| `glob` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 13 | 6 | 0 | 46.2% |
| `get_issue_family` | 11 | 0 | 3 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 1 | 0 | 12.5% |
| `get_pr_reviews` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 4 | 0 | 1 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `publish_draft` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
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
| `japanese` | 56 | 52.3% |
| `testing` | 23 | 21.5% |
| `object-design` | 22 | 20.6% |
| `invariant-shape` | 4 | 3.7% |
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
| `atomaton-github-mcp/check_merge_readiness` | 58 | 556 | 9.6 | `api graphql` 89, `pr view` 60, `api repos/:repo/actions/runs` 58, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 58, `api repos/:repo/issues/:n/comments` 58, `api repos/:repo/pulls/:n/files` 58, `api repos/:repo/rules/branches/atomaton/issue-186` 41, `api repos/:repo/rules/branches/main` 17, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/12fc7a9ea1bfbcb15de7dea92a28feb179636920/check-runs` 3, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/commits/f664d92900bfd2af93e064518a0fdcaf943d454a/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/compare/main...12fc7a9ea1bfbcb15de7dea92a28feb179636920` 3, `api repos/:repo/compare/main...f664d92900bfd2af93e064518a0fdcaf943d454a` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/8d0f882e40935e0b7534a129bd109470787a02cd/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...8d0f882e40935e0b7534a129bd109470787a02cd` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...1ae079003ea226d6540064f7ed96fcd98d4c301e` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/atomaton/issue-186...e085c22f499b148eebca1e36b6023eb2cc705ddb` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 27 | 483 | 17.9 | `api repos/:repo/issues/:n` 128, `api repos/:repo/issues/:n/comments` 116, `api graphql` 112, `pr list` 27, `api repos/:repo/pulls/:n/files` 19, `run list` 18, `workflow run` 18, `api repos/:repo/collaborators/yuma-seno/permission` 17, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 9 | 399 | 44.3 | `api graphql` 114, `api repos/:repo/issues/:n/comments` 100, `api repos/:repo/issues/:n` 79, `api repos/:repo/actions/runs` 9, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 9, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/pulls/:n/files` 9, `pr view` 9, `workflow run` 9, `api repos/:repo/pulls` 8, `pr merge` 8, `api repos/:repo/rules/branches/atomaton/issue-186` 6, `api repos/:repo/rules/branches/main` 3, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/1863266c526b9fd4bdc67e8ff76ec4abaabea435/check-runs` 1, `api repos/:repo/commits/2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/commits/c3dfa0f2b1013b346879c68991d70670e4f8aed1/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...1863266c526b9fd4bdc67e8ff76ec4abaabea435` 1, `api repos/:repo/compare/atomaton/issue-186...2b6a56d80e5e93880e91fc73d494ddc8cffb2a4d` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...c3dfa0f2b1013b346879c68991d70670e4f8aed1` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-186` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs/heads/atomaton/issue-201` 1, `issue comment` 1 |
| `atomaton-github-mcp/request_close_issue` | 8 | 346 | 43.3 | `api graphql` 153, `api repos/:repo/issues/:n/comments` 99, `api repos/:repo/issues/:n` 35, `issue comment` 14, `run list` 12, `issue view` 8, `issue close` 7, `api repos/:repo/collaborators/yuma-seno/permission` 6, `workflow run` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` 1 |
| `atomaton-github-mcp/create_pr` | 10 | 271 | 27.1 | `api graphql` 75, `api repos/:repo/issues/:n/comments` 63, `api repos/:repo/issues/:n` 50, `api repos/:repo/collaborators` 10, `api repos/:repo/issues/comments/:n` 10, `api repos/:repo/pulls/:n/files` 10, `issue comment` 10, `pr create` 10, `run list` 10, `workflow run` 10, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 6, `api repos/:repo/pulls` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 49 | 218 | 4.4 | `api graphql` 169, `issue view` 49 |
| `atomaton-github-mcp/update_pr` | 10 | 150 | 15.0 | `api repos/:repo/issues/:n` 50, `api repos/:repo/issues/:n/comments` 40, `api graphql` 30, `api repos/:repo/collaborators` 10, `pr edit` 10, `pr view` 10 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-search-mcp/search_issues` | 10 | 79 | 7.9 | `api repos/:repo/issues/:n/comments` 46, `api repos/:repo/issues` 19, `api repos/:repo/issues/:n` 6, `api rate_limit` 4, `api graphql` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-github-mcp/get_workflow_run` | 25 | 50 | 2.0 | `api repos/:repo/actions/runs/:n` 25, `api repos/:repo/actions/runs/:n/jobs` 25 |
| `atomaton-github-mcp/get_issue` | 11 | 48 | 4.4 | `api graphql` 37, `issue view` 11 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 35 | 11.7 | `api graphql` 13, `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr list` 1, `pr view` 1 |
| `atomaton-github-mcp/get_job_log` | 32 | 32 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 32 |
| `atomaton-github-mcp/get_pr` | 29 | 29 | 1.0 | `pr view` 29 |
| `atomaton-github-mcp/get_pr_diff` | 20 | 20 | 1.0 | `api repos/:repo/pulls/:n` 20 |
| `atomaton-github-public-mcp/search_public_issues` | 10 | 20 | 2.0 | `api rate_limit` 10, `api search/issues` 10 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 13 | 13 | 1.0 | `api repos/:repo/actions/runs` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6 |
| `atomaton-github-public-mcp/read_public_thread` | 5 | 11 | 2.2 | `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/pulls/:n/reviews` 1 |
| `atomaton-github-mcp/get_branch` | 7 | 7 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1, `api repos/:repo/branches/atomaton/update-v0.45.56` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_check_runs` | 6 | 6 | 1.0 | `api repos/:repo/commits/atomaton/issue-186/check-runs` 2, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/hand_off_after_ci` | 1 | 5 | 5.0 | `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 1, `issue comment` 1, `pr view` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 2 | 2.0 | `api rate_limit` 1, `search code` 1 |
| `atomaton-files-mcp/read` | 631 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 371 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 116 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 50 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 45 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Validate PR** | (all) | 241 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 45 |
| Atomaton Validate PR | `release download` | 37 |
| Atomaton Validate PR | `pr view` | 27 |
| Atomaton Validate PR | `run list` | 16 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 12 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 9 |
| Atomaton Validate PR | `issue list` | 9 |
| Atomaton Validate PR | `api graphql` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Validate PR | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 7 |
| Atomaton Validate PR | `workflow run` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...520e298c7fc7031a81830fc9354fda25da18ba76` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...b0a38e8199175731b632383dec9e3669e65232a8` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/statuses` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/statuses` | 1 |
| **Atomaton Runner** | (all) | 113 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 29 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 24 |
| Atomaton Runner | `run list` | 12 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 8 |
| Atomaton Runner | `pr view` | 8 |
| Atomaton Runner | `api graphql` | 5 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Runner | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 2 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 2 |
| Atomaton Runner | `workflow run` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 1 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Runner | `api repos/:repo/collaborators` | 1 |
| Atomaton Runner | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/compare/main...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `issue view` | 1 |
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
| **Atomaton Manual Comment** | (all) | 24 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 5 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Check** | (all) | 23 |
| Atomaton Check | `api repos/:repo/issues/:n` | 4 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 1 |
| **Atomaton Update** | (all) | 22 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `api repos/:repo/issues/:n` | 2 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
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

Total: 513 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 08:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 09:00 | 3 | 84 | 12 | Atomaton Patrol: 82, Atomaton New Release: 2 |
| 2027-01-01 10:00 | 3 | 85 | 12 | Atomaton Patrol: 83, Atomaton New Release: 2 |
| 2027-01-01 11:00 | 3 | 83 | 12 | Atomaton Patrol: 81, Atomaton New Release: 2 |
| 2027-01-01 12:00 | 18 | 513 | 95 | Atomaton Patrol: 86, Atomaton Validate PR: 241, Atomaton Runner: 113, Atomaton Check: 23, Atomaton Update: 22, Atomaton Deploy Entry: 0, Atomaton New Release: 4, Atomaton Manual Comment: 24 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 08:00 | 4990 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 09:00 | 4990 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 10:00 | 4991 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 11:00 | 4981 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 12:00 | 4829 / 5000 | 4959 / 5000 | 30 / 30 | 10 / 10 | 4975 / 5000 | 4956 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53130093224#1** |  |  | 2 | 0 |  |  |
| 53130093224 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53130093224 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53132515645#1** |  |  | 37 | 6 | -11 | 4 |
| 53132515645 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53132515645 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53132515645 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53132515645 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53132515645 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53132515645 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53132515645 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53135941549#1** |  |  | 45 | 6 | 7 | 6 |
| 53135941549 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53135941549 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53135941549 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53135941549 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53135941549 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53135941549 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53135941549 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 53135941549 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53137076922#1** |  |  | 4 | 0 |  |  |
| 53137076922 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53137076922 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53137076922 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53137076922 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53137123658#1** |  |  | 0 | 0 |  |  |
| **53137089647#1** |  |  | 22 | 1 |  |  |
| 53137089647 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53137089647 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53137089647 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53137089647 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53137089647 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53137089647 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53137089647 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53137139218#1** |  |  | 19 | 1 |  |  |
| 53137139218 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53137139218 | Atomaton Validate PR / machinery | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...520e298c7fc7031a81830fc9354fda25da18ba76` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 2 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...520e298c7fc7031a81830fc9354fda25da18ba76` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53137139218 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53137264297#1** |  |  | 11 | 1 |  |  |
| 53137264297 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 1 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53137264297 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53137877217#1** |  |  | 33 | 8 |  |  |
| 53137877217 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53137877217 | Atomaton Validate PR / machinery | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...520e298c7fc7031a81830fc9354fda25da18ba76` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 2 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/statuses` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...520e298c7fc7031a81830fc9354fda25da18ba76` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53137877217 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53138345802#1** |  |  | 19 | 1 |  |  |
| 53138345802 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53138345802 | Atomaton Validate PR / machinery | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 2 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53138345802 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53137983887#1** |  |  | 113 | 26 | 43 | 11 |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 29 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 53137983887 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 8 |  |  |  |
| 53137983887 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api graphql` | 5 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 3 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 2 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 53137983887 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/commits/520e298c7fc7031a81830fc9354fda25da18ba76/check-runs` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/compare/main...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 53137983887 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **53138443505#1** |  |  | 18 | 1 |  |  |
| 53138443505 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53138443505 | Atomaton Validate PR / machinery | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 2 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53138443505 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53138492621#1** |  |  | 12 | 1 |  |  |
| 53138492621 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 1 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53138492621 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53139133358#1** |  |  | 48 | 13 |  |  |
| 53139133358 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53139133358 | Atomaton Validate PR / machinery | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 2 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/statuses` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53139133358 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53139260996#1** |  |  | 41 | 0 | 41 | 4 |
| 53139260996 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53139260996 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 33 |  |  |  |
| 53139260996 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53139260996 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53139260996 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53139260996 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53140647454#1** |  |  | 24 | 10 |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 53140647454 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **53140683423#1** |  |  | 27 | 10 |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/check-runs` | 2 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b437a8863df7d9de515e815c46342c091b72d97/statuses` | 1 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...1b437a8863df7d9de515e815c46342c091b72d97` | 1 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53140683423 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53140999335#1** |  |  | 16 | 1 |  |  |
| 53140999335 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` | 2 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...b0a38e8199175731b632383dec9e3669e65232a8` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53140999335 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53141093344#1** |  |  | 15 | 1 |  |  |
| 53141093344 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` | 2 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...b0a38e8199175731b632383dec9e3669e65232a8` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53141093344 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53141703208#1** |  |  | 46 | 14 |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/check-runs` | 2 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/commits/b0a38e8199175731b632383dec9e3669e65232a8/statuses` | 1 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/compare/4060325c5b00d3d929f0a6038fc76fd41f69976a...b0a38e8199175731b632383dec9e3669e65232a8` | 1 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53141703208 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
