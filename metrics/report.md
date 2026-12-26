# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 126 | 0% | 35 | 692 | 4 | 8.3 |
| Last 30 days | 281 | 0% | 29 | 1,414 | 6 | 6.7 |
| Last year | 281 | 0% | 29 | 1,414 | 6 | 6.7 |
| All time | 281 | 0% | 29 | 1,414 | 6 | 6.7 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 281 |

## Last 7 days

51 sessions.

**Ran to an end without a report:** 12 of 51 sessions whose last run the core recorded as `completed` — 23.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**29,843,929 tokens** over 76 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.7% of that prompt was served from cache**, over the 74 of 76 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 292,442 | 830,707 | 1,794,741 | 1,794,741 | 29,843,929 |
| messages per session | 44 | 103 | 164 | 164 | 2,620 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 20 | 39.2% |
| `reviewer` | 15 | 29.4% |
| `engineer` | 13 | 25.5% |
| `architect` | 3 | 5.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 298 | 9 | 5 | 3% |
| `read` | 147 | 2 | 0 | 1.4% |
| `grep` | 95 | 4 | 0 | 4.2% |
| `fetch` | 54 | 5 | 0 | 9.3% |
| `edit` | 36 | 1 | 0 | 2.8% |
| `commit_and_push` | 33 | 0 | 0 | 0% |
| `check_merge_readiness` | 28 | 0 | 0 | 0% |
| `get_issue` | 28 | 0 | 0 | 0% |
| `create_pr` | 27 | 6 | 0 | 22.2% |
| `load_skill` | 24 | 0 | 0 | 0% |
| `get_issue_comments` | 16 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `list` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `update_pr` | 11 | 2 | 0 | 18.2% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `search_public_issues` | 9 | 6 | 0 | 66.7% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 1 | 0 | 20% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `get_pr_reviews` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 151 | 50.7% |
| `edit` | 75 | 25.2% |
| `open` | 42 | 14.1% |
| `search` | 16 | 5.4% |
| `verify` | 14 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 17 | 70.8% |
| `object-design` | 3 | 12.5% |
| `testing` | 3 | 12.5% |
| `web-search` | 1 | 4.2% |

## Last 30 days

134 sessions.

**Ran to an end without a report:** 17 of 134 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**49,761,963 tokens** over 150 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 147 of 150 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 219,344 | 672,617 | 1,794,741 | 1,992,511 | 49,761,963 |
| messages per session | 28 | 96 | 164 | 191 | 5,666 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 51 | 38.1% |
| `engineer` | 45 | 33.6% |
| `atomaton` | 33 | 24.6% |
| `architect` | 5 | 3.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 729 | 33 | 12 | 4.5% |
| `read` | 315 | 9 | 1 | 2.9% |
| `grep` | 187 | 6 | 0 | 3.2% |
| `edit` | 131 | 6 | 0 | 4.6% |
| `create_pr` | 91 | 30 | 0 | 33% |
| `commit_and_push` | 78 | 3 | 0 | 3.8% |
| `check_merge_readiness` | 75 | 0 | 0 | 0% |
| `fetch` | 64 | 6 | 0 | 9.4% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 48 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `list` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `get_issue_comments` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `search_public_issues` | 9 | 6 | 0 | 66.7% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `search_issues` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 384 | 52.7% |
| `edit` | 175 | 24% |
| `open` | 80 | 11% |
| `verify` | 47 | 6.4% |
| `search` | 43 | 5.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 69.2% |
| `object-design` | 3 | 11.5% |
| `testing` | 3 | 11.5% |
| `pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

## Last year

134 sessions.

**Ran to an end without a report:** 17 of 134 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**49,761,963 tokens** over 150 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 147 of 150 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 219,344 | 672,617 | 1,794,741 | 1,992,511 | 49,761,963 |
| messages per session | 28 | 96 | 164 | 191 | 5,666 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 51 | 38.1% |
| `engineer` | 45 | 33.6% |
| `atomaton` | 33 | 24.6% |
| `architect` | 5 | 3.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 729 | 33 | 12 | 4.5% |
| `read` | 315 | 9 | 1 | 2.9% |
| `grep` | 187 | 6 | 0 | 3.2% |
| `edit` | 131 | 6 | 0 | 4.6% |
| `create_pr` | 91 | 30 | 0 | 33% |
| `commit_and_push` | 78 | 3 | 0 | 3.8% |
| `check_merge_readiness` | 75 | 0 | 0 | 0% |
| `fetch` | 64 | 6 | 0 | 9.4% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 48 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `list` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `get_issue_comments` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `search_public_issues` | 9 | 6 | 0 | 66.7% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `search_issues` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 384 | 52.7% |
| `edit` | 175 | 24% |
| `open` | 80 | 11% |
| `verify` | 47 | 6.4% |
| `search` | 43 | 5.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 69.2% |
| `object-design` | 3 | 11.5% |
| `testing` | 3 | 11.5% |
| `pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

## All time

134 sessions.

**Ran to an end without a report:** 17 of 134 sessions whose last run the core recorded as `completed` — 12.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**49,761,963 tokens** over 150 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the 147 of 150 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 219,344 | 672,617 | 1,794,741 | 1,992,511 | 49,761,963 |
| messages per session | 28 | 96 | 164 | 191 | 5,666 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 51 | 38.1% |
| `engineer` | 45 | 33.6% |
| `atomaton` | 33 | 24.6% |
| `architect` | 5 | 3.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 729 | 33 | 12 | 4.5% |
| `read` | 315 | 9 | 1 | 2.9% |
| `grep` | 187 | 6 | 0 | 3.2% |
| `edit` | 131 | 6 | 0 | 4.6% |
| `create_pr` | 91 | 30 | 0 | 33% |
| `commit_and_push` | 78 | 3 | 0 | 3.8% |
| `check_merge_readiness` | 75 | 0 | 0 | 0% |
| `fetch` | 64 | 6 | 0 | 9.4% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 48 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `list` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `get_issue_comments` | 16 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `search_public_issues` | 9 | 6 | 0 | 66.7% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `search_issues` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 384 | 52.7% |
| `edit` | 175 | 24% |
| `open` | 80 | 11% |
| `verify` | 47 | 6.4% |
| `search` | 43 | 5.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 69.2% |
| `object-design` | 3 | 11.5% |
| `testing` | 3 | 11.5% |
| `pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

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
- `invariant-shape`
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
| `atomaton-github-mcp/create_pr` | 3 | 36 | 12.0 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3 |
| `atomaton-github-mcp/get_issue_comments` | 6 | 24 | 4.0 | `api graphql` 18, `issue view` 6 |
| `atomaton-github-mcp/merge_pr` | 1 | 24 | 24.0 | `api repos/:repo/issues/:n/comments` 6, `api graphql` 4, `api repos/:repo/issues/:n` 2, `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/pulls` 1, `api repos/:repo/pulls/:n/files` 1, `api repos/:repo/rules/branches/main` 1, `pr merge` 1, `pr view` 1, `workflow run` 1 |
| `atomaton-search-mcp/search_issues` | 4 | 19 | 4.8 | `api repos/:repo/issues/:n/comments` 12, `api repos/:repo/issues` 6, `api rate_limit` 1 |
| `atomaton-github-mcp/create_root_issue` | 1 | 15 | 15.0 | `api repos/:repo/issues/:n/comments` 5, `api graphql` 3, `api repos/:repo/issues/:n` 2, `issue list` 2, `api repos/:repo/collaborators` 1, `issue create` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 7 | 14 | 2.0 | `api rate_limit` 7, `api search/issues` 7 |
| `atomaton-github-mcp/commit_and_push` | 3 | 9 | 3.0 | `api graphql` 3, `pr list` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` 1 |
| `atomaton-github-mcp/check_merge_readiness` | 1 | 9 | 9.0 | `api graphql` 1, `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `api repos/:repo/rules/branches/main` 1, `pr view` 1 |
| `atomaton-github-mcp/get_issue` | 2 | 8 | 4.0 | `api graphql` 6, `issue view` 2 |
| `atomaton-github-mcp/request_close_issue` | 1 | 7 | 7.0 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `issue comment` 1, `issue view` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-files-mcp/read` | 44 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 34 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 13 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 13 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 5 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 1 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 219 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 68 |
| Atomaton Runner | `api graphql` | 39 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 27 |
| Atomaton Runner | `run list` | 26 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 12 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |
| Atomaton Runner | `api rate_limit` | 5 |
| Atomaton Runner | `api repos/:repo/collaborators` | 5 |
| Atomaton Runner | `pr list` | 4 |
| Atomaton Runner | `workflow run` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` | 2 |
| Atomaton Runner | `api repos/:repo/issues` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Runner | `issue comment` | 2 |
| Atomaton Runner | `issue list` | 2 |
| Atomaton Runner | `pr create` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api search/issues` | 1 |
| Atomaton Runner | `issue create` | 1 |
| Atomaton Runner | `label create` | 1 |
| **Atomaton Validate PR** | (all) | 116 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Validate PR | `pr view` | 13 |
| Atomaton Validate PR | `release download` | 8 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api graphql` | 7 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` | 4 |
| Atomaton Validate PR | `workflow run` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/34e844958a654cf7f4d2ca60a0dc2620140dd6b0...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/statuses` | 2 |
| Atomaton Validate PR | `issue list` | 2 |
| Atomaton Validate PR | `api rate_limit` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `pr merge` | 1 |
| **Atomaton Manual Comment** | (all) | 109 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 27 |
| Atomaton Manual Comment | `api graphql` | 25 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 17 |
| Atomaton Manual Comment | `run list` | 16 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 10 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Manual Comment | `issue view` | 1 |
| Atomaton Manual Comment | `label create` | 1 |
| Atomaton Manual Comment | `pr list` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Patrol** | (all) | 84 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 33 |
| Atomaton Patrol | `api graphql` | 11 |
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
| **Atomaton Check** | (all) | 7 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 542 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-26 11:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 12:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 13:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 14:00 | 3 | 82 | 12 | Atomaton Patrol: 80, Atomaton New Release: 2 |
| 2026-12-26 15:00 | 14 | 435 | 78 | Atomaton Patrol: 96, Atomaton Validate PR: 65, Atomaton PR Closed: 7, Atomaton Update: 17, Atomaton Deploy Entry: 0, Atomaton Check: 7, Atomaton New Release: 4, Atomaton Manual Comment: 109, Atomaton Runner: 130 |
| 2026-12-26 16:00 | 7 | 177 | 27 | Atomaton Validate PR: 55, Atomaton Patrol: 33, Atomaton Check: 0, Atomaton Runner: 89 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-26 11:00 | 4988 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 12:00 | 4990 / 5000 | 4998 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 13:00 | 4986 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 14:00 | 4985 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 15:00 | 4867 / 5000 | 4952 / 5000 | 29 / 30 | 10 / 10 | 4703 / 5000 | 4961 / 5000 |
| 2026-12-26 16:00 | 4857 / 5000 | 4928 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51965245521#1** |  |  | 45 | 6 | 5 | 2 |
| 51965245521 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51965245521 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51965245521 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51965245521 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51965245521 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51965245521 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51965245521 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 51965245521 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51965930855#1** |  |  | 4 | 0 |  |  |
| 51965930855 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 51965930855 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51965930855 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 51965930855 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **51965997519#1** |  |  | 17 | 0 |  |  |
| 51965997519 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51965997519 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51965997519 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `api repos/:repo/statuses/67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51965997519 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51966038169#1** |  |  | 0 | 0 |  |  |
| **51966044346#1** |  |  | 18 | 1 |  |  |
| 51966044346 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51966044346 | Atomaton Validate PR / machinery | `api repos/:repo/compare/34e844958a654cf7f4d2ca60a0dc2620140dd6b0...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 2 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `api repos/:repo/compare/34e844958a654cf7f4d2ca60a0dc2620140dd6b0...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51966044346 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51966288824#1** |  |  | 7 | 0 |  |  |
| 51966288824 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51966288824 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51966288824 | Atomaton Check / signal-validation | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 1 |  |  |  |
| 51966288824 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51966288824 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51966288824 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51966288824 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51967105539#1** |  |  | 39 | 5 |  |  |
| 51967105539 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51967105539 | Atomaton Validate PR / machinery | `api repos/:repo/compare/34e844958a654cf7f4d2ca60a0dc2620140dd6b0...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 2 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/statuses` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/compare/34e844958a654cf7f4d2ca60a0dc2620140dd6b0...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/statuses` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...67b90b26f1baf1771f6e75f6716a2f2fe0185d23` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51967105539 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51967314199#1** |  |  | 0 | 0 |  |  |
| **51967314724#1** |  |  | 7 | 0 |  |  |
| 51967314724 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51967314724 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51967314724 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/67b90b26f1baf1771f6e75f6716a2f2fe0185d23/check-runs` | 1 |  |  |  |
| 51967314724 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51967314724 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51967314724 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51967314724 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| **51968731694#1** |  |  | 51 | 6 | 37 | 3 |
| 51968731694 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 17 |  |  |  |
| 51968731694 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51968731694 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51968731694 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51968731694 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51968731694 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51968731694 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51969836393#1** |  |  | 109 | 34 | 23 | 15 |
| 51969836393 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51969836393 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51969836393 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51969836393 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api graphql` | 25 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 16 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `run list` | 12 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `issue view` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `label create` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `pr list` | 1 |  |  |  |
| 51969836393 | Atomaton Manual Comment / run | `workflow run` | 1 |  |  |  |
| **51971509786#1** |  |  | 8 | 1 |  |  |
| 51971509786 | Atomaton Validate PR / validate | `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` | 2 |  |  |  |
| 51971509786 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51971509786 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51971509786 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51971509786 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51971509786 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51971509786 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51970237951#1** |  |  | 130 | 25 | 35 | 22 |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 43 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api graphql` | 21 |  |  |  |
| 51970237951 | Atomaton Runner / run | `run list` | 17 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 7 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 4 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/collaborators` | 3 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-136` | 2 |  |  |  |
| 51970237951 | Atomaton Runner / run | `issue list` | 2 |  |  |  |
| 51970237951 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51970237951 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/issues` | 1 |  |  |  |
| 51970237951 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51970237951 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 51970237951 | Atomaton Runner / run | `issue create` | 1 |  |  |  |
| 51970237951 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| **51971616117#1** |  |  | 0 | 0 |  |  |
| **51972026423#1** |  |  | 8 | 1 |  |  |
| 51972026423 | Atomaton Validate PR / validate | `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` | 2 |  |  |  |
| 51972026423 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51972026423 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51972026423 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51972026423 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51972026423 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51972026423 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51971477807#1** |  |  | 89 | 16 | 23 | 13 |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api graphql` | 18 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 13 |  |  |  |
| 51971477807 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api rate_limit` | 3 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-182` | 2 |  |  |  |
| 51971477807 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/issues` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `api search/issues` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 51971477807 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **51972136199#1** |  |  | 0 | 0 |  |  |
| **51972384348#1** |  |  | 33 | 0 | 18 | 1 |
| 51972384348 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51972384348 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 16 |  |  |  |
| 51972384348 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51972384348 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51972384348 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51972384348 | Atomaton Patrol / dashboard | `api graphql` | 9 |  |  |  |
| 51972384348 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51972712704#1** |  |  | 7 | 1 |  |  |
| 51972712704 | Atomaton Validate PR / validate | `api repos/:repo/commits/17676d9931d9e1395586bb14945ab04c7693f045/check-runs` | 2 |  |  |  |
| 51972712704 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51972712704 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51972712704 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51972712704 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51972712704 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51972611297#1** |  |  | 40 | 9 |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/commits/b21f0eb9a4bf8860d43e0934d02b3b3a31c1f45a/check-runs` | 3 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51972611297 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
