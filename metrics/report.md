# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 101 | 0% | 76 | 763 | 7 | 10.8 |
| Last 30 days | 346 | 0% | 35 | 1,414 | 6 | 7.2 |
| Last year | 346 | 0% | 35 | 1,414 | 6 | 7.2 |
| All time | 346 | 0% | 35 | 1,414 | 6 | 7.2 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 346 |

## Last 7 days

39 sessions.

**Ran to an end without a report:** 10 of 39 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**36,713,350 tokens** over 59 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.5% of that prompt was served from cache**, over the 57 of 59 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 439,749 | 1,691,936 | 2,174,418 | 2,174,418 | 36,713,350 |
| messages per session | 79 | 143 | 164 | 164 | 3,185 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 16 | 41% |
| `reviewer` | 15 | 38.5% |
| `atomaton` | 7 | 17.9% |
| `architect` | 1 | 2.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 364 | 9 | 7 | 2.5% |
| `read` | 304 | 4 | 0 | 1.3% |
| `grep` | 101 | 4 | 0 | 4% |
| `load_skill` | 70 | 0 | 0 | 0% |
| `fetch` | 63 | 1 | 0 | 1.6% |
| `check_merge_readiness` | 57 | 0 | 0 | 0% |
| `get_job_log` | 43 | 3 | 0 | 7% |
| `commit_and_push` | 36 | 0 | 0 | 0% |
| `get_issue_comments` | 36 | 0 | 0 | 0% |
| `get_workflow_run` | 28 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `create_pr` | 18 | 0 | 0 | 0% |
| `get_pr_diff` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 1 | 0 | 6.7% |
| `edit` | 14 | 2 | 0 | 14.3% |
| `list_workflow_runs` | 12 | 0 | 0 | 0% |
| `search_public_issues` | 12 | 6 | 0 | 50% |
| `get_issue` | 11 | 0 | 0 | 0% |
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
| `other` | 224 | 61.5% |
| `edit` | 84 | 23.1% |
| `open` | 39 | 10.7% |
| `verify` | 9 | 2.5% |
| `search` | 8 | 2.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 33 | 47.1% |
| `object-design` | 17 | 24.3% |
| `testing` | 17 | 24.3% |
| `invariant-shape` | 3 | 4.3% |

## Last 30 days

159 sessions.

**Ran to an end without a report:** 25 of 159 sessions whose last run the core recorded as `completed` — 15.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**76,771,398 tokens** over 186 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 182 of 186 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 288,190 | 882,457 | 2,018,215 | 2,174,418 | 76,771,398 |
| messages per session | 38 | 101 | 164 | 191 | 7,727 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 62 | 39% |
| `engineer` | 57 | 35.8% |
| `atomaton` | 34 | 21.4% |
| `architect` | 6 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 985 | 38 | 16 | 3.9% |
| `read` | 523 | 13 | 1 | 2.5% |
| `grep` | 239 | 8 | 0 | 3.3% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 118 | 0 | 0 | 0% |
| `create_pr` | 99 | 30 | 0 | 30.3% |
| `commit_and_push` | 98 | 3 | 0 | 3.1% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 0 | 0 | 0% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_job_log` | 47 | 3 | 0 | 6.4% |
| `get_issue_comments` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `get_pr` | 31 | 0 | 0 | 0% |
| `get_pr_diff` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `launch_sub_agent` | 23 | 5 | 0 | 21.7% |
| `list_workflow_runs` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `update_pr` | 21 | 2 | 0 | 9.5% |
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
| `other` | 548 | 55.6% |
| `edit` | 220 | 22.3% |
| `open` | 112 | 11.4% |
| `verify` | 56 | 5.7% |
| `search` | 49 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 50.6% |
| `object-design` | 18 | 21.7% |
| `testing` | 18 | 21.7% |
| `invariant-shape` | 3 | 3.6% |
| `pipeline-setup` | 1 | 1.2% |
| `web-search` | 1 | 1.2% |

## Last year

159 sessions.

**Ran to an end without a report:** 25 of 159 sessions whose last run the core recorded as `completed` — 15.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**76,771,398 tokens** over 186 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 182 of 186 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 288,190 | 882,457 | 2,018,215 | 2,174,418 | 76,771,398 |
| messages per session | 38 | 101 | 164 | 191 | 7,727 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 62 | 39% |
| `engineer` | 57 | 35.8% |
| `atomaton` | 34 | 21.4% |
| `architect` | 6 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 985 | 38 | 16 | 3.9% |
| `read` | 523 | 13 | 1 | 2.5% |
| `grep` | 239 | 8 | 0 | 3.3% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 118 | 0 | 0 | 0% |
| `create_pr` | 99 | 30 | 0 | 30.3% |
| `commit_and_push` | 98 | 3 | 0 | 3.1% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 0 | 0 | 0% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_job_log` | 47 | 3 | 0 | 6.4% |
| `get_issue_comments` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `get_pr` | 31 | 0 | 0 | 0% |
| `get_pr_diff` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `launch_sub_agent` | 23 | 5 | 0 | 21.7% |
| `list_workflow_runs` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `update_pr` | 21 | 2 | 0 | 9.5% |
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
| `other` | 548 | 55.6% |
| `edit` | 220 | 22.3% |
| `open` | 112 | 11.4% |
| `verify` | 56 | 5.7% |
| `search` | 49 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 50.6% |
| `object-design` | 18 | 21.7% |
| `testing` | 18 | 21.7% |
| `invariant-shape` | 3 | 3.6% |
| `pipeline-setup` | 1 | 1.2% |
| `web-search` | 1 | 1.2% |

## All time

163 sessions.

**Ran to an end without a report:** 25 of 159 sessions whose last run the core recorded as `completed` — 15.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**76,771,398 tokens** over 186 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.4% of that prompt was served from cache**, over the 182 of 186 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 288,190 | 882,457 | 2,018,215 | 2,174,418 | 76,771,398 |
| messages per session | 36 | 101 | 164 | 191 | 7,745 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 65 | 39.9% |
| `engineer` | 58 | 35.6% |
| `atomaton` | 34 | 20.9% |
| `architect` | 6 | 3.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 985 | 38 | 16 | 3.9% |
| `read` | 523 | 13 | 1 | 2.5% |
| `grep` | 239 | 8 | 0 | 3.3% |
| `edit` | 134 | 7 | 0 | 5.2% |
| `check_merge_readiness` | 118 | 0 | 0 | 0% |
| `create_pr` | 99 | 30 | 0 | 30.3% |
| `commit_and_push` | 98 | 3 | 0 | 3.1% |
| `fetch` | 97 | 6 | 0 | 6.2% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 0 | 0 | 0% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_job_log` | 47 | 3 | 0 | 6.4% |
| `get_issue_comments` | 44 | 0 | 0 | 0% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `get_pr` | 31 | 0 | 0 | 0% |
| `get_pr_diff` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 30 | 2 | 0 | 6.7% |
| `launch_sub_agent` | 23 | 5 | 0 | 21.7% |
| `list_workflow_runs` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `update_pr` | 21 | 2 | 0 | 9.5% |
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
| `other` | 548 | 55.6% |
| `edit` | 220 | 22.3% |
| `open` | 112 | 11.4% |
| `verify` | 56 | 5.7% |
| `search` | 49 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 50.6% |
| `object-design` | 18 | 21.7% |
| `testing` | 18 | 21.7% |
| `invariant-shape` | 3 | 3.6% |
| `pipeline-setup` | 1 | 1.2% |
| `web-search` | 1 | 1.2% |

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
| `atomaton-github-mcp/check_merge_readiness` | 37 | 359 | 9.7 | `api graphql` 60, `pr view` 39, `api repos/:repo/actions/runs` 37, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 37, `api repos/:repo/issues/:n/comments` 37, `api repos/:repo/pulls/:n/files` 37, `api repos/:repo/rules/branches/atomaton/issue-186` 27, `api repos/:repo/rules/branches/main` 10, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 5, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 5, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 4, `api repos/:repo/compare/main...b25085798460ce807bf0be9dca0dfa820b52774f` 4, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/commits/20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3/check-runs` 3, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 3, `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 3, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 3, `api repos/:repo/commits/e3178b02166c6a6ece6116bfe25119f68bad48ac/check-runs` 3, `api repos/:repo/compare/atomaton/issue-186...20eae62dbf1fa6356b72daa7ac57dfa523f1bcd3` 3, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 3, `api repos/:repo/compare/atomaton/issue-186...6bedad560728d7e5262c7f15d4bca75f92c13bc8` 3, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 3, `api repos/:repo/compare/atomaton/issue-186...e3178b02166c6a6ece6116bfe25119f68bad48ac` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/c8cfc816491a58ec50a940f1a59a46233d34e6e3/check-runs` 2, `api repos/:repo/compare/atomaton/issue-186...c8cfc816491a58ec50a940f1a59a46233d34e6e3` 2, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/40647207cafb044f276900e75d97147f7930e901/check-runs` 1, `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` 1, `api repos/:repo/commits/6b497ad6847ecffd8440956591163b67aed223b3/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` 1, `api repos/:repo/commits/b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...40647207cafb044f276900e75d97147f7930e901` 1, `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` 1, `api repos/:repo/compare/atomaton/issue-186...6b497ad6847ecffd8440956591163b67aed223b3` 1, `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` 1, `api repos/:repo/compare/atomaton/issue-186...b5e9ab0a999f5ef89ebec9eaeb4c7d4246c9614b` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1, `run list` 1 |
| `atomaton-github-mcp/commit_and_push` | 17 | 287 | 16.9 | `api graphql` 72, `api repos/:repo/issues/:n` 72, `api repos/:repo/issues/:n/comments` 66, `pr list` 17, `api repos/:repo/collaborators/yuma-seno/permission` 10, `api repos/:repo/pulls/:n/files` 10, `run list` 10, `workflow run` 10, `api repos/:repo/actions/runs/:n/jobs` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 4, `api repos/:repo/pulls` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` 1, `api repos/:repo/git/refs` 1 |
| `atomaton-github-mcp/merge_pr` | 5 | 200 | 40.0 | `api repos/:repo/issues/:n/comments` 53, `api graphql` 50, `api repos/:repo/issues/:n` 37, `api repos/:repo/actions/runs` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 5, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/pulls` 5, `api repos/:repo/pulls/:n/files` 5, `pr merge` 5, `pr view` 5, `workflow run` 5, `api repos/:repo/rules/branches/atomaton/issue-186` 3, `api repos/:repo/rules/branches/main` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/2dbef4993811fcf358bac408b190aad316696181/check-runs` 1, `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` 1, `api repos/:repo/commits/83d0afd7a9cbbe198b472bc69399793523c82d17/check-runs` 1, `api repos/:repo/compare/atomaton/issue-186...2dbef4993811fcf358bac408b190aad316696181` 1, `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` 1, `api repos/:repo/compare/atomaton/issue-186...83d0afd7a9cbbe198b472bc69399793523c82d17` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/refs/heads/atomaton/issue-194` 1 |
| `atomaton-github-mcp/request_close_issue` | 5 | 195 | 39.0 | `api graphql` 77, `api repos/:repo/issues/:n/comments` 64, `api repos/:repo/issues/:n` 19, `issue comment` 8, `run list` 8, `issue view` 5, `issue close` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `workflow run` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-192` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-194` 1 |
| `atomaton-github-mcp/create_pr` | 7 | 177 | 25.3 | `api graphql` 47, `api repos/:repo/issues/:n/comments` 41, `api repos/:repo/issues/:n` 31, `api repos/:repo/collaborators` 7, `api repos/:repo/issues/comments/:n` 7, `api repos/:repo/pulls/:n/files` 7, `issue comment` 7, `pr create` 7, `run list` 7, `workflow run` 7, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 4, `api repos/:repo/pulls` 4, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 37 | 170 | 4.6 | `api graphql` 133, `issue view` 37 |
| `atomaton-github-mcp/update_pr` | 6 | 90 | 15.0 | `api repos/:repo/issues/:n` 30, `api repos/:repo/issues/:n/comments` 24, `api graphql` 18, `api repos/:repo/collaborators` 6, `pr edit` 6, `pr view` 6 |
| `atomaton-mcp-server/launch_sub_agent` | 3 | 66 | 22.0 | `api graphql` 17, `api repos/:repo/issues/:n/comments` 14, `api repos/:repo/issues/:n` 12, `issue comment` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/ref/heads/atomaton/issue-186` 3, `workflow run` 3, `workflow view` 2, `issue edit` 1, `label create` 1, `run list` 1 |
| `atomaton-github-mcp/create_sub_issue` | 5 | 61 | 12.2 | `api graphql` 20, `api repos/:repo/issues/:n` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/collaborators` 5, `issue create` 5, `issue list` 5, `label create` 5, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-search-mcp/search_issues` | 9 | 57 | 6.3 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 15, `api repos/:repo/issues/:n` 4, `api graphql` 3, `api rate_limit` 3, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_workflow_run` | 18 | 36 | 2.0 | `api repos/:repo/actions/runs/:n` 18, `api repos/:repo/actions/runs/:n/jobs` 18 |
| `atomaton-github-mcp/get_issue` | 7 | 30 | 4.3 | `api graphql` 23, `issue view` 7 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 28 | 14.0 | `api graphql` 10, `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` 2, `api repos/:repo/pulls` 2, `pr view` 1 |
| `atomaton-github-mcp/get_job_log` | 27 | 27 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 27 |
| `atomaton-github-mcp/edit_sub_issue_body` | 1 | 19 | 19.0 | `api graphql` 6, `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/collaborators` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `issue edit` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 9 | 18 | 2.0 | `api rate_limit` 9, `api search/issues` 9 |
| `atomaton-github-mcp/get_pr` | 15 | 15 | 1.0 | `pr view` 15 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_diff` | 11 | 11 | 1.0 | `api repos/:repo/pulls/:n` 11 |
| `atomaton-github-mcp/list_workflow_runs` | 8 | 8 | 1.0 | `api repos/:repo/actions/runs` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3 |
| `atomaton-github-public-mcp/read_public_thread` | 4 | 8 | 2.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4 |
| `atomaton-attachments-mcp/publish_draft` | 2 | 7 | 3.5 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/collaborators/yuma-seno/permission` 1 |
| `atomaton-github-mcp/get_branch` | 5 | 5 | 1.0 | `api repos/:repo/branches/atomaton/issue-186` 3, `api repos/:repo/branches/atomaton/issue-193` 1, `api repos/:repo/branches/atomaton/update-v0.45.53` 1 |
| `atomaton-github-mcp/get_check_runs` | 5 | 5 | 1.0 | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` 1, `api repos/:repo/commits/atomaton/issue-186/check-runs` 1, `api repos/:repo/commits/atomaton/issue-192/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.45.53/check-runs` 1, `api repos/:repo/commits/b25085798460ce807bf0be9dca0dfa820b52774f/check-runs` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 4 | 4 | 1.0 | `pr view` 4 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_prs` | 1 | 2 | 2.0 | `api graphql` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 325 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 215 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 65 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 39 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 24 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 6 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 1459 |
| Atomaton Runner | `api graphql` | 374 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 328 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 233 |
| Atomaton Runner | `run list` | 118 |
| Atomaton Runner | `pr view` | 55 |
| Atomaton Runner | `api repos/:repo/rules/branches/atomaton/issue-186` | 31 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 26 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 22 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 22 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 22 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 20 |
| Atomaton Runner | `api rate_limit` | 18 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 18 |
| Atomaton Runner | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 16 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 16 |
| Atomaton Runner | `api repos/:repo/collaborators` | 12 |
| Atomaton Runner | `pr list` | 12 |
| Atomaton Runner | `workflow run` | 11 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...76fda87bf44ea5e46c5517ecbc787e895f3dd4b3` | 10 |
| Atomaton Runner | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 8 |
| Atomaton Runner | `issue view` | 8 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 7 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/pulls` | 6 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` | 5 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 5 |
| Atomaton Runner | `issue comment` | 5 |
| Atomaton Runner | `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-193` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-193` | 1 |
| Atomaton Runner | `api repos/:repo/commits/6bedad560728d7e5262c7f15d4bca75f92c13bc8/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/issue-186/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-193` | 1 |
| Atomaton Runner | `issue close` | 1 |
| Atomaton Runner | `issue edit` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `pr edit` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| Atomaton Runner | `workflow view` | 1 |
| **Atomaton Patrol** | (all) | 162 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 57 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 41 |
| Atomaton Patrol | `api graphql` | 20 |
| Atomaton Patrol | `api rate_limit` | 9 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 5 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Validate PR** | (all) | 148 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 27 |
| Atomaton Validate PR | `api graphql` | 20 |
| Atomaton Validate PR | `run list` | 16 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 12 |
| Atomaton Validate PR | `pr view` | 11 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/atomaton/issue-186` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 6 |
| Atomaton Validate PR | `workflow run` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 4 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
| **Atomaton Check** | (all) | 91 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 23 |
| Atomaton Check | `api graphql` | 19 |
| Atomaton Check | `api repos/:repo/issues/:n` | 19 |
| Atomaton Check | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 4 |
| Atomaton Check | `run list` | 4 |
| Atomaton Check | `workflow run` | 4 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Check | `pr view` | 3 |
| Atomaton Check | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/76fda87bf44ea5e46c5517ecbc787e895f3dd4b3/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/b7b010006acc58d2c876164b59b435a84d95664d/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/git/ref/heads/atomaton/issue-186` | 1 |
| Atomaton Check | `issue comment` | 1 |
| Atomaton Check | `issue edit` | 1 |
| Atomaton Check | `label create` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 51 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 32 |
| Atomaton Sub-Issue Closed | `api graphql` | 8 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 5 |
| Atomaton Sub-Issue Closed | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Sub-Issue Closed | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 1 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton Manual Comment** | (all) | 3 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 1916 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 07:00 | 4 | 201 | 53 | Atomaton Patrol: 96, Atomaton New Release: 2, Atomaton Manual Comment: 103 |
| 2026-12-31 08:00 | 4 | 236 | 57 | Atomaton Patrol: 98, Atomaton Manual Comment: 136, Atomaton New Release: 2 |
| 2026-12-31 09:00 | 21 | 1759 | 387 | Atomaton Patrol: 210, Atomaton Manual Comment: 194, Atomaton Validate PR: 141, Atomaton Check: 55, Atomaton Runner: 1157, Atomaton New Release: 2 |
| 2026-12-31 10:00 | 39 | 3438 | 715 | Atomaton Runner: 2685, Atomaton Patrol: 330, Atomaton Validate PR: 251, Atomaton Check: 170, Atomaton New Release: 2 |
| 2026-12-31 11:00 | 25 | 2069 | 468 | Atomaton Patrol: 323, Atomaton Validate PR: 140, Atomaton Check: 91, Atomaton Runner: 1459, Atomaton New Release: 2, Atomaton Sub-Issue Closed: 51, Atomaton Manual Comment: 3 |
| 2026-12-31 12:00 | 2 | 43 | 1 | Atomaton Patrol: 35, Atomaton Validate PR: 8 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 07:00 | 4923 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4957 / 5000 | 4980 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4738 / 5000 | 4811 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 10:00 | 4565 / 5000 | 4728 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 11:00 | 4422 / 5000 | 4668 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 12:00 | 4732 / 5000 | 4843 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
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
| **52957023099#1** |  |  | 127 | 44 | 66 | 4 |
| 52957023099 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 29 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52957023099 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 41 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api graphql` | 20 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 8 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52957023099 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52957023099 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52957268389#1** |  |  | 8 | 1 |  |  |
| 52957268389 | Atomaton Validate PR / validate | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 2 |  |  |  |
| 52957268389 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52957268389 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52957268389 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52957268389 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52957268389 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52957268389 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52956480203#1** |  |  | 163 | 20 | 56 | 33 |
| 52956480203 | Atomaton Runner / run | `api graphql` | 63 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 35 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52956480203 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 52956480203 | Atomaton Runner / run | `issue view` | 4 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-186` | 3 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/pulls` | 3 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-195` | 2 |  |  |  |
| 52956480203 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52956480203 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52956480203 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52956480203 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52956480203 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 52956480203 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52957419137#1** |  |  | 18 | 0 |  |  |
| 52957419137 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52957419137 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 1 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52957419137 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52957749690#1** |  |  | 46 | 8 |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api graphql` | 10 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 2 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 52957749690 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52957874710#1** |  |  | 160 | 39 | 25 | 19 |
| 52957874710 | Atomaton Runner / run | `api graphql` | 41 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 52957874710 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52957874710 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 5 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 3 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...b2a44bc5bc4faa5e8ddc6f107087ac993d052358` | 3 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52957874710 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52957874710 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52958928716#1** |  |  | 3 | 0 |  |  |
| 52958928716 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52958928716 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52958928716 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **52958928361#1** |  |  | 51 | 27 |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / branch-guard | `api graphql` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 2 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 28 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / prune | `api graphql` | 1 |  |  |  |
| 52958928361 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| **52958944044#1** |  |  | 8 | 1 |  |  |
| 52958944044 | Atomaton Validate PR / validate | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 2 |  |  |  |
| 52958944044 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52958944044 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52958944044 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52958944044 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52958944044 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52958944044 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52959024136#1** |  |  | 18 | 0 |  |  |
| 52959024136 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52959024136 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `api graphql` | 3 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 1 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52959024136 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52958391920#1** |  |  | 158 | 37 | 40 | 22 |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 39 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api graphql` | 33 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 30 |  |  |  |
| 52958391920 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 52958391920 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 4 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 3 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/commits/b2a44bc5bc4faa5e8ddc6f107087ac993d052358/check-runs` | 1 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52958391920 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **52959074007#1** |  |  | 144 | 40 | 25 | 14 |
| 52959074007 | Atomaton Runner / run | `api graphql` | 29 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 27 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 22 |  |  |  |
| 52959074007 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52959074007 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 5 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/rules/branches/atomaton/issue-186` | 5 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 3 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/compare/atomaton/issue-186...5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1` | 3 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52959074007 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52959074007 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52959074007 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52959451036#1** |  |  | 18 | 6 |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/commits/5acf10a451f0d3d4a744e7e1aceb0f2504e7e7d1/check-runs` | 2 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52959451036 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| **52961423993#1** |  |  | 35 | 0 | 37 | 5 |
| 52961423993 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52961423993 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 28 |  |  |  |
| 52961423993 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52961423993 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52961423993 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| **52961360408#1** |  |  | 8 | 1 |  |  |
| 52961360408 | Atomaton Validate PR / validate | `api repos/:repo/commits/51334991d4e08b6e71c26d4bcf5c626978b41b7d/check-runs` | 2 |  |  |  |
| 52961360408 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52961360408 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52961360408 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/atomaton/issue-186` | 1 |  |  |  |
| 52961360408 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52961360408 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52961360408 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
