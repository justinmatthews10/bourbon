#!/usr/bin/env bash
# Stop hook: when code changed this turn, make sure it still compiles and type-checks.
# Exit 2 sends the errors back to Claude so it keeps working instead of saying "done".
cd "${CLAUDE_PROJECT_DIR:-$(git rev-parse --show-toplevel)}" || exit 0
input=$(cat)
# Don't loop: if this hook already blocked once this turn, let Claude stop.
[[ "$(jq -r '.stop_hook_active // false' <<<"$input")" == "true" ]] && exit 0
changed=$(git status --porcelain -- src tests database resources e2e Cargo.toml package.json 2>/dev/null)
[[ -z "$changed" ]] && exit 0
out=$( { cargo check --quiet --all-targets 2>&1 && npm run --silent types:check 2>&1; } )
if [[ $? -ne 0 ]]; then
    printf 'Stop hook: code changed but does not compile or type-check:\n%s\n' "$(tail -40 <<<"$out")" >&2
    exit 2
fi
exit 0
