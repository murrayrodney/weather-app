#!/usr/bin/env bash
# One-time: save the runbook's personal values to 1Password, so `. ops/prod.env` sets them in every terminal.
#   1. "Weather Runbook": the STATION_* values and their owner's MY_EMAIL and MY_NAME, read from the local stack
#      (Compose project `weather`, read-only). They are shown for you to check before anything is written.
#   2. "AWN Application Key": the PRODUCTION Ambient application key, typed at a hidden prompt (the local stack's
#      key is a development key and is not used).
# An item that already exists is left alone. Nothing is written to disk. Usage: . ops/prod.env && ops/local/make-runbook-item.sh
set -euo pipefail
: "${OP_VAULT:?run '. ops/prod.env' first}"
runbook="Weather Runbook"
awn="AWN Application Key"

exists() { op item get "$1" --vault "$OP_VAULT" >/dev/null 2>&1; }
q() { docker compose -p weather exec -T db psql -U postgres -v ON_ERROR_STOP=1 -tA -F $'\t' -c "$1"; }

if exists "$runbook"; then
  echo "'$runbook' already exists in $OP_VAULT: left unchanged (edit it in 1Password)."
else
  station="$(q "select name, mac, lat, lon, timezone, std_utc_offset_minutes from app.stations")"
  [ "$(grep -c . <<<"$station")" = 1 ] || { echo "expected exactly one station in the local stack" >&2; exit 1; }
  # you = the station's owner
  me="$(q "select au.email, u.display_name from app.stations s join app.users u on u.id = s.owner_id join auth.users au on au.id = u.id")"
  IFS=$'\t' read -r s_name s_mac s_lat s_lon s_tz s_off <<<"$station"
  IFS=$'\t' read -r my_email my_name <<<"$me"
  printf '  %-20s %s\n' my_email "$my_email" my_name "$my_name" station_name "$s_name" station_mac "$s_mac" \
    station_lat "$s_lat" station_lon "$s_lon" station_tz "$s_tz" station_std_offset "$s_off"
  read -r -p "Save these to '$runbook' in vault $OP_VAULT? [y/N] " ok
  [ "$ok" = y ] || { echo "nothing saved"; exit 1; }
  jq -n --arg title "$runbook" --arg my_email "$my_email" --arg my_name "$my_name" --arg station_name "$s_name" \
    --arg station_mac "$s_mac" --arg station_lat "$s_lat" --arg station_lon "$s_lon" --arg station_tz "$s_tz" \
    --arg station_std_offset "$s_off" '
    {title: $title, category: "SECURE_NOTE",
     fields: ($ARGS.named | del(.title) | to_entries | map({label: .key, type: "STRING", value: .value}))}' \
    | op item create --vault "$OP_VAULT" - >/dev/null
  echo "saved '$runbook'"
fi

if exists "$awn"; then
  echo "'$awn' already exists in $OP_VAULT: left unchanged."
else
  read -rs -p "Production AWN application key (hidden; Enter alone skips): " key; echo
  [ -n "$key" ] || { echo "skipped '$awn'"; exit 0; }
  # passed through the environment, not argv, so it never shows in the process list
  AWN_KEY="$key" jq -n --arg title "$awn" '
    {title: $title, category: "PASSWORD",
     fields: [{id: "password", type: "CONCEALED", purpose: "PASSWORD", label: "password", value: env.AWN_KEY}]}' \
    | op item create --vault "$OP_VAULT" - >/dev/null
  unset key
  echo "saved '$awn'"
fi
