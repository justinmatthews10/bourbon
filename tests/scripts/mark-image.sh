#!/usr/bin/env bash
# Tests bin/mark-image with a stand-in for gcloud, so nothing leaves this computer.
# Like the real one, the stand-in can't add a label that exists: gcloud would delete it first, and the deploy accounts may not.
set -euo pipefail
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
cat > "$work/bin/gcloud" <<'FAKE'
#!/usr/bin/env bash
[[ -z "${GOOGLE_DOWN:-}" ]] || { echo "ERROR: UNAVAILABLE" >&2; exit 1; }
case "$*" in
    "artifacts docker tags list example.dev/app "*) cat "$LABELS" ;;
    "artifacts docker tags add example.dev/app@"*" example.dev/app:"*)
        [[ -z "${ADD_FAILS:-}" ]] || { echo "ERROR: PERMISSION_DENIED" >&2; exit 1; }
        label=${6#*:}
        if cut -f1 "$LABELS" | grep -qxF "$label"; then echo "ERROR: tags.delete denied" >&2; exit 1; fi
        printf '%s\t%s\n' "$label" "${5#*@}" >> "$LABELS" ;;
    *) echo "unexpected: gcloud $*" >&2; exit 1 ;;
esac
FAKE
chmod +x "$work/bin/gcloud"
export PATH="$work/bin:$PATH" LABELS="$work/labels"

a=example.dev/app@sha256:aaa b=example.dev/app@sha256:bbb
failed=0
start() { test_name=$1; printf '%s\n' "${@:2}" | sed '/^$/d' | tr ' ' '\t' > "$LABELS"; }
expect() { # exit code, text in the output, labels afterwards; then the command
    local want=$1 text=$2 labels=$3 got=0 out; shift 3
    out=$("$@" 2>&1) || got=$?
    if [[ $got == "$want" && "$out" == *"$text"* && "$(tr '\t\n' ' ,' < "$LABELS")" == "$labels" ]]; then
        echo "✔ $test_name"
    else
        echo "✘ $test_name (exit $got): $out"; tr '\t' ' ' < "$LABELS"; failed=1
    fi
}

start "a new label is added"
expect 0 "production-1 added" "production-1 sha256:aaa," bin/mark-image "$a" production-1

start "the same update twice stays green" "production-1 sha256:aaa"
expect 0 "already on this image" "production-1 sha256:aaa," bin/mark-image "$a" production-1

start "a label on another image is an error and doesn't move" "production-1 sha256:aaa"
expect 1 "another image" "production-1 sha256:aaa," bin/mark-image "$b" production-1

start "a staging re-run that built a new image keeps the first label" "staging-ok-1 sha256:aaa"
expect 0 "::warning::" "staging-ok-1 sha256:aaa," bin/mark-image "$b" staging-ok-1 --keep-first

start "a longer label or the old production label is not mistaken for this one" "production sha256:aaa" "production-12 sha256:aaa"
expect 0 "added" "production sha256:aaa,production-12 sha256:aaa,production-1 sha256:bbb," bin/mark-image "$b" production-1

start "going back to an older release moves nothing" "production-1 sha256:aaa" "production-2 sha256:bbb"
expect 0 "already on this image" "production-1 sha256:aaa,production-2 sha256:bbb," bin/mark-image "$a" production-1

start "an unreachable Google is an error, not a missing label" "production-1 sha256:aaa"
GOOGLE_DOWN=1 expect 1 "UNAVAILABLE" "production-1 sha256:aaa," bin/mark-image "$a" production-1

start "a refused label is an error"
ADD_FAILS=1 expect 1 "PERMISSION_DENIED" "" bin/mark-image "$a" production-1

start "an image without a digest is refused"
expect 1 "usage" "" bin/mark-image example.dev/app:latest production-1

exit "$failed"
