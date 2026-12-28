#!/usr/bin/env bash
# DEPLOY.md B1, after the CloudFormation deploy: create the backup uploader's access key and save it, with the
# bucket name, to the 1Password item "AWS Backup Uploader". AWS shows the secret only once; it goes from the
# AWS CLI to 1Password through pipes, so it is never printed, written to disk or put in a command's arguments.
# Refuses to run if the item already exists. Usage: . ops/prod.env && ops/backup/make-uploader-key.sh
set -euo pipefail
: "${OP_VAULT:?run '. ops/prod.env' first}"
item="AWS Backup Uploader"
user="integrated-awn-weather-backup-uploader"

# `item list` (not `item get`) so that a 1Password failure stops here, before any key is made
items="$(op item list --vault "$OP_VAULT" --format json)"
if jq -e --arg title "$item" 'any(.[]; .title == $title)' >/dev/null <<<"$items"; then
  echo "'$item' already exists in $OP_VAULT: no key created." >&2
  exit 1
fi

bucket="$(aws cloudformation describe-stacks --region us-west-2 --stack-name famweather \
  --query "Stacks[0].Outputs[?OutputKey=='BucketName'].OutputValue" --output text)"

key="$(aws iam create-access-key --user-name "$user" --output json)"

# printf is a shell builtin: the secret does not show in the process list (and, unlike <<<, is not a temp file)
if ! printf '%s' "$key" | jq --arg title "$item" --arg bucket "$bucket" '
    {title: $title, category: "SECURE_NOTE",
     fields: [
       {label: "access_key_id", type: "STRING", value: .AccessKey.AccessKeyId},
       {label: "secret_access_key", type: "CONCEALED", value: .AccessKey.SecretAccessKey},
       {label: "bucket", type: "STRING", value: $bucket}]}' \
  | op item create --vault "$OP_VAULT" - >/dev/null; then
  id="$(printf '%s' "$key" | jq -r .AccessKey.AccessKeyId)"
  echo "Could not save to 1Password, and the secret cannot be shown again. Delete the key, then run this again:" >&2
  echo "  aws iam delete-access-key --user-name $user --access-key-id $id" >&2
  exit 1
fi
echo "saved '$item' in $OP_VAULT"
