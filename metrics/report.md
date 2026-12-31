# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 86 | 0% | 76 | 596 | 7 | 10.5 |
| Last 30 days | 331 | 0% | 33 | 1,414 | 6 | 7.0 |
| Last year | 331 | 0% | 33 | 1,414 | 6 | 7.0 |
| All time | 331 | 0% | 33 | 1,414 | 6 | 7.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 331 |

## Last 7 days

34 sessions.

**Ran to an end without a report:** 7 of 34 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**32,259,161 tokens** over 53 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.2% of that prompt was served from cache**, over the 51 of 53 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 435,442 | 1,512,701 | 2,174,418 | 2,174,418 | 32,259,161 |
| messages per session | 81 | 143 | 164 | 164 | 2,778 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 13 | 38.2% |
| `reviewer` | 13 | 38.2% |
| `atomaton` | 7 | 20.6% |
| `architect` | 1 | 2.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 295 | 8 | 7 | 2.7% |
| `read` | 277 | 2 | 0 | 0.7% |
| `grep` | 93 | 4 | 0 | 4.3% |
| `fetch` | 63 | 1 | 0 | 1.6% |
| `load_skill` | 60 | 0 | 0 | 0% |
| `check_merge_readiness` | 50 | 0 | 0 | 0% |
| `commit_and_push` | 32 | 0 | 0 | 0% |
| `get_job_log` | 32 | 1 | 0 | 3.1% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_workflow_run` | 20 | 0 | 0 | 0% |
| `create_pr` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `edit` | 14 | 2 | 0 | 14.3% |
| `update_pr` | 14 | 1 | 0 | 7.1% |
| `get_pr_diff` | 13 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_issue` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `request_close_issue` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_issue_family` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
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
| `other` | 165 | 55.9% |
| `edit` | 74 | 25.1% |
| `open` | 39 | 13.2% |
| `verify` | 9 | 3.1% |
| `search` | 8 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 46.7% |
| `object-design` | 15 | 25% |
| `testing` | 15 | 25% |
| `invariant-shape` | 2 | 3.3% |

## Last 30 days

154 sessions.

**Ran to an end without a report:** 22 of 154 sessions whose last run the core recorded as `completed` — 14.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**72,317,209 tokens** over 180 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 176 of 180 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 275,167 | 882,457 | 2,018,215 | 2,174,418 | 72,317,209 |
| messages per session | 36 | 97 | 164 | 191 | 7,320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 60 | 39% |
| `engineer` | 54 | 35.1% |
| `atomaton` | 34 | 22.1% |
| `architect` | 6 | 3.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 916 | 37 | 16 | 4% |
| `read` | 496 | 11 | 1 | 2.2% |
| `grep` | 231 | 8 | 0 | 3.5% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 111 | 0 | 0 | 0% |
| `create_pr` | 97 | 30 | 0 | 30.9% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 94 | 3 | 0 | 3.2% |
| `load_skill` | 73 | 0 | 0 | 0% |
| `merge_pr` | 52 | 0 | 0 | 0% |
| `request_close_issue` | 51 | 0 | 0 | 0% |
| `get_issue` | 48 | 0 | 0 | 0% |
| `get_issue_comments` | 38 | 0 | 0 | 0% |
| `get_job_log` | 36 | 1 | 0 | 2.8% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 29 | 0 | 0 | 0% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `list` | 21 | 0 | 0 | 0% |
| `list_workflow_runs` | 20 | 0 | 0 | 0% |
| `update_pr` | 20 | 2 | 0 | 10% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 15 | 0 | 0 | 0% |
| `get_check_runs` | 14 | 1 | 0 | 7.1% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 13 | 0 | 0 | 0% |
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
| `other` | 489 | 53.4% |
| `edit` | 210 | 22.9% |
| `open` | 112 | 12.2% |
| `verify` | 56 | 6.1% |
| `search` | 49 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 37 | 50.7% |
| `object-design` | 16 | 21.9% |
| `testing` | 16 | 21.9% |
| `invariant-shape` | 2 | 2.7% |
| `pipeline-setup` | 1 | 1.4% |
| `web-search` | 1 | 1.4% |

## Last year

154 sessions.

**Ran to an end without a report:** 22 of 154 sessions whose last run the core recorded as `completed` — 14.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**72,317,209 tokens** over 180 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 176 of 180 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 275,167 | 882,457 | 2,018,215 | 2,174,418 | 72,317,209 |
| messages per session | 36 | 97 | 164 | 191 | 7,320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 60 | 39% |
| `engineer` | 54 | 35.1% |
| `atomaton` | 34 | 22.1% |
| `architect` | 6 | 3.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 916 | 37 | 16 | 4% |
| `read` | 496 | 11 | 1 | 2.2% |
| `grep` | 231 | 8 | 0 | 3.5% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 111 | 0 | 0 | 0% |
| `create_pr` | 97 | 30 | 0 | 30.9% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 94 | 3 | 0 | 3.2% |
| `load_skill` | 73 | 0 | 0 | 0% |
| `merge_pr` | 52 | 0 | 0 | 0% |
| `request_close_issue` | 51 | 0 | 0 | 0% |
| `get_issue` | 48 | 0 | 0 | 0% |
| `get_issue_comments` | 38 | 0 | 0 | 0% |
| `get_job_log` | 36 | 1 | 0 | 2.8% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 29 | 0 | 0 | 0% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `list` | 21 | 0 | 0 | 0% |
| `list_workflow_runs` | 20 | 0 | 0 | 0% |
| `update_pr` | 20 | 2 | 0 | 10% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 15 | 0 | 0 | 0% |
| `get_check_runs` | 14 | 1 | 0 | 7.1% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 13 | 0 | 0 | 0% |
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
| `other` | 489 | 53.4% |
| `edit` | 210 | 22.9% |
| `open` | 112 | 12.2% |
| `verify` | 56 | 6.1% |
| `search` | 49 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 37 | 50.7% |
| `object-design` | 16 | 21.9% |
| `testing` | 16 | 21.9% |
| `invariant-shape` | 2 | 2.7% |
| `pipeline-setup` | 1 | 1.4% |
| `web-search` | 1 | 1.4% |

## All time

158 sessions.

**Ran to an end without a report:** 22 of 154 sessions whose last run the core recorded as `completed` — 14.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**72,317,209 tokens** over 180 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.3% of that prompt was served from cache**, over the 176 of 180 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 275,167 | 882,457 | 2,018,215 | 2,174,418 | 72,317,209 |
| messages per session | 35 | 97 | 164 | 191 | 7,338 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 63 | 39.9% |
| `engineer` | 55 | 34.8% |
| `atomaton` | 34 | 21.5% |
| `architect` | 6 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 916 | 37 | 16 | 4% |
| `read` | 496 | 11 | 1 | 2.2% |
| `grep` | 231 | 8 | 0 | 3.5% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 111 | 0 | 0 | 0% |
| `create_pr` | 97 | 30 | 0 | 30.9% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `commit_and_push` | 94 | 3 | 0 | 3.2% |
| `load_skill` | 73 | 0 | 0 | 0% |
| `merge_pr` | 52 | 0 | 0 | 0% |
| `request_close_issue` | 51 | 0 | 0 | 0% |
| `get_issue` | 48 | 0 | 0 | 0% |
| `get_issue_comments` | 38 | 0 | 0 | 0% |
| `get_job_log` | 36 | 1 | 0 | 2.8% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `get_pr_diff` | 29 | 0 | 0 | 0% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `launch_sub_agent` | 22 | 5 | 0 | 22.7% |
| `list` | 21 | 0 | 0 | 0% |
| `list_workflow_runs` | 20 | 0 | 0 | 0% |
| `update_pr` | 20 | 2 | 0 | 10% |
| `write` | 20 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 4 | 0 | 21.1% |
| `get_branch` | 15 | 0 | 0 | 0% |
| `get_check_runs` | 14 | 1 | 0 | 7.1% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `search_issues` | 13 | 0 | 0 | 0% |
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
| `other` | 489 | 53.4% |
| `edit` | 210 | 22.9% |
| `open` | 112 | 12.2% |
| `verify` | 56 | 6.1% |
| `search` | 49 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 37 | 50.7% |
| `object-design` | 16 | 21.9% |
| `testing` | 16 | 21.9% |
| `invariant-shape` | 2 | 2.7% |
| `pipeline-setup` | 1 | 1.4% |
| `web-search` | 1 | 1.4% |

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
| `atomaton-github-mcp/check_merge_readiness` | 32 | 309 | 9.7 | `api graphql` 50, `pr view` 34, `api repos/:repo/actions/runs` 32, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 32, `api repos/:repo/issues/:n/comments` 32, `api repos/:repo/pulls/:n/files` 32, `api repos/:repo/rules/branches/atomaton/issue-186` 22, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 14 | 221 | 15.8 | `api graphql` 55, `api repos/:repo/issues/:n` 54, `api repos/:repo/issues/:n/comments` 50, `pr list` 14, `api repos/:repo/collaborators/yuma-seno/permission` 8, `api repos/:repo/pulls/:n/files` 8, `run list` 8, `workflow run` 8, `api repos/:repo/actions/runs/:n/jobs` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 3, `api repos/:repo/pulls` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 4 | 150 | 37.5 | `api repos/:repo/issues/:n/comments` 40, `api graphql` 36, `api repos/:repo/issues/:n` 26, `api repos/:repo/actions/runs` 4, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/pulls` 4, `api repos/:repo/pulls/:n/files` 4, `pr merge` 4, `pr view` 4, `workflow run` 4, `api repos/:repo/rules/branches/atomaton/issue-186` 2, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1 |
| `atomaton-github-mcp/create_pr` | 6 | 142 | 23.7 | `api graphql` 36, `api repos/:repo/issues/:n/comments` 33, `api repos/:repo/issues/:n` 24, `api repos/:repo/collaborators` 6, `api repos/:repo/issues/comments/:n` 6, `api repos/:repo/pulls/:n/files` 6, `issue comment` 6, `pr create` 6, `run list` 6, `workflow run` 6, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 3, `api repos/:repo/pulls` 3, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 31 | 140 | 4.5 | `api graphql` 109, `issue view` 31 |
| `atomaton-github-mcp/request_close_issue` | 4 | 126 | 31.5 | `api graphql` 47, `api repos/:repo/issues/:n/comments` 42, `api repos/:repo/issues/:n` 13, `issue comment` 6, `issue view` 4, `run list` 4, `issue close` 3, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `workflow run` 1 |
| `atomaton-github-mcp/update_pr` | 5 | 75 | 15.0 | `api repos/:repo/issues/:n` 25, `api repos/:repo/issues/:n/comments` 20, `api graphql` 15, `api repos/:repo/collaborators` 5, `pr edit` 5, `pr view` 5 |
| `atomaton-github-mcp/create_sub_issue` | 5 | 61 | 12.2 | `api graphql` 20, `api repos/:repo/issues/:n` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/collaborators` 5, `issue create` 5, `issue list` 5, `label create` 5, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-search-mcp/search_issues` | 9 | 57 | 6.3 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 15, `api repos/:repo/issues/:n` 4, `api graphql` 3, `api rate_limit` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-mcp-server/launch_sub_agent` | 2 | 49 | 24.5 | `api graphql` 14, `api repos/:repo/issues/:n/comments` 11, `api repos/:repo/issues/:n` 9, `issue comment` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/ref/heads/atomaton/issue-186` 2, `workflow run` 2, `issue edit` 1, `label create` 1, `run list` 1, `workflow view` 1 |
| `atomaton-github-mcp/get_issue` | 6 | 25 | 4.2 | `api graphql` 19, `issue view` 6 |
| `atomaton-github-mcp/get_workflow_run` | 12 | 24 | 2.0 | `api repos/:repo/actions/runs/:n` 12, `api repos/:repo/actions/runs/:n/jobs` 12 |
| `atomaton-github-mcp/get_job_log` | 21 | 21 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 21 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/merge_base_into_branch` | 1 | 16 | 16.0 | `api graphql` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/pulls` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 12 | 12 | 1.0 | `pr view` 12 |
| `atomaton-github-mcp/get_pr_diff` | 9 | 9 | 1.0 | `api repos/:repo/pulls/:n` 9 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 6 | 6 | 1.0 | `api repos/:repo/actions/runs` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1 |
| `atomaton-github-mcp/get_check_runs` | 4 | 4 | 1.0 | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 4 | 4 | 1.0 | `pr view` 4 |
| `atomaton-github-mcp/get_branch` | 3 | 3 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 2, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 301 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 175 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 59 | 0 | 0.0 |  |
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
| **Atomaton Runner** | (all) | 2367 |
| Atomaton Runner | `api graphql` | 573 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 536 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 378 |
| Atomaton Runner | `run list` | 168 |
| Atomaton Runner | `pr view` | 104 |
| Atomaton Runner | `api repos/:repo/rules/branches/atomaton/issue-186` | 61 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 45 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 42 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 38 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 33 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 30 |
| Atomaton Runner | `api rate_limit` | 28 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 28 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 28 |
| Atomaton Runner | `api repos/:repo/collaborators` | 20 |
| Atomaton Runner | `pr list` | 20 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 18 |
| Atomaton Runner | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 18 |
| Atomaton Runner | `issue view` | 18 |
| Atomaton Runner | `workflow run` | 17 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 12 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` | 12 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 12 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 12 |
| Atomaton Runner | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 11 |
| Atomaton Runner | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 11 |
| Atomaton Runner | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/pulls` | 8 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` | 7 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` | 7 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 7 |
| Atomaton Runner | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` | 6 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` | 4 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 4 |
| Atomaton Runner | `issue comment` | 4 |
| Atomaton Runner | `label create` | 4 |
| Atomaton Runner | `pr edit` | 4 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` | 3 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `pr create` | 2 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-194` | 1 |
| Atomaton Runner | `api repos/:repo/issues` | 1 |
| Atomaton Runner | `issue close` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| **Atomaton Patrol** | (all) | 291 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 95 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 81 |
| Atomaton Patrol | `api graphql` | 52 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 1 |
| **Atomaton Validate PR** | (all) | 259 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 50 |
| Atomaton Validate PR | `api graphql` | 30 |
| Atomaton Validate PR | `run list` | 28 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 21 |
| Atomaton Validate PR | `pr view` | 20 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 14 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 12 |
| Atomaton Validate PR | `workflow run` | 10 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 9 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 7 |
| Atomaton Validate PR | `workflow view` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 6 |
| Atomaton Validate PR | `issue comment` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 2 |
| **Atomaton Check** | (all) | 170 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 42 |
| Atomaton Check | `api graphql` | 37 |
| Atomaton Check | `api repos/:repo/issues/:n` | 36 |
| Atomaton Check | `run list` | 8 |
| Atomaton Check | `workflow run` | 8 |
| Atomaton Check | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 7 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 6 |
| Atomaton Check | `pr view` | 6 |
| Atomaton Check | `issue edit` | 2 |
| Atomaton Check | `label create` | 2 |
| Atomaton Check | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e823d1dd245b79ed53726e6f0ee1ea984612bfab/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Check | `issue comment` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 3089 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 06:00 | 10 | 212 | 27 | Atomaton Patrol: 112, Atomaton Validate PR: 57, Atomaton PR Closed: 13, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton Update: 19, Atomaton New Release: 4 |
| 2026-12-31 07:00 | 4 | 201 | 53 | Atomaton Patrol: 96, Atomaton New Release: 2, Atomaton Manual Comment: 103 |
| 2026-12-31 08:00 | 4 | 236 | 57 | Atomaton Patrol: 98, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-31 09:00 | 21 | 1759 | 387 | Atomaton Patrol: 210, Atomaton Manual Comment: 194, Atomaton Validate PR: 141, Atomaton Check: 55, Atomaton Runner: 1157, Atomaton New Release: 2 |
| 2026-12-31 10:00 | 39 | 3438 | 715 | Atomaton Runner: 2685, Atomaton Patrol: 330, Atomaton Validate PR: 251, Atomaton Check: 170, Atomaton New Release: 2 |
| 2026-12-31 11:00 | 2 | 76 | 1 | Atomaton Patrol: 68, Atomaton Validate PR: 8 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 06:00 | 4927 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4972 / 5000 | 4914 / 5000 |
| 2026-12-31 07:00 | 4923 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4957 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4738 / 5000 | 4811 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 10:00 | 4565 / 5000 | 4728 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 11:00 | 4508 / 5000 | 4715 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52947934503#1** |  |  | 174 | 37 | 109 | 48 |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 45 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api graphql` | 36 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 35 |  |  |  |
| 52947934503 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 52947934503 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 3 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` | 1 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52947934503 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52947934503 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52949074402#1** |  |  | 18 | 6 |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 2 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52949074402 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| **52948694685#1** |  |  | 168 | 40 | 92 | 34 |
| 52948694685 | Atomaton Runner / run | `api graphql` | 35 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52948694685 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52948694685 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 7 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 6 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` | 5 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 4 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52948694685 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52948694685 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52948694685 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52948694685 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52949374175#1** |  |  | 18 | 6 |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 2 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52949374175 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| **52948911754#1** |  |  | 161 | 39 | 47 | 22 |
| 52948911754 | Atomaton Runner / run | `api graphql` | 33 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 29 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52948911754 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52948911754 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` | 6 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 6 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 5 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 4 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` | 4 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 3 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52948911754 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52948911754 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52948911754 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52948911754 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52950252147#1** |  |  | 8 | 1 |  |  |
| 52950252147 | Atomaton Validate PR / validate | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 2 |  |  |  |
| 52950252147 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52950252147 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52950252147 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52950252147 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52950252147 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52950252147 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52950349885#1** |  |  | 18 | 0 |  |  |
| 52950349885 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52950349885 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 1 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52950349885 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52949118931#1** |  |  | 194 | 35 | 62 | 43 |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 53 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api graphql` | 38 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 35 |  |  |  |
| 52949118931 | Atomaton Runner / run | `run list` | 15 |  |  |  |
| 52949118931 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 4 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` | 3 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52949118931 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52949118931 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` | 1 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52949118931 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52949118931 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **52950913031#1** |  |  | 8 | 1 |  |  |
| 52950913031 | Atomaton Validate PR / validate | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 2 |  |  |  |
| 52950913031 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52950913031 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52950913031 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52950913031 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52950913031 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52950913031 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52950972121#1** |  |  | 7 | 1 |  |  |
| 52950972121 | Atomaton Validate PR / validate | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 2 |  |  |  |
| 52950972121 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52950972121 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52950972121 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52950972121 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52950972121 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52950419975#1** |  |  | 160 | 42 | 33 | 18 |
| 52950419975 | Atomaton Runner / run | `api graphql` | 30 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 29 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52950419975 | Atomaton Runner / run | `run list` | 13 |  |  |  |
| 52950419975 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` | 7 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 7 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 6 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` | 5 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52950419975 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52950419975 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52950419975 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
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
| **52952950295#1** |  |  | 68 | 0 | 52 | 5 |
| 52952950295 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / prune-rescue | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 49 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52952950295 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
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
