#!/usr/bin/env bash
# backup          dump the database, upload it, then prove it by restoring the uploaded copy
# backup drill    restore the newest uploaded backup, without making a new one
#
# Needs DATABASE_URL, S3_BUCKET, S3_ENDPOINT, S3_ACCESS_KEY_ID and S3_SECRET_ACCESS_KEY.
# Old backups are removed by the bucket's own rule, so this job never deletes anything.
set -euo pipefail
# Cloud Run puts the keys of the backup account here (bin/setup-secrets).
if [[ -f /secrets/env ]]; then set -a; source /secrets/env; set +a; fi

folder="r2:$S3_BUCKET/backups"
export RCLONE_CONFIG=/dev/null RCLONE_CONFIG_R2_TYPE=s3 RCLONE_CONFIG_R2_PROVIDER="${S3_PROVIDER:-Cloudflare}"
export RCLONE_CONFIG_R2_ENDPOINT="$S3_ENDPOINT" RCLONE_CONFIG_R2_REGION=auto RCLONE_CONFIG_R2_NO_CHECK_BUCKET=true
export RCLONE_CONFIG_R2_ACCESS_KEY_ID="$S3_ACCESS_KEY_ID" RCLONE_CONFIG_R2_SECRET_ACCESS_KEY="$S3_SECRET_ACCESS_KEY"

work=$(mktemp -d)
stop() { pg_ctl -D "$work/pg" -m immediate stop >/dev/null 2>&1 || true; rm -rf "$work"; }
trap stop EXIT
fail() { echo "✘ $*" >&2; exit 1; }

# One line per table: "schema.table rows". Logins and cache are left out of backups on purpose:
# restoring one must not bring back a login that was ended since.
count_rows="select table_schema || '.' || table_name || ' ' ||
    (xpath('/row/c/text()', query_to_xml(format('select count(*) as c from %I.%I', table_schema, table_name), false, true, '')))[1]::text
  from information_schema.tables
  where table_type = 'BASE TABLE' and table_schema not in ('pg_catalog', 'information_schema')
    and table_name not in ('sessions', 'api_tokens', 'cache', 'cache_locks')
  order by 1;"

restore() { # file → prints the row counts found after restoring it into an empty server
    initdb -D "$work/pg" -U postgres --auth=trust >"$work/initdb.log" 2>&1 || { cat "$work/initdb.log" >&2; fail "initdb"; }
    pg_ctl -D "$work/pg" -o "-c listen_addresses='' -k $work" -l "$work/pg.log" -w start >/dev/null
    createdb -h "$work" -U postgres restored
    pg_restore -h "$work" -U postgres -d restored --no-owner --no-acl --exit-on-error "$1" || fail "the backup does not restore"
    psql -h "$work" -U postgres -d restored -qAtX -v ON_ERROR_STOP=1 -c "$count_rows"
}

if [[ "${1:-}" == drill ]]; then
    newest=$(rclone lsf "$folder" --include 'bourbon-*.dump' | sort | tail -1)
    [[ -n "$newest" ]] || fail "there are no backups"
    rclone copyto "$folder/$newest" "$work/copy.dump"
    counts=$(restore "$work/copy.dump")
    echo "✔ $newest restores ($(grep -c . <<<"$counts" || true) tables)"
    echo "$counts"
    exit 0
fi

# Neon's pooler can't serve pg_dump, so talk to the database directly.
url=${DATABASE_URL/-pooler./.}
name="bourbon-$(date -u +%Y%m%dT%H%M%SZ).dump"

# Hold one snapshot open, so the dump and the row counts describe the same moment.
coproc DB { psql "$url" -qAtX -v ON_ERROR_STOP=1; }
echo "begin isolation level repeatable read read only; select pg_export_snapshot();" >&"${DB[1]}"
IFS= read -r -t 60 snapshot <&"${DB[0]}" || fail "can't reach the database"
pg_dump "$url" --format=custom --no-owner --no-acl --snapshot="$snapshot" \
    --exclude-table-data='*.sessions' --exclude-table-data='*.api_tokens' --exclude-table-data='*.cache' --exclude-table-data='*.cache_locks' \
    --file="$work/new.dump"
printf '%s\n' "$count_rows" "commit; select '--end--';" >&"${DB[1]}"
expected=""
while IFS= read -r -t 60 line <&"${DB[0]}" && [[ "$line" != "--end--" ]]; do expected+="$line"$'\n'; done
[[ "${line:-}" == "--end--" ]] || fail "couldn't count the rows"
expected=${expected%$'\n'}

rclone copyto "$work/new.dump" "$folder/$name"
rclone copyto "$folder/$name" "$work/copy.dump"
echo "✔ uploaded $name ($(wc -c <"$work/copy.dump" | tr -d ' ') bytes)"

actual=$(restore "$work/copy.dump")
[[ "$actual" == "$expected" ]] || { diff <(echo "$expected") <(echo "$actual") >&2 || true; fail "the restored copy differs from the database"; }
echo "✔ restored and matches: $(grep -c . <<<"$actual" || true) tables, $(awk '{n+=$2} END {print n+0}' <<<"$actual") rows"
