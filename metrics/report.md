# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-25.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 122 | 0% | 33 | 692 | 4 | 8.0 |
| Last 30 days | 276 | 0% | 28 | 1,414 | 6 | 6.6 |
| Last year | 276 | 0% | 28 | 1,414 | 6 | 6.6 |
| All time | 276 | 0% | 28 | 1,414 | 6 | 6.6 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 276 |

## Last 7 days

47 sessions.

**Ran to an end without a report:** 10 of 47 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**27,550,453 tokens** over 74 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.5% of that prompt was served from cache**, over the 72 of 74 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 289,707 | 814,611 | 1,652,864 | 1,652,864 | 27,550,453 |
| messages per session | 36 | 131 | 164 | 164 | 2,378 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 18 | 38.3% |
| `reviewer` | 14 | 29.8% |
| `engineer` | 12 | 25.5% |
| `architect` | 3 | 6.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 264 | 6 | 4 | 2.3% |
| `read` | 117 | 2 | 0 | 1.7% |
| `grep` | 82 | 4 | 0 | 4.9% |
| `fetch` | 43 | 5 | 0 | 11.6% |
| `edit` | 33 | 0 | 0 | 0% |
| `commit_and_push` | 31 | 0 | 0 | 0% |
| `get_issue` | 28 | 0 | 0 | 0% |
| `check_merge_readiness` | 27 | 0 | 0 | 0% |
| `create_pr` | 25 | 6 | 0 | 24% |
| `load_skill` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `list` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 11 | 2 | 0 | 18.2% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 3 | 0 | 27.3% |
| `update_pr` | 11 | 2 | 0 | 18.2% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `get_workflow_run` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 9 | 0 | 0 | 0% |
| `search_public_issues` | 8 | 6 | 0 | 75% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `glob` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_check_runs` | 5 | 1 | 0 | 20% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 128 | 48.5% |
| `edit` | 66 | 25% |
| `open` | 41 | 15.5% |
| `search` | 15 | 5.7% |
| `verify` | 14 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 15 | 68.2% |
| `object-design` | 3 | 13.6% |
| `testing` | 3 | 13.6% |
| `web-search` | 1 | 4.5% |

## Last 30 days

130 sessions.

**Ran to an end without a report:** 15 of 130 sessions whose last run the core recorded as `completed` — 11.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,468,487 tokens** over 148 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 145 of 148 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 47,468,487 |
| messages per session | 28 | 96 | 164 | 191 | 5,424 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 38.5% |
| `engineer` | 44 | 33.8% |
| `atomaton` | 31 | 23.8% |
| `architect` | 5 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 695 | 30 | 11 | 4.3% |
| `read` | 285 | 9 | 1 | 3.2% |
| `grep` | 174 | 6 | 0 | 3.4% |
| `edit` | 128 | 5 | 0 | 3.9% |
| `create_pr` | 89 | 30 | 0 | 33.7% |
| `commit_and_push` | 76 | 3 | 0 | 3.9% |
| `check_merge_readiness` | 74 | 0 | 0 | 0% |
| `fetch` | 53 | 6 | 0 | 11.3% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 48 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 24 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `list` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `search_public_issues` | 8 | 6 | 0 | 75% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 361 | 51.9% |
| `edit` | 166 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 16 | 66.7% |
| `object-design` | 3 | 12.5% |
| `testing` | 3 | 12.5% |
| `pipeline-setup` | 1 | 4.2% |
| `web-search` | 1 | 4.2% |

## Last year

130 sessions.

**Ran to an end without a report:** 15 of 130 sessions whose last run the core recorded as `completed` — 11.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,468,487 tokens** over 148 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 145 of 148 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 47,468,487 |
| messages per session | 28 | 96 | 164 | 191 | 5,424 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 38.5% |
| `engineer` | 44 | 33.8% |
| `atomaton` | 31 | 23.8% |
| `architect` | 5 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 695 | 30 | 11 | 4.3% |
| `read` | 285 | 9 | 1 | 3.2% |
| `grep` | 174 | 6 | 0 | 3.4% |
| `edit` | 128 | 5 | 0 | 3.9% |
| `create_pr` | 89 | 30 | 0 | 33.7% |
| `commit_and_push` | 76 | 3 | 0 | 3.9% |
| `check_merge_readiness` | 74 | 0 | 0 | 0% |
| `fetch` | 53 | 6 | 0 | 11.3% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 48 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 24 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `list` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `search_public_issues` | 8 | 6 | 0 | 75% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 361 | 51.9% |
| `edit` | 166 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 16 | 66.7% |
| `object-design` | 3 | 12.5% |
| `testing` | 3 | 12.5% |
| `pipeline-setup` | 1 | 4.2% |
| `web-search` | 1 | 4.2% |

## All time

130 sessions.

**Ran to an end without a report:** 15 of 130 sessions whose last run the core recorded as `completed` — 11.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,468,487 tokens** over 148 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.4% of that prompt was served from cache**, over the 145 of 148 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 218,472 | 663,167 | 1,652,864 | 1,992,511 | 47,468,487 |
| messages per session | 28 | 96 | 164 | 191 | 5,424 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 38.5% |
| `engineer` | 44 | 33.8% |
| `atomaton` | 31 | 23.8% |
| `architect` | 5 | 3.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 695 | 30 | 11 | 4.3% |
| `read` | 285 | 9 | 1 | 3.2% |
| `grep` | 174 | 6 | 0 | 3.4% |
| `edit` | 128 | 5 | 0 | 3.9% |
| `create_pr` | 89 | 30 | 0 | 33.7% |
| `commit_and_push` | 76 | 3 | 0 | 3.9% |
| `check_merge_readiness` | 74 | 0 | 0 | 0% |
| `fetch` | 53 | 6 | 0 | 11.3% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 48 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 25 | 2 | 0 | 8% |
| `load_skill` | 24 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 20 | 5 | 0 | 25% |
| `list` | 19 | 0 | 0 | 0% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_base_into_branch` | 17 | 3 | 0 | 17.6% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `update_pr` | 13 | 2 | 0 | 15.4% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `get_workflow_run` | 12 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `get_check_runs` | 8 | 1 | 0 | 12.5% |
| `search_public_issues` | 8 | 6 | 0 | 75% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 1 | 0 | 20% |
| `search_code` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `edit_sub_issue_body` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `sync_branch` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 361 | 51.9% |
| `edit` | 166 | 23.9% |
| `open` | 79 | 11.4% |
| `verify` | 47 | 6.8% |
| `search` | 42 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 16 | 66.7% |
| `object-design` | 3 | 12.5% |
| `testing` | 3 | 12.5% |
| `pipeline-setup` | 1 | 4.2% |
| `web-search` | 1 | 4.2% |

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
| `atomaton-github-mcp/merge_pr` | 1 | 24 | 24.0 | `api repos/:repo/issues/:n/comments` 6, `api graphql` 4, `api repos/:repo/issues/:n` 2, `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/git/refs/heads/atomaton/issue-164` 1, `api repos/:repo/pulls` 1, `api repos/:repo/pulls/:n/files` 1, `api repos/:repo/rules/branches/main` 1, `pr merge` 1, `pr view` 1, `workflow run` 1 |
| `atomaton-github-mcp/create_pr` | 1 | 12 | 12.0 | `api repos/:repo/issues/:n/comments` 3, `api graphql` 1, `api repos/:repo/collaborators` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/issues/comments/:n` 1, `api repos/:repo/pulls/:n/files` 1, `issue comment` 1, `pr create` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/check_merge_readiness` | 1 | 9 | 9.0 | `api graphql` 1, `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1, `api repos/:repo/commits/0389453c08b9056909db322cb129031838df6438/check-runs` 1, `api repos/:repo/compare/main...0389453c08b9056909db322cb129031838df6438` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `api repos/:repo/rules/branches/main` 1, `pr view` 1 |
| `atomaton-github-mcp/request_close_issue` | 1 | 7 | 7.0 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `issue comment` 1, `issue view` 1 |
| `atomaton-github-mcp/commit_and_push` | 1 | 3 | 3.0 | `api graphql` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-164` 1, `pr list` 1 |
| `atomaton-files-mcp/read` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 2 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 61 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 21 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api graphql` | 8 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Validate PR** | (all) | 22 |
| Atomaton Validate PR | `api repos/:repo/commits/86f48ac733da3899d375e62b4a2650d72d07814e/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Validate PR | `pr view` | 3 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Manual Comment** | (all) | 12 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/86f48ac733da3899d375e62b4a2650d72d07814e/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton PR Entry** | (all) | 4 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton PR Entry | `pr view` | 1 |
| Atomaton PR Entry | `run list` | 1 |
| Atomaton PR Entry | `workflow run` | 1 |
| **Atomaton Check** | (all) | 0 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 106 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-25 11:00 | 3 | 87 | 16 | Atomaton Patrol: 85, Atomaton New Release: 2 |
| 2026-12-25 12:00 | 3 | 87 | 16 | Atomaton Patrol: 85, Atomaton New Release: 2 |
| 2026-12-25 13:00 | 10 | 194 | 22 | Atomaton Patrol: 100, Atomaton Validate PR: 58, Atomaton PR Closed: 7, Atomaton Deploy Entry: 0, Atomaton Update: 18, Atomaton Check: 7, Atomaton New Release: 4 |
| 2026-12-25 14:00 | 18 | 575 | 100 | Atomaton Patrol: 105, Atomaton Validate PR: 104, Atomaton PR Closed: 7, Atomaton Manual Comment: 99, Atomaton Sub-Issue Closed: 18, Atomaton Check: 13, Atomaton Runner: 211, Atomaton Deploy Entry: 0, Atomaton Update: 16, Atomaton New Release: 2 |
| 2026-12-25 15:00 | 10 | 116 | 12 | Atomaton Patrol: 72, Atomaton Validate PR: 22, Atomaton PR Closed: 7, Atomaton Check: 7, Atomaton Deploy Entry: 0, Atomaton New Release: 2, Atomaton PR Entry: 6 |
| 2026-12-25 16:00 | 9 | 67 | 6 | Atomaton Validate PR: 22, Atomaton Check: 0, Atomaton Deploy Entry: 0, Atomaton PR Entry: 4, Atomaton Patrol: 22, Atomaton PR Closed: 7, Atomaton Manual Comment: 12 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-25 11:00 | 4979 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 12:00 | 4986 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 13:00 | 4937 / 5000 | 4987 / 5000 | 30 / 30 | 10 / 10 | 4919 / 5000 | 4937 / 5000 |
| 2026-12-25 14:00 | 4868 / 5000 | 4955 / 5000 | 30 / 30 | 10 / 10 | 4864 / 5000 | 4948 / 5000 |
| 2026-12-25 15:00 | 4865 / 5000 | 4953 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 16:00 | 4965 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51800247894#1** |  |  | 54 | 4 | 43 | 2 |
| 51800247894 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51800247894 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51800247894 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51800247894 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51800247894 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51800247894 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51800247894 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 30 |  |  |  |
| 51800247894 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51800247894 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51800247894 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51800247894 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51804050132#1** |  |  | 33 | 4 | 3 | 2 |
| 51804050132 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51804050132 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51804050132 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51804050132 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51804050132 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51804050132 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51804050132 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51804050132 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51804050132 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51804050132 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51804050132 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51804050132 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51804862123#1** |  |  | 0 | 0 |  |  |
| **51804855864#1** |  |  | 2 | 0 |  |  |
| 51804855864 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51804855864 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51804868109#1** |  |  | 6 | 0 |  |  |
| 51804868109 | Atomaton PR Entry / hand-off | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51804868109 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51804868109 | Atomaton PR Entry / hand-off | `issue comment` | 1 |  |  |  |
| 51804868109 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51804868109 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51804868109 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51804903392#1** |  |  | 9 | 1 |  |  |
| 51804903392 | Atomaton Validate PR / validate | `api repos/:repo/commits/4f2f8a25aafd89aacc028f06ee4f4523a3e5217c/check-runs` | 2 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51804903392 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51804993855#1** |  |  | 7 | 0 |  |  |
| 51804993855 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51804993855 | Atomaton Check / signal-validation | `api repos/:repo/commits/4f2f8a25aafd89aacc028f06ee4f4523a3e5217c/check-runs` | 1 |  |  |  |
| 51804993855 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51804993855 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51804993855 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51804993855 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51804993855 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51805507938#1** |  |  | 13 | 3 |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/commits/4f2f8a25aafd89aacc028f06ee4f4523a3e5217c/check-runs` | 2 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51805507938 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51806019685#1** |  |  | 7 | 0 |  |  |
| 51806019685 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51806019685 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51806019685 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51806019685 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/4f2f8a25aafd89aacc028f06ee4f4523a3e5217c/check-runs` | 1 |  |  |  |
| 51806019685 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51806019685 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51806019685 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| **51806020237#1** |  |  | 0 | 0 |  |  |
| **51807689661#1** |  |  | 39 | 4 | 34 | 2 |
| 51807689661 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51807689661 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51807689661 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51807689661 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51807689661 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51807689661 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51807689661 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 15 |  |  |  |
| 51807689661 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51807689661 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51807689661 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51807689661 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51811422157#1** |  |  | 0 | 0 |  |  |
| **51811427851#1** |  |  | 4 | 0 |  |  |
| 51811427851 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51811427851 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51811427851 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51811427851 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51811490810#1** |  |  | 9 | 1 |  |  |
| 51811490810 | Atomaton Validate PR / validate | `api repos/:repo/commits/86f48ac733da3899d375e62b4a2650d72d07814e/check-runs` | 2 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51811490810 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51811575220#1** |  |  | 0 | 0 |  |  |
| **51811602361#1** |  |  | 22 | 0 | 8 | 1 |
| 51811602361 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51811602361 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 6 |  |  |  |
| 51811602361 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51811602361 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51811602361 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51811602361 | Atomaton Patrol / dashboard | `api graphql` | 8 |  |  |  |
| 51811602361 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51812472654#1** |  |  | 13 | 3 |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/commits/86f48ac733da3899d375e62b4a2650d72d07814e/check-runs` | 2 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51812472654 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51812609194#1** |  |  | 7 | 0 |  |  |
| 51812609194 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51812609194 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51812609194 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51812609194 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/86f48ac733da3899d375e62b4a2650d72d07814e/check-runs` | 1 |  |  |  |
| 51812609194 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51812609194 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51812609194 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| **51813055655#1** |  |  | 2 | 0 |  |  |
| 51813055655 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51813055655 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51813392731#1** |  |  | 10 | 2 |  |  |
| 51813392731 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51813392731 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51813392731 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51813392731 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51813392731 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
