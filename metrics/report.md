# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 94 | 0% | 73 | 596 | 7 | 10.5 |
| Last 30 days | 339 | 0% | 33 | 1,414 | 6 | 7.1 |
| Last year | 339 | 0% | 33 | 1,414 | 6 | 7.1 |
| All time | 339 | 0% | 33 | 1,414 | 6 | 7.1 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 339 |

## Last 7 days

36 sessions.

**Ran to an end without a report:** 10 of 36 sessions whose last run the core recorded as `completed` — 27.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**34,892,059 tokens** over 56 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 54 of 56 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 437,599 | 1,691,936 | 2,174,418 | 2,174,418 | 34,892,059 |
| messages per session | 81 | 143 | 164 | 164 | 2,974 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 14 | 38.9% |
| `reviewer` | 14 | 38.9% |
| `atomaton` | 7 | 19.4% |
| `architect` | 1 | 2.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 323 | 8 | 7 | 2.5% |
| `read` | 289 | 2 | 0 | 0.7% |
| `grep` | 97 | 4 | 0 | 4.1% |
| `load_skill` | 65 | 0 | 0 | 0% |
| `fetch` | 63 | 1 | 0 | 1.6% |
| `check_merge_readiness` | 55 | 0 | 0 | 0% |
| `get_job_log` | 35 | 1 | 0 | 2.9% |
| `commit_and_push` | 33 | 0 | 0 | 0% |
| `get_issue_comments` | 33 | 0 | 0 | 0% |
| `get_workflow_run` | 24 | 0 | 0 | 0% |
| `create_pr` | 17 | 0 | 0 | 0% |
| `get_pr` | 17 | 0 | 0 | 0% |
| `edit` | 14 | 2 | 0 | 14.3% |
| `get_pr_diff` | 14 | 0 | 0 | 0% |
| `update_pr` | 14 | 1 | 0 | 7.1% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_issue` | 11 | 0 | 0 | 0% |
| `list_workflow_runs` | 11 | 0 | 0 | 0% |
| `search_issues` | 11 | 0 | 0 | 0% |
| `get_check_runs` | 10 | 1 | 0 | 10% |
| `merge_pr` | 9 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `request_close_issue` | 7 | 0 | 0 | 0% |
| `get_branch` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `get_issue_family` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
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
| `other` | 190 | 58.8% |
| `edit` | 77 | 23.8% |
| `open` | 39 | 12.1% |
| `verify` | 9 | 2.8% |
| `search` | 8 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 30 | 46.2% |
| `object-design` | 16 | 24.6% |
| `testing` | 16 | 24.6% |
| `invariant-shape` | 3 | 4.6% |

## Last 30 days

156 sessions.

**Ran to an end without a report:** 25 of 156 sessions whose last run the core recorded as `completed` — 16%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**74,950,107 tokens** over 183 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 179 of 183 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 280,202 | 882,457 | 2,018,215 | 2,174,418 | 74,950,107 |
| messages per session | 37 | 101 | 164 | 191 | 7,516 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 61 | 39.1% |
| `engineer` | 55 | 35.3% |
| `atomaton` | 34 | 21.8% |
| `architect` | 6 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 944 | 37 | 16 | 3.9% |
| `read` | 508 | 11 | 1 | 2.2% |
| `grep` | 235 | 8 | 0 | 3.4% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 116 | 0 | 0 | 0% |
| `create_pr` | 98 | 30 | 0 | 30.6% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 95 | 3 | 0 | 3.2% |
| `load_skill` | 78 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 0 | 0 | 0% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 41 | 0 | 0 | 0% |
| `get_job_log` | 39 | 1 | 0 | 2.6% |
| `get_workflow_run` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 30 | 0 | 0 | 0% |
| `get_pr` | 29 | 0 | 0 | 0% |
| `launch_sub_agent` | 23 | 5 | 0 | 21.7% |
| `list` | 21 | 0 | 0 | 0% |
| `list_workflow_runs` | 21 | 0 | 0 | 0% |
| `update_pr` | 20 | 2 | 0 | 10% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `get_check_runs` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `get_issue_family` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 514 | 54.4% |
| `edit` | 213 | 22.6% |
| `open` | 112 | 11.9% |
| `verify` | 56 | 5.9% |
| `search` | 49 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 39 | 50% |
| `object-design` | 17 | 21.8% |
| `testing` | 17 | 21.8% |
| `invariant-shape` | 3 | 3.8% |
| `pipeline-setup` | 1 | 1.3% |
| `web-search` | 1 | 1.3% |

## Last year

156 sessions.

**Ran to an end without a report:** 25 of 156 sessions whose last run the core recorded as `completed` — 16%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**74,950,107 tokens** over 183 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 179 of 183 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 280,202 | 882,457 | 2,018,215 | 2,174,418 | 74,950,107 |
| messages per session | 37 | 101 | 164 | 191 | 7,516 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 61 | 39.1% |
| `engineer` | 55 | 35.3% |
| `atomaton` | 34 | 21.8% |
| `architect` | 6 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 944 | 37 | 16 | 3.9% |
| `read` | 508 | 11 | 1 | 2.2% |
| `grep` | 235 | 8 | 0 | 3.4% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 116 | 0 | 0 | 0% |
| `create_pr` | 98 | 30 | 0 | 30.6% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 95 | 3 | 0 | 3.2% |
| `load_skill` | 78 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 0 | 0 | 0% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 41 | 0 | 0 | 0% |
| `get_job_log` | 39 | 1 | 0 | 2.6% |
| `get_workflow_run` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 30 | 0 | 0 | 0% |
| `get_pr` | 29 | 0 | 0 | 0% |
| `launch_sub_agent` | 23 | 5 | 0 | 21.7% |
| `list` | 21 | 0 | 0 | 0% |
| `list_workflow_runs` | 21 | 0 | 0 | 0% |
| `update_pr` | 20 | 2 | 0 | 10% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `get_check_runs` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `get_issue_family` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 514 | 54.4% |
| `edit` | 213 | 22.6% |
| `open` | 112 | 11.9% |
| `verify` | 56 | 5.9% |
| `search` | 49 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 39 | 50% |
| `object-design` | 17 | 21.8% |
| `testing` | 17 | 21.8% |
| `invariant-shape` | 3 | 3.8% |
| `pipeline-setup` | 1 | 1.3% |
| `web-search` | 1 | 1.3% |

## All time

160 sessions.

**Ran to an end without a report:** 25 of 156 sessions whose last run the core recorded as `completed` — 16%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**74,950,107 tokens** over 183 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 179 of 183 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 280,202 | 882,457 | 2,018,215 | 2,174,418 | 74,950,107 |
| messages per session | 36 | 101 | 164 | 191 | 7,534 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 40% |
| `engineer` | 56 | 35% |
| `atomaton` | 34 | 21.3% |
| `architect` | 6 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 944 | 37 | 16 | 3.9% |
| `read` | 508 | 11 | 1 | 2.2% |
| `grep` | 235 | 8 | 0 | 3.4% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 116 | 0 | 0 | 0% |
| `create_pr` | 98 | 30 | 0 | 30.6% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 95 | 3 | 0 | 3.2% |
| `load_skill` | 78 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 0 | 0 | 0% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 41 | 0 | 0 | 0% |
| `get_job_log` | 39 | 1 | 0 | 2.6% |
| `get_workflow_run` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 30 | 0 | 0 | 0% |
| `get_pr` | 29 | 0 | 0 | 0% |
| `launch_sub_agent` | 23 | 5 | 0 | 21.7% |
| `list` | 21 | 0 | 0 | 0% |
| `list_workflow_runs` | 21 | 0 | 0 | 0% |
| `update_pr` | 20 | 2 | 0 | 10% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `get_check_runs` | 16 | 1 | 0 | 6.3% |
| `search_issues` | 14 | 0 | 0 | 0% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 1 | 0 | 16.7% |
| `search_code` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `get_issue_family` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `publish_draft` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 514 | 54.4% |
| `edit` | 213 | 22.6% |
| `open` | 112 | 11.9% |
| `verify` | 56 | 5.9% |
| `search` | 49 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 39 | 50% |
| `object-design` | 17 | 21.8% |
| `testing` | 17 | 21.8% |
| `invariant-shape` | 3 | 3.8% |
| `pipeline-setup` | 1 | 1.3% |
| `web-search` | 1 | 1.3% |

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
| `atomaton-github-mcp/check_merge_readiness` | 35 | 339 | 9.7 | `api graphql` 56, `pr view` 37, `api repos/:repo/actions/runs` 35, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 35, `api repos/:repo/issues/:n/comments` 35, `api repos/:repo/pulls/:n/files` 35, `api repos/:repo/rules/branches/atomaton/issue-186` 25, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 15 | 247 | 16.5 | `api repos/:repo/issues/:n` 62, `api graphql` 61, `api repos/:repo/issues/:n/comments` 57, `pr list` 15, `api repos/:repo/pulls/:n/files` 9, `run list` 9, `workflow run` 9, `api repos/:repo/collaborators/yuma-seno/permission` 8, `api repos/:repo/actions/runs/:n/jobs` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 3, `api repos/:repo/pulls` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 5 | 200 | 40.0 | `api repos/:repo/issues/:n/comments` 53, `api graphql` 50, `api repos/:repo/issues/:n` 37, `api repos/:repo/actions/runs` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 5, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/pulls` 5, `api repos/:repo/pulls/:n/files` 5, `pr merge` 5, `pr view` 5, `workflow run` 5, `api repos/:repo/rules/branches/atomaton/issue-186` 3, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1 |
| `atomaton-github-mcp/request_close_issue` | 5 | 195 | 39.0 | `api graphql` 77, `api repos/:repo/issues/:n/comments` 64, `api repos/:repo/issues/:n` 19, `issue comment` 8, `run list` 8, `issue view` 5, `issue close` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `workflow run` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1 |
| `atomaton-github-mcp/create_pr` | 6 | 142 | 23.7 | `api graphql` 36, `api repos/:repo/issues/:n/comments` 33, `api repos/:repo/issues/:n` 24, `api repos/:repo/collaborators` 6, `api repos/:repo/issues/comments/:n` 6, `api repos/:repo/pulls/:n/files` 6, `issue comment` 6, `pr create` 6, `run list` 6, `workflow run` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 3, `api repos/:repo/pulls` 3, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 31 | 140 | 4.5 | `api graphql` 109, `issue view` 31 |
| `atomaton-github-mcp/update_pr` | 6 | 90 | 15.0 | `api repos/:repo/issues/:n` 30, `api repos/:repo/issues/:n/comments` 24, `api graphql` 18, `api repos/:repo/collaborators` 6, `pr edit` 6, `pr view` 6 |
| `atomaton-mcp-server/launch_sub_agent` | 3 | 66 | 22.0 | `api graphql` 17, `api repos/:repo/issues/:n/comments` 14, `api repos/:repo/issues/:n` 12, `issue comment` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/ref/heads/atomaton/issue-186` 3, `workflow run` 3, `workflow view` 2, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-github-mcp/create_sub_issue` | 5 | 61 | 12.2 | `api graphql` 20, `api repos/:repo/issues/:n` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/collaborators` 5, `issue create` 5, `issue list` 5, `label create` 5, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-search-mcp/search_issues` | 9 | 57 | 6.3 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 15, `api repos/:repo/issues/:n` 4, `api graphql` 3, `api rate_limit` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_workflow_run` | 15 | 30 | 2.0 | `api repos/:repo/actions/runs/:n` 15, `api repos/:repo/actions/runs/:n/jobs` 15 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 28 | 14.0 | `api graphql` 10, `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr view` 1 |
| `atomaton-github-mcp/get_issue` | 6 | 25 | 4.2 | `api graphql` 19, `issue view` 6 |
| `atomaton-github-mcp/get_job_log` | 21 | 21 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 21 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 14 | 14 | 1.0 | `pr view` 14 |
| `atomaton-github-mcp/get_pr_diff` | 10 | 10 | 1.0 | `api repos/:repo/pulls/:n` 10 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-github-mcp/list_workflow_runs` | 7 | 7 | 1.0 | `api repos/:repo/actions/runs` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_branch` | 5 | 5 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 3, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/get_check_runs` | 5 | 5 | 1.0 | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-186/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 4 | 4 | 1.0 | `pr view` 4 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 310 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 186 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 61 | 0 | 0.0 |  |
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
| **Atomaton Runner** | (all) | 2193 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 507 |
| Atomaton Runner | `api graphql` | 497 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 345 |
| Atomaton Runner | `run list` | 168 |
| Atomaton Runner | `pr view` | 101 |
| Atomaton Runner | `api repos/:repo/rules/branches/atomaton/issue-186` | 60 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 43 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 42 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 41 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 36 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 30 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 29 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 29 |
| Atomaton Runner | `api rate_limit` | 26 |
| Atomaton Runner | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 18 |
| Atomaton Runner | `api repos/:repo/collaborators` | 17 |
| Atomaton Runner | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 16 |
| Atomaton Runner | `pr list` | 16 |
| Atomaton Runner | `workflow run` | 15 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 14 |
| Atomaton Runner | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 12 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` | 12 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 12 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 12 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 11 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` | 10 |
| Atomaton Runner | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 8 |
| Atomaton Runner | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 7 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` | 7 |
| Atomaton Runner | `issue comment` | 6 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` | 5 |
| Atomaton Runner | `api repos/:repo/pulls` | 5 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` | 4 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 4 |
| Atomaton Runner | `issue view` | 4 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 3 |
| Atomaton Runner | `pr edit` | 3 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-186` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` | 2 |
| Atomaton Runner | `issue close` | 2 |
| Atomaton Runner | `pr merge` | 2 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-193` | 1 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/issue-186/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-193` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-194` | 1 |
| Atomaton Runner | `api repos/:repo/issues` | 1 |
| Atomaton Runner | `issue edit` | 1 |
| Atomaton Runner | `workflow view` | 1 |
| **Atomaton Patrol** | (all) | 234 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 78 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 61 |
| Atomaton Patrol | `api graphql` | 39 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 12 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 9 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| **Atomaton Validate PR** | (all) | 187 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 38 |
| Atomaton Validate PR | `api graphql` | 20 |
| Atomaton Validate PR | `run list` | 20 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 16 |
| Atomaton Validate PR | `pr view` | 15 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 10 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 10 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 10 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `issue comment` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 2 |
| **Atomaton Check** | (all) | 125 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 30 |
| Atomaton Check | `api repos/:repo/issues/:n` | 27 |
| Atomaton Check | `api graphql` | 25 |
| Atomaton Check | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |
| Atomaton Check | `run list` | 6 |
| Atomaton Check | `workflow run` | 6 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 5 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 5 |
| Atomaton Check | `pr view` | 5 |
| Atomaton Check | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b7b010006acc58d2c876164b59b435a84d95664d/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Check | `issue comment` | 1 |
| Atomaton Check | `issue edit` | 1 |
| Atomaton Check | `label create` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 2741 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 06:00 | 10 | 212 | 27 | Atomaton Patrol: 112, Atomaton Validate PR: 57, Atomaton PR Closed: 13, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton Update: 19, Atomaton New Release: 4 |
| 2026-12-31 07:00 | 4 | 201 | 53 | Atomaton Patrol: 96, Atomaton New Release: 2, Atomaton Manual Comment: 103 |
| 2026-12-31 08:00 | 4 | 236 | 57 | Atomaton Patrol: 98, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-31 09:00 | 21 | 1759 | 387 | Atomaton Patrol: 210, Atomaton Manual Comment: 194, Atomaton Validate PR: 141, Atomaton Check: 55, Atomaton Runner: 1157, Atomaton New Release: 2 |
| 2026-12-31 10:00 | 39 | 3438 | 715 | Atomaton Runner: 2685, Atomaton Patrol: 330, Atomaton Validate PR: 251, Atomaton Check: 170, Atomaton New Release: 2 |
| 2026-12-31 11:00 | 13 | 1185 | 245 | Atomaton Patrol: 234, Atomaton Validate PR: 60, Atomaton Check: 55, Atomaton Runner: 834, Atomaton New Release: 2 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 06:00 | 4927 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4972 / 5000 | 4914 / 5000 |
| 2026-12-31 07:00 | 4923 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4957 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4738 / 5000 | 4811 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 10:00 | 4565 / 5000 | 4728 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 11:00 | 4422 / 5000 | 4668 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52951009170#1** |  |  | 18 | 0 |  |  |
| 52951009170 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52951009170 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52951009170 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52949410573#1** |  |  | 184 | 36 | 83 | 53 |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 56 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 35 |  |  |  |
| 52949410573 | Atomaton Runner / run | `run list` | 13 |  |  |  |
| 52949410573 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 3 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 1 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52949410573 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52949410573 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52951088545#1** |  |  | 45 | 10 |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 2 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52951088545 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52951230770#1** |  |  | 176 | 32 | 42 | 26 |
| 52951230770 | Atomaton Runner / run | `api graphql` | 37 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 37 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 31 |  |  |  |
| 52951230770 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52951230770 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 7 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` | 4 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-194` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 52951230770 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52951089639#1** |  |  | 189 | 41 | 64 | 43 |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 43 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 26 |  |  |  |
| 52951089639 | Atomaton Runner / run | `pr view` | 12 |  |  |  |
| 52951089639 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 8 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 6 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` | 5 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 3 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/issues` | 1 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52951089639 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52951089639 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52951089639 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52951939598#1** |  |  | 23 | 6 |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 2 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52951939598 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| **52951572560#1** |  |  | 127 | 19 | 48 | 37 |
| 52951572560 | Atomaton Runner / run | `api graphql` | 44 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 33 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |  |  |
| 52951572560 | Atomaton Runner / run | `run list` | 8 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` | 2 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52951572560 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-186` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52951572560 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52952950295#1** |  |  | 196 | 66 | 105 | 15 |
| 52952950295 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / prune-rescue | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 49 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 61 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api graphql` | 30 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 12 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 8 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 52952950295 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52953303755#1** |  |  | 8 | 1 |  |  |
| 52953303755 | Atomaton Validate PR / validate | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 2 |  |  |  |
| 52953303755 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52953303755 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52953303755 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52953303755 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52953303755 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52953303755 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52953426401#1** |  |  | 18 | 0 |  |  |
| 52953426401 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52953426401 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 1 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52953426401 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52951773341#1** |  |  | 198 | 34 | 103 | 45 |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 60 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api graphql` | 39 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 39 |  |  |  |
| 52951773341 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 52951773341 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 3 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52951773341 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52951773341 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52953922545#1** |  |  | 2 | 0 |  |  |
| 52953922545 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52953922545 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52954035403#1** |  |  | 7 | 1 |  |  |
| 52954035403 | Atomaton Validate PR / validate | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 2 |  |  |  |
| 52954035403 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52954035403 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52954035403 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52954035403 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52954035403 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52953518746#1** |  |  | 151 | 41 | 20 | 12 |
| 52953518746 | Atomaton Runner / run | `api graphql` | 28 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 27 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52953518746 | Atomaton Runner / run | `run list` | 13 |  |  |  |
| 52953518746 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 6 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 6 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 5 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` | 4 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52953518746 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52953518746 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52953518746 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52954374849#1** |  |  | 45 | 10 |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 2 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52954374849 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52954493304#1** |  |  | 176 | 32 | 33 | 20 |
| 52954493304 | Atomaton Runner / run | `api graphql` | 37 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 36 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 31 |  |  |  |
| 52954493304 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52954493304 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 7 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` | 4 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-193` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-193` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 52954493304 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52954801403#1** |  |  | 161 | 19 | -549 | -304 |
| 52954801403 | Atomaton Runner / run | `api graphql` | 61 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 41 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 21 |  |  |  |
| 52954801403 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` | 2 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52954801403 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-186` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/commits/atomaton/issue-186/check-runs` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `pr view` | 1 |  |  |  |
| 52954801403 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52955501296#1** |  |  | 37 | 9 |  |  |
| 52955501296 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52955501296 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52955501296 | Atomaton Check / signal-validation | `api repos/:repo/commits/b7b010006acc58d2c876164b59b435a84d95664d/check-runs` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `api graphql` | 10 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `api repos/:repo/issues/:n` | 7 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `issue comment` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `issue edit` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `label create` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `run list` | 1 |  |  |  |
| 52955501296 | Atomaton Check / launch-gate | `workflow run` | 1 |  |  |  |
| **52955176382#1** |  |  | 148 | 32 | 18 | 20 |
| 52955176382 | Atomaton Runner / run | `api graphql` | 43 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 33 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 20 |  |  |  |
| 52955176382 | Atomaton Runner / run | `run list` | 20 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52955176382 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 1 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |  |  |  |
| 52955176382 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 52955176382 | Atomaton Runner / run | `issue edit` | 1 |  |  |  |
| 52955176382 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52955176382 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| 52955176382 | Atomaton Runner / run | `workflow view` | 1 |  |  |  |
| **52957023099#1** |  |  | 38 | 0 | 33 | 1 |
| 52957023099 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 29 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52957023099 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
