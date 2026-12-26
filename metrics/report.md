# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 132 | 0% | 35 | 692 | 4 | 8.5 |
| Last 30 days | 289 | 0% | 29 | 1,414 | 6 | 6.7 |
| Last year | 289 | 0% | 29 | 1,414 | 6 | 6.7 |
| All time | 289 | 0% | 29 | 1,414 | 6 | 6.7 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 289 |

## Last 7 days

52 sessions.

**Ran to an end without a report:** 11 of 52 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**32,204,487 tokens** over 81 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.6% of that prompt was served from cache**, over the 79 of 81 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 303,894 | 830,707 | 1,794,741 | 1,794,741 | 32,204,487 |
| messages per session | 49 | 107 | 164 | 164 | 2,808 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 19 | 36.5% |
| `reviewer` | 15 | 28.8% |
| `engineer` | 14 | 26.9% |
| `architect` | 4 | 7.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 319 | 8 | 5 | 2.5% |
| `read` | 165 | 2 | 0 | 1.2% |
| `grep` | 106 | 5 | 0 | 4.7% |
| `fetch` | 56 | 5 | 0 | 8.9% |
| `edit` | 37 | 2 | 0 | 5.4% |
| `commit_and_push` | 34 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue` | 28 | 0 | 0 | 0% |
| `load_skill` | 28 | 0 | 0 | 0% |
| `create_pr` | 26 | 5 | 0 | 19.2% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `list` | 15 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `update_pr` | 11 | 2 | 0 | 18.2% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `search_public_issues` | 10 | 6 | 0 | 60% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `glob` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 1 | 0 | 20% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 166 | 52% |
| `edit` | 80 | 25.1% |
| `open` | 43 | 13.5% |
| `search` | 16 | 5% |
| `verify` | 14 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 71.4% |
| `object-design` | 3 | 10.7% |
| `testing` | 3 | 10.7% |
| `invariant-shape` | 1 | 3.6% |
| `web-search` | 1 | 3.6% |

## Last 30 days

137 sessions.

**Ran to an end without a report:** 17 of 137 sessions whose last run the core recorded as `completed` — 12.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**52,225,377 tokens** over 156 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 153 of 156 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 222,202 | 672,617 | 1,794,741 | 1,992,511 | 52,225,377 |
| messages per session | 29 | 96 | 164 | 191 | 5,886 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 52 | 38% |
| `engineer` | 46 | 33.6% |
| `atomaton` | 33 | 24.1% |
| `architect` | 6 | 4.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 751 | 32 | 12 | 4.3% |
| `read` | 334 | 9 | 1 | 2.7% |
| `grep` | 198 | 7 | 0 | 3.5% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 92 | 30 | 0 | 32.6% |
| `commit_and_push` | 80 | 3 | 0 | 3.8% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `fetch` | 66 | 6 | 0 | 9.1% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `search_public_issues` | 10 | 6 | 0 | 60% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 400 | 53.3% |
| `edit` | 180 | 24% |
| `open` | 81 | 10.8% |
| `verify` | 47 | 6.3% |
| `search` | 43 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 70% |
| `object-design` | 3 | 10% |
| `testing` | 3 | 10% |
| `invariant-shape` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |
| `web-search` | 1 | 3.3% |

## Last year

137 sessions.

**Ran to an end without a report:** 17 of 137 sessions whose last run the core recorded as `completed` — 12.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**52,225,377 tokens** over 156 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 153 of 156 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 222,202 | 672,617 | 1,794,741 | 1,992,511 | 52,225,377 |
| messages per session | 29 | 96 | 164 | 191 | 5,886 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 52 | 38% |
| `engineer` | 46 | 33.6% |
| `atomaton` | 33 | 24.1% |
| `architect` | 6 | 4.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 751 | 32 | 12 | 4.3% |
| `read` | 334 | 9 | 1 | 2.7% |
| `grep` | 198 | 7 | 0 | 3.5% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 92 | 30 | 0 | 32.6% |
| `commit_and_push` | 80 | 3 | 0 | 3.8% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `fetch` | 66 | 6 | 0 | 9.1% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `search_public_issues` | 10 | 6 | 0 | 60% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 400 | 53.3% |
| `edit` | 180 | 24% |
| `open` | 81 | 10.8% |
| `verify` | 47 | 6.3% |
| `search` | 43 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 70% |
| `object-design` | 3 | 10% |
| `testing` | 3 | 10% |
| `invariant-shape` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |
| `web-search` | 1 | 3.3% |

## All time

137 sessions.

**Ran to an end without a report:** 17 of 137 sessions whose last run the core recorded as `completed` — 12.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**52,225,377 tokens** over 156 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 153 of 156 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 222,202 | 672,617 | 1,794,741 | 1,992,511 | 52,225,377 |
| messages per session | 29 | 96 | 164 | 191 | 5,886 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 52 | 38% |
| `engineer` | 46 | 33.6% |
| `atomaton` | 33 | 24.1% |
| `architect` | 6 | 4.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 751 | 32 | 12 | 4.3% |
| `read` | 334 | 9 | 1 | 2.7% |
| `grep` | 198 | 7 | 0 | 3.5% |
| `edit` | 133 | 7 | 0 | 5.3% |
| `create_pr` | 92 | 30 | 0 | 32.6% |
| `commit_and_push` | 80 | 3 | 0 | 3.8% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `fetch` | 66 | 6 | 0 | 9.1% |
| `merge_pr` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `write` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr` | 17 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `glob` | 13 | 1 | 0 | 7.7% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 0 | 0% |
| `search_public_issues` | 10 | 6 | 0 | 60% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 400 | 53.3% |
| `edit` | 180 | 24% |
| `open` | 81 | 10.8% |
| `verify` | 47 | 6.3% |
| `search` | 43 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 70% |
| `object-design` | 3 | 10% |
| `testing` | 3 | 10% |
| `invariant-shape` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |
| `web-search` | 1 | 3.3% |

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
| `atomaton-github-mcp/check_merge_readiness` | 6 | 54 | 9.0 | `api graphql` 6, `api repos/:repo/actions/runs` 6, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/files` 6, `api repos/:repo/rules/branches/main` 6, `pr view` 6, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 3, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 3, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` 1, `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` 1, `api repos/:repo/compare/main...b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a` 1 |
| `atomaton-github-mcp/merge_pr` | 2 | 49 | 24.5 | `api repos/:repo/issues/:n/comments` 13, `api graphql` 8, `api repos/:repo/issues/:n` 4, `api repos/:repo/actions/runs` 2, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/pulls` 2, `api repos/:repo/pulls/:n/files` 2, `api repos/:repo/rules/branches/main` 2, `pr merge` 2, `pr view` 2, `workflow run` 2, `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1 |
| `atomaton-github-mcp/create_pr` | 3 | 36 | 12.0 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3 |
| `atomaton-github-mcp/get_issue_comments` | 7 | 28 | 4.0 | `api graphql` 21, `issue view` 7 |
| `atomaton-search-mcp/search_issues` | 4 | 19 | 4.8 | `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/issues` 6, `api rate_limit` 1 |
| `atomaton-github-mcp/commit_and_push` | 4 | 15 | 3.8 | `pr list` 4, `api graphql` 3, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/request_close_issue` | 2 | 15 | 7.5 | `api graphql` 4, `api repos/:repo/issues/:n` 3, `issue comment` 2, `issue view` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1, `api repos/:repo/issues/:n/comments` 1, `issue close` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 7 | 14 | 2.0 | `api rate_limit` 7, `api search/issues` 7 |
| `atomaton-github-mcp/get_issue` | 2 | 8 | 4.0 | `api graphql` 6, `issue view` 2 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_pr` | 2 | 2 | 1.0 | `pr view` 2 |
| `atomaton-github-mcp/get_pr_reviews` | 2 | 2 | 1.0 | `pr view` 2 |
| `atomaton-github-mcp/get_pr_diff` | 1 | 1 | 1.0 | `api repos/:repo/pulls/:n` 1 |
| `atomaton-files-mcp/read` | 63 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 41 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 24 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 13 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 5 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 1 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 305 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 63 |
| Atomaton Runner | `api graphql` | 52 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 44 |
| Atomaton Runner | `run list` | 40 |
| Atomaton Runner | `pr view` | 12 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 11 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 10 |
| Atomaton Runner | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 7 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 7 |
| Atomaton Runner | `api rate_limit` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` | 4 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Runner | `api repos/:repo/collaborators` | 3 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 3 |
| Atomaton Runner | `pr list` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 1 |
| Atomaton Runner | `api repos/:repo/git/refs/heads/atomaton/issue-136` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api repos/:repo/pulls` | 1 |
| Atomaton Runner | `issue close` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `issue view` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr merge` | 1 |
| Atomaton Runner | `workflow run` | 1 |
| **Atomaton Patrol** | (all) | 114 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 37 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 16 |
| Atomaton Patrol | `api rate_limit` | 14 |
| Atomaton Patrol | `api graphql` | 13 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `run list` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| **Atomaton Validate PR** | (all) | 49 |
| Atomaton Validate PR | `pr view` | 7 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Validate PR | `release download` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/c80108645134511b114b15afe99395951ed769c0...3a9f3f0a31640530de462320ed9d253c44520372` | 2 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 2 |
| Atomaton Validate PR | `issue list` | 2 |
| Atomaton Validate PR | `api rate_limit` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...3a9f3f0a31640530de462320ed9d253c44520372` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `pr merge` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton PR Closed** | (all) | 28 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 9 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 5 |
| Atomaton PR Closed | `api graphql` | 4 |
| Atomaton PR Closed | `pr view` | 4 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton PR Closed | `workflow run` | 1 |
| **Atomaton Entry** | (all) | 3 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 2 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 499 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-26 12:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 13:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 14:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 15:00 | 14 | 435 | 78 | Atomaton Patrol: 96, Atomaton Validate PR: 65, Atomaton PR Closed: 7, Atomaton Update: 17, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton New Release: 4, Atomaton Manual Comment: 109, Atomaton Runner: 130 |
| 2026-12-26 16:00 | 25 | 1284 | 313 | Atomaton Validate PR: 154, Atomaton Patrol: 233, Atomaton Check: 19, Atomaton Runner: 855, Atomaton PR Closed: 21, Atomaton New Release: 2, Atomaton Deploy Entry: 0 |
| 2026-12-26 17:00 | 5 | 104 | 12 | Atomaton Patrol: 45, Atomaton Validate PR: 49, Atomaton Entry: 3, Atomaton PR Closed: 7 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-26 12:00 | 4990 / 5000 | 4998 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 13:00 | 4986 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 14:00 | 4985 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 15:00 | 4867 / 5000 | 4952 / 5000 | 29 / 30 | 10 / 10 | 4703 / 5000 | 4961 / 5000 |
| 2026-12-26 16:00 | 4732 / 5000 | 4918 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 17:00 | 4993 / 5000 | 4917 / 5000 | 30 / 30 | 10 / 10 | 4710 / 5000 | 4912 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51973663102#1** |  |  | 8 | 1 |  |  |
| 51973663102 | Atomaton Validate PR / validate | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 2 |  |  |  |
| 51973663102 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51973663102 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51973663102 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51973663102 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51973663102 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51973663102 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51973282999#1** |  |  | 117 | 33 | 40 | 17 |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 27 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 16 |  |  |  |
| 51973282999 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api graphql` | 13 |  |  |  |
| 51973282999 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 3 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` | 1 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51973282999 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **51973401533#1** |  |  | 106 | 27 | 31 | 10 |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 19 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api graphql` | 14 |  |  |  |
| 51973401533 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 51973401533 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` | 5 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/compare/main...17676d9931d9e1395586bb14945ab04c7693f045` | 3 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51973401533 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51973808273#1** |  |  | 8 | 0 |  |  |
| 51973808273 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51973808273 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51973808273 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51973808273 | Atomaton Check / signal-validation | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 1 |  |  |  |
| 51973808273 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51973808273 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51973808273 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51973808273 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51973915306#1** |  |  | 7 | 1 |  |  |
| 51973915306 | Atomaton Validate PR / validate | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 2 |  |  |  |
| 51973915306 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51973915306 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51973915306 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51973915306 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51973915306 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51973788608#1** |  |  | 125 | 30 | 25 | 7 |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 20 |  |  |  |
| 51973788608 | Atomaton Runner / run | `run list` | 17 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 13 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api graphql` | 12 |  |  |  |
| 51973788608 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 7 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 6 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` | 4 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 3 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 51973788608 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51973788608 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51973788608 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51974193021#1** |  |  | 0 | 0 |  |  |
| **51974154799#1** |  |  | 7 | 1 |  |  |
| 51974154799 | Atomaton Validate PR / validate | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 2 |  |  |  |
| 51974154799 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51974154799 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51974154799 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51974154799 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51974154799 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51974657580#1** |  |  | 40 | 10 |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 2 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51974657580 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51974821490#1** |  |  | 130 | 28 | 32 | 14 |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 17 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api graphql` | 15 |  |  |  |
| 51974821490 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 51974821490 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/commits/014069da77cbcfeecc56061781b80e19b3bb3339/check-runs` | 7 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 7 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/compare/main...014069da77cbcfeecc56061781b80e19b3bb3339` | 4 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/git/refs/heads/atomaton/issue-136` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/pulls` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `pr merge` | 1 |  |  |  |
| 51974821490 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **51975285326#1** |  |  | 21 | 2 |  |  |
| 51975285326 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51975285326 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51975285326 | Atomaton PR Closed / reinvoke-origin-agent | `api graphql` | 3 |  |  |  |
| 51975285326 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51975285326 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / reinvoke-origin-agent | `workflow run` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51975285326 | Atomaton PR Closed / resolve-parent | `api graphql` | 1 |  |  |  |
| **51975285334#1** |  |  | 0 | 0 |  |  |
| **51975086812#1** |  |  | 101 | 31 | 26 | 16 |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 20 |  |  |  |
| 51975086812 | Atomaton Runner / run | `run list` | 20 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api graphql` | 19 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 51975086812 | Atomaton Runner / run | `pr view` | 1 |  |  |  |
| **51975396676#1** |  |  | 74 | 15 | 14 | 16 |
| 51975396676 | Atomaton Runner / run | `api graphql` | 18 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 17 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 13 |  |  |  |
| 51975396676 | Atomaton Runner / run | `run list` | 8 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` | 2 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `issue close` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 51975396676 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51975880798#1** |  |  | 69 | 6 | 40 | 0 |
| 51975880798 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51975880798 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 35 |  |  |  |
| 51975880798 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51975880798 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51975880798 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51975880798 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51975880798 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51979581347#1** |  |  | 45 | 6 | 7 | 6 |
| 51979581347 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51979581347 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51979581347 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51979581347 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51979581347 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51979581347 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51979581347 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 51979581347 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51980443583#1** |  |  | 14 | 1 |  |  |
| 51980443583 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/check-runs` | 2 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `api repos/:repo/compare/c80108645134511b114b15afe99395951ed769c0...3a9f3f0a31640530de462320ed9d253c44520372` | 1 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51980443583 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51981419195#1** |  |  | 3 | 0 |  |  |
| 51981419195 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51981419195 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| **51981655250#1** |  |  | 35 | 5 |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/check-runs` | 2 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/statuses` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/compare/c80108645134511b114b15afe99395951ed769c0...3a9f3f0a31640530de462320ed9d253c44520372` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/check-runs` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/statuses` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...3a9f3f0a31640530de462320ed9d253c44520372` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51981655250 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51982014821#1** |  |  | 7 | 0 |  |  |
| 51982014821 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/3a9f3f0a31640530de462320ed9d253c44520372/check-runs` | 1 |  |  |  |
| 51982014821 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51982014821 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51982014821 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51982014821 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51982014821 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51982014821 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
