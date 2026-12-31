# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 119 | 1.7% | 76 | 763 | 8 | 10.5 |
| Last 30 days | 364 | 0.5% | 35 | 1,414 | 6 | 7.2 |
| Last year | 364 | 0.5% | 35 | 1,414 | 6 | 7.2 |
| All time | 364 | 0.5% | 35 | 1,414 | 6 | 7.2 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 362 |
| `failed` | 2 |

## Last 7 days

44 sessions.

**Ran to an end without a report:** 13 of 44 sessions whose last run the core recorded as `completed` — 29.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**42,989,077 tokens** over 64 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 62 of 64 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 449,714 | 1,691,936 | 3,269,361 | 3,269,361 | 42,989,077 |
| messages per session | 81 | 116 | 164 | 164 | 3,604 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 19 | 43.2% |
| `reviewer` | 17 | 38.6% |
| `atomaton` | 7 | 15.9% |
| `architect` | 1 | 2.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 405 | 9 | 7 | 2.2% |
| `read` | 347 | 4 | 0 | 1.2% |
| `grep` | 112 | 4 | 0 | 3.6% |
| `load_skill` | 80 | 0 | 0 | 0% |
| `fetch` | 70 | 1 | 0 | 1.4% |
| `check_merge_readiness` | 64 | 0 | 0 | 0% |
| `get_job_log` | 47 | 3 | 0 | 6.4% |
| `get_issue_comments` | 42 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 0 | 0 | 0% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `create_pr` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 0 | 0 | 0% |
| `list_workflow_runs` | 17 | 0 | 0 | 0% |
| `update_pr` | 17 | 1 | 0 | 5.9% |
| `edit` | 15 | 2 | 0 | 13.3% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `search_issues` | 11 | 0 | 0 | 0% |
| `get_check_runs` | 10 | 1 | 0 | 10% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_branch` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 6 | 0 | 0 | 0% |
| `get_issue_family` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 250 | 61.7% |
| `edit` | 92 | 22.7% |
| `open` | 43 | 10.6% |
| `verify` | 12 | 3% |
| `search` | 8 | 2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 38 | 47.5% |
| `testing` | 20 | 25% |
| `object-design` | 19 | 23.8% |
| `invariant-shape` | 3 | 3.8% |

## Last 30 days

164 sessions.

**Ran to an end without a report:** 28 of 164 sessions whose last run the core recorded as `completed` — 17.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**83,047,125 tokens** over 191 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 187 of 191 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 289,707 | 886,685 | 2,174,418 | 3,269,361 | 83,047,125 |
| messages per session | 41 | 101 | 164 | 191 | 8,146 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 39% |
| `engineer` | 60 | 36.6% |
| `atomaton` | 34 | 20.7% |
| `architect` | 6 | 3.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,026 | 38 | 16 | 3.7% |
| `read` | 566 | 13 | 1 | 2.3% |
| `grep` | 250 | 8 | 0 | 3.2% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `fetch` | 104 | 6 | 0 | 5.8% |
| `commit_and_push` | 102 | 3 | 0 | 2.9% |
| `create_pr` | 101 | 30 | 0 | 29.7% |
| `load_skill` | 93 | 0 | 0 | 0% |
| `merge_pr` | 54 | 0 | 0 | 0% |
| `request_close_issue` | 53 | 0 | 0 | 0% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_job_log` | 51 | 3 | 0 | 5.9% |
| `get_issue_comments` | 50 | 0 | 0 | 0% |
| `get_workflow_run` | 42 | 0 | 0 | 0% |
| `get_pr` | 39 | 0 | 0 | 0% |
| `get_pr_diff` | 34 | 0 | 0 | 0% |
| `create_sub_issue` | 31 | 2 | 0 | 6.5% |
| `list_workflow_runs` | 27 | 0 | 0 | 0% |
| `launch_sub_agent` | 24 | 5 | 0 | 20.8% |
| `update_pr` | 23 | 2 | 0 | 8.7% |
| `write` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_issue_family` | 6 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 574 | 55.9% |
| `edit` | 228 | 22.2% |
| `open` | 116 | 11.3% |
| `verify` | 59 | 5.8% |
| `search` | 49 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 50.5% |
| `testing` | 21 | 22.6% |
| `object-design` | 20 | 21.5% |
| `invariant-shape` | 3 | 3.2% |
| `pipeline-setup` | 1 | 1.1% |
| `web-search` | 1 | 1.1% |

## Last year

164 sessions.

**Ran to an end without a report:** 28 of 164 sessions whose last run the core recorded as `completed` — 17.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**83,047,125 tokens** over 191 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 187 of 191 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 289,707 | 886,685 | 2,174,418 | 3,269,361 | 83,047,125 |
| messages per session | 41 | 101 | 164 | 191 | 8,146 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 39% |
| `engineer` | 60 | 36.6% |
| `atomaton` | 34 | 20.7% |
| `architect` | 6 | 3.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,026 | 38 | 16 | 3.7% |
| `read` | 566 | 13 | 1 | 2.3% |
| `grep` | 250 | 8 | 0 | 3.2% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `fetch` | 104 | 6 | 0 | 5.8% |
| `commit_and_push` | 102 | 3 | 0 | 2.9% |
| `create_pr` | 101 | 30 | 0 | 29.7% |
| `load_skill` | 93 | 0 | 0 | 0% |
| `merge_pr` | 54 | 0 | 0 | 0% |
| `request_close_issue` | 53 | 0 | 0 | 0% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_job_log` | 51 | 3 | 0 | 5.9% |
| `get_issue_comments` | 50 | 0 | 0 | 0% |
| `get_workflow_run` | 42 | 0 | 0 | 0% |
| `get_pr` | 39 | 0 | 0 | 0% |
| `get_pr_diff` | 34 | 0 | 0 | 0% |
| `create_sub_issue` | 31 | 2 | 0 | 6.5% |
| `list_workflow_runs` | 27 | 0 | 0 | 0% |
| `launch_sub_agent` | 24 | 5 | 0 | 20.8% |
| `update_pr` | 23 | 2 | 0 | 8.7% |
| `write` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_issue_family` | 6 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 574 | 55.9% |
| `edit` | 228 | 22.2% |
| `open` | 116 | 11.3% |
| `verify` | 59 | 5.8% |
| `search` | 49 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 50.5% |
| `testing` | 21 | 22.6% |
| `object-design` | 20 | 21.5% |
| `invariant-shape` | 3 | 3.2% |
| `pipeline-setup` | 1 | 1.1% |
| `web-search` | 1 | 1.1% |

## All time

168 sessions.

**Ran to an end without a report:** 28 of 164 sessions whose last run the core recorded as `completed` — 17.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**83,047,125 tokens** over 191 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 187 of 191 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 289,707 | 886,685 | 2,174,418 | 3,269,361 | 83,047,125 |
| messages per session | 39 | 101 | 164 | 191 | 8,164 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 67 | 39.9% |
| `engineer` | 61 | 36.3% |
| `atomaton` | 34 | 20.2% |
| `architect` | 6 | 3.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,026 | 38 | 16 | 3.7% |
| `read` | 566 | 13 | 1 | 2.3% |
| `grep` | 250 | 8 | 0 | 3.2% |
| `edit` | 135 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `fetch` | 104 | 6 | 0 | 5.8% |
| `commit_and_push` | 102 | 3 | 0 | 2.9% |
| `create_pr` | 101 | 30 | 0 | 29.7% |
| `load_skill` | 93 | 0 | 0 | 0% |
| `merge_pr` | 54 | 0 | 0 | 0% |
| `request_close_issue` | 53 | 0 | 0 | 0% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_job_log` | 51 | 3 | 0 | 5.9% |
| `get_issue_comments` | 50 | 0 | 0 | 0% |
| `get_workflow_run` | 42 | 0 | 0 | 0% |
| `get_pr` | 39 | 0 | 0 | 0% |
| `get_pr_diff` | 34 | 0 | 0 | 0% |
| `create_sub_issue` | 31 | 2 | 0 | 6.5% |
| `list_workflow_runs` | 27 | 0 | 0 | 0% |
| `launch_sub_agent` | 24 | 5 | 0 | 20.8% |
| `update_pr` | 23 | 2 | 0 | 8.7% |
| `write` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_issue_family` | 6 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 574 | 55.9% |
| `edit` | 228 | 22.2% |
| `open` | 116 | 11.3% |
| `verify` | 59 | 5.8% |
| `search` | 49 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 50.5% |
| `testing` | 21 | 22.6% |
| `object-design` | 20 | 21.5% |
| `invariant-shape` | 3 | 3.2% |
| `pipeline-setup` | 1 | 1.1% |
| `web-search` | 1 | 1.1% |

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
| `atomaton-github-mcp/check_merge_readiness` | 41 | 399 | 9.7 | `api graphql` 68, `pr view` 43, `api repos/:repo/actions/runs` 41, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 41, `api repos/:repo/issues/:n/comments` 41, `api repos/:repo/pulls/:n/files` 41, `api repos/:repo/rules/branches/atomaton/issue-186` 31, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 2, `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` 2, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 2, `api repos/:repo/compare/atomaton/issue-186...51334991d4e08b6e71c26d4bcf5c626978b41b7d` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 19 | 340 | 17.9 | `api repos/:repo/issues/:n` 88, `api graphql` 84, `api repos/:repo/issues/:n/comments` 80, `pr list` 19, `api repos/:repo/collaborators/yuma-seno/permission` 12, `api repos/:repo/pulls/:n/files` 12, `run list` 12, `workflow run` 12, `api repos/:repo/actions/runs/:n/jobs` 5, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 4, `api repos/:repo/pulls` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/request_close_issue` | 6 | 259 | 43.2 | `api graphql` 107, `api repos/:repo/issues/:n/comments` 81, `api repos/:repo/issues/:n` 25, `run list` 12, `issue comment` 10, `issue view` 6, `issue close` 5, `api repos/:repo/collaborators/yuma-seno/permission` 4, `workflow run` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1 |
| `atomaton-github-mcp/merge_pr` | 6 | 250 | 41.7 | `api repos/:repo/issues/:n/comments` 66, `api graphql` 64, `api repos/:repo/issues/:n` 48, `api repos/:repo/actions/runs` 6, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 6, `api repos/:repo/pulls` 6, `api repos/:repo/pulls/:n/files` 6, `pr merge` 6, `pr view` 6, `workflow run` 6, `api repos/:repo/rules/branches/atomaton/issue-186` 4, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs/heads/atomaton/issue-195` 1 |
| `atomaton-github-mcp/create_pr` | 7 | 177 | 25.3 | `api graphql` 47, `api repos/:repo/issues/:n/comments` 41, `api repos/:repo/issues/:n` 31, `api repos/:repo/collaborators` 7, `api repos/:repo/issues/comments/:n` 7, `api repos/:repo/pulls/:n/files` 7, `issue comment` 7, `pr create` 7, `run list` 7, `workflow run` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 4, `api repos/:repo/pulls` 4, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 38 | 175 | 4.6 | `api graphql` 137, `issue view` 38 |
| `atomaton-github-mcp/update_pr` | 8 | 120 | 15.0 | `api repos/:repo/issues/:n` 40, `api repos/:repo/issues/:n/comments` 32, `api graphql` 24, `api repos/:repo/collaborators` 8, `pr edit` 8, `pr view` 8 |
| `atomaton-mcp-server/launch_sub_agent` | 4 | 86 | 21.5 | `api graphql` 22, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/issues/:n` 16, `issue comment` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/git/ref/heads/atomaton/issue-186` 4, `workflow run` 4, `workflow view` 3, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-github-mcp/create_sub_issue` | 6 | 74 | 12.3 | `api graphql` 24, `api repos/:repo/issues/:n` 12, `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/collaborators` 6, `issue create` 6, `issue list` 6, `label create` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2 |
| `atomaton-search-mcp/search_issues` | 9 | 57 | 6.3 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 15, `api repos/:repo/issues/:n` 4, `api graphql` 3, `api rate_limit` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_workflow_run` | 23 | 46 | 2.0 | `api repos/:repo/actions/runs/:n` 23, `api repos/:repo/actions/runs/:n/jobs` 23 |
| `atomaton-github-mcp/get_issue` | 9 | 40 | 4.4 | `api graphql` 31, `issue view` 9 |
| `atomaton-github-mcp/get_job_log` | 29 | 29 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 29 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 28 | 14.0 | `api graphql` 10, `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr view` 1 |
| `atomaton-github-mcp/get_pr` | 22 | 22 | 1.0 | `pr view` 22 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_diff` | 13 | 13 | 1.0 | `api repos/:repo/pulls/:n` 13 |
| `atomaton-github-mcp/list_workflow_runs` | 11 | 11 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/actions/runs` 5 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_branch` | 6 | 6 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 4, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/get_check_runs` | 5 | 5 | 1.0 | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-186/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 4 | 4 | 1.0 | `pr view` 4 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 352 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 259 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 72 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 42 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 98 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 30 |
| Atomaton Patrol | `api graphql` | 27 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Manual Comment** | (all) | 36 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 8 |
| Atomaton Manual Comment | `run list` | 8 |
| Atomaton Manual Comment | `api graphql` | 6 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 6 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 2 |
| **Atomaton Validate PR** | (all) | 16 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 2 |
| Atomaton Validate PR | `pr view` | 2 |
| Atomaton Validate PR | `workflow run` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 152 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 09:00 | 21 | 1759 | 387 | Atomaton Patrol: 210, Atomaton Manual Comment: 194, Atomaton Validate PR: 141, Atomaton Check: 55, Atomaton Runner: 1157, Atomaton New Release: 2 |
| 2026-12-31 10:00 | 39 | 3438 | 715 | Atomaton Runner: 2685, Atomaton Patrol: 330, Atomaton Validate PR: 251, Atomaton Check: 170, Atomaton New Release: 2 |
| 2026-12-31 11:00 | 25 | 2069 | 468 | Atomaton Patrol: 323, Atomaton Validate PR: 140, Atomaton Check: 91, Atomaton Runner: 1459, Atomaton New Release: 2, Atomaton Sub-Issue Closed: 51, Atomaton Manual Comment: 3 |
| 2026-12-31 12:00 | 20 | 1810 | 392 | Atomaton Patrol: 240, Atomaton Validate PR: 87, Atomaton Runner: 1383, Atomaton Check: 98, Atomaton New Release: 2 |
| 2026-12-31 13:00 | 3 | 185 | 58 | Atomaton Patrol: 183, Atomaton New Release: 2 |
| 2026-12-31 14:00 | 5 | 70 | 12 | Atomaton Manual Comment: 36, Atomaton Patrol: 18, Atomaton Validate PR: 16 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 09:00 | 4738 / 5000 | 4811 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 10:00 | 4565 / 5000 | 4728 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 11:00 | 4422 / 5000 | 4668 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 12:00 | 4700 / 5000 | 4817 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 13:00 | 4764 / 5000 | 4848 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 14:00 | 4970 / 5000 | 4963 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52963574500#1** |  |  | 18 | 0 |  |  |
| 52963574500 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52963574500 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` | 1 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52963574500 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52962234758#1** |  |  | 184 | 36 | -280 | -170 |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 53 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 35 |  |  |  |
| 52962234758 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 52962234758 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` | 3 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` | 1 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52962234758 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52962234758 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52964141384#1** |  |  | 7 | 1 |  |  |
| 52964141384 | Atomaton Validate PR / validate | `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` | 2 |  |  |  |
| 52964141384 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52964141384 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52964141384 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52964141384 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52964141384 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52963673542#1** |  |  | 137 | 41 | 20 | 10 |
| 52963673542 | Atomaton Runner / run | `api graphql` | 26 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52963673542 | Atomaton Runner / run | `run list` | 13 |  |  |  |
| 52963673542 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` | 5 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` | 3 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52963673542 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52963673542 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52963673542 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52964352614#1** |  |  | 45 | 10 |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` | 2 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52964352614 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52964456554#1** |  |  | 175 | 32 | 25 | 26 |
| 52964456554 | Atomaton Runner / run | `api graphql` | 37 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 36 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 31 |  |  |  |
| 52964456554 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52964456554 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/commits/04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e/check-runs` | 7 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...04bf5ab2cb10aeb6eed169aaecb9b00e07c7ce4e` | 4 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-195` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 52964456554 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52965603774#1** |  |  | 88 | 20 | 80 | 6 |
| 52965603774 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52965603774 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 29 |  |  |  |
| 52965603774 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52965603774 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52965603774 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 19 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api graphql` | 6 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52965603774 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52965603774 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52964767547#1** |  |  | 159 | 18 | 63 | 33 |
| 52964767547 | Atomaton Runner / run | `api graphql` | 61 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 43 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 20 |  |  |  |
| 52964767547 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` | 2 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52964767547 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-186` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52964767547 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52966020228#1** |  |  | 62 | 16 |  |  |
| 52966020228 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52966020228 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52966020228 | Atomaton Check / signal-validation | `api repos/:repo/commits/ba18b2c7014ea6fa24d420246484bd15a7015fee/check-runs` | 1 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `api graphql` | 19 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `api repos/:repo/issues/:n/comments` | 17 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `api repos/:repo/issues/:n` | 12 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `issue edit` | 2 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `label create` | 2 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `run list` | 2 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `workflow run` | 2 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |  |  |  |
| 52966020228 | Atomaton Check / launch-gate | `issue comment` | 1 |  |  |  |
| **52965637268#1** |  |  | 142 | 30 | 21 | 21 |
| 52965637268 | Atomaton Runner / run | `api graphql` | 43 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 27 |  |  |  |
| 52965637268 | Atomaton Runner / run | `run list` | 20 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52965637268 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `issue create` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `issue list` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| 52965637268 | Atomaton Runner / run | `workflow view` | 1 |  |  |  |
| **52966916001#1** |  |  | 125 | 26 | 33 | 35 |
| 52966916001 | Atomaton Runner / run | `api graphql` | 50 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 20 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |  |  |
| 52966916001 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52966916001 | Atomaton Runner / run | `pr view` | 4 |  |  |  |
| 52966916001 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52966916001 | Atomaton Runner / run | `label create` | 2 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-196` | 1 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52966916001 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52966916001 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52966950421#1** |  |  | 107 | 26 | 38 | 33 |
| 52966950421 | Atomaton Runner / run | `api graphql` | 38 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 21 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |  |  |
| 52966950421 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52966950421 | Atomaton Runner / run | `label create` | 2 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-201` | 1 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52966950421 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52966950421 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52969640432#1** |  |  | 103 | 29 | 38 | 8 |
| 52969640432 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52969640432 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 15 |  |  |  |
| 52969640432 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52969640432 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52969640432 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api graphql` | 18 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52969640432 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52969640432 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52969640432 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52970579589#1** |  |  | 2 | 0 |  |  |
| 52970579589 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52970579589 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52973800931#1** |  |  | 80 | 29 | 5 | 8 |
| 52973800931 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52973800931 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52973800931 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52973800931 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52973800931 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api graphql` | 18 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52973800931 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52973800931 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52977995239#1** |  |  | 18 | 5 |  |  |
| 52977995239 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 4 |  |  |  |
| 52977995239 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 52977995239 | Atomaton Manual Comment / parse | `api graphql` | 3 |  |  |  |
| 52977995239 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52977995239 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52977995239 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **52978271547#1** |  |  | 18 | 0 | 4 | 5 |
| 52978271547 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52978271547 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52978271547 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52978271547 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52978271547 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52978271547 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52978271547 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52978367165#1** |  |  | 18 | 5 |  |  |
| 52978367165 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 4 |  |  |  |
| 52978367165 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 52978367165 | Atomaton Manual Comment / parse | `api graphql` | 3 |  |  |  |
| 52978367165 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52978367165 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52978367165 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **52978925699#1** |  |  | 8 | 1 |  |  |
| 52978925699 | Atomaton Validate PR / validate | `api repos/:repo/commits/1ae079003ea226d6540064f7ed96fcd98d4c301e/check-runs` | 2 |  |  |  |
| 52978925699 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52978925699 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52978925699 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52978925699 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52978925699 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52978925699 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52979095256#1** |  |  | 8 | 1 |  |  |
| 52979095256 | Atomaton Validate PR / validate | `api repos/:repo/commits/e085c22f499b148eebca1e36b6023eb2cc705ddb/check-runs` | 2 |  |  |  |
| 52979095256 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52979095256 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52979095256 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52979095256 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52979095256 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52979095256 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
