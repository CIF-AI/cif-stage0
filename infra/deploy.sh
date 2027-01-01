#!/bin/sh
# Publish site/ to learning.thexi.dev. Stops if the plan does anything but update the page.
set -eu
cd "$(dirname "$0")"
TF_VAR_api_token="$(security find-generic-password -s cif-learning-deploy-cf-token -w)"; export TF_VAR_api_token
trap 'rm -f go.tfplan' EXIT
terraform init -input=false -no-color -backend-config="path=$HOME/.local/state/cif-learning/terraform.tfstate" >/dev/null
terraform validate -no-color >/dev/null
terraform plan -input=false -no-color -out=go.tfplan | grep -E '^  # |^Plan|^No changes' || true
terraform show -json go.tfplan | python3 -c "
import json,sys
c=[(r['address'],r['change']['actions']) for r in json.load(sys.stdin).get('resource_changes',[]) if r['change']['actions']!=['no-op']]
ok=all(a==['update'] and n=='cloudflare_workers_script.site' for n,a in c)
sys.exit(0 if ok else 'Stopped, unexpected changes: %s' % c)"
terraform apply -input=false -no-color go.tfplan | grep -E 'Apply complete|Error'
