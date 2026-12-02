# apim_audit.py - every APIM instance, its tier, and secrets kept inline
import json, subprocess
# Classic tiers (v2 tiers end in "V2"); Microsoft says v2 isn't affected
CLASSIC = {"Developer", "Basic", "Standard", "Premium", "Consumption"}
def az(*args):
    out = subprocess.run(["az", *args, "-o", "json"], check=True,
                         capture_output=True, text=True).stdout
    return json.loads(out or "[]")

for svc in az("apim", "list"):                  # current subscription
    name, rg = svc["name"], svc["resourceGroup"]
    tier = svc["sku"]["name"]
    flag = "CLASSIC: rotate + hunt" if tier in CLASSIC else "v2"
    print(f"\n== {name} ({rg})  tier={tier}  [{flag}]")
    for nv in az("apim", "nv", "list", "-g", rg, "--service-name", name):
        if nv.get("secret"):
            kv = "Key Vault ref" if nv.get("keyVault") else "INLINE"
            print(f"   {nv['displayName']:<32} {kv}")
# Loop subscriptions with: az account set --subscription <id>
