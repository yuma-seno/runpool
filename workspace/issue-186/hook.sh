#!/bin/sh
stop() {
  trap - EXIT
  printf '%s\n' "runpool: stopping this job: $1"
  kill -KILL "$PPID"
  exit 1
}
trap 'stop "the hook could not finish judging the job"' EXIT HUP INT TERM
head_is_ours() {
  [ -n "${GITHUB_REPOSITORY:-}" ] || stop "GITHUB_REPOSITORY is not set"
  [ -n "${GITHUB_EVENT_PATH:-}" ] || stop "GITHUB_EVENT_PATH is not set"
  head=$(jq -r "$1 // empty" "$GITHUB_EVENT_PATH") || stop "the event payload could not be read with jq"
  [ -n "$head" ] || stop "the event does not name the head repository"
  [ "$head" = "$GITHUB_REPOSITORY" ] || stop "the head repository is $head, not $GITHUB_REPOSITORY"
}
case "${GITHUB_EVENT_NAME:-}" in
  pull_request|pull_request_target|pull_request_review|pull_request_review_comment) head_is_ours .pull_request.head.repo.full_name ;;
  workflow_run) head_is_ours .workflow_run.head_repository.full_name ;;
  push|create|delete|release|deployment|deployment_status|merge_group|schedule|workflow_dispatch|repository_dispatch) ;;
  issues|issue_comment|discussion|discussion_comment) ;;
  *) stop "the event '${GITHUB_EVENT_NAME:-}' is not one runpool lets through" ;;
esac
trap - EXIT HUP INT TERM
if [ -e '/tmp/runpool-cache-unredirected' ]; then
  echo "::warning::runpool: the runner no longer contains ACTIONS_RESULTS_URL, so actions/cache cannot reach the pool cache server"
fi
