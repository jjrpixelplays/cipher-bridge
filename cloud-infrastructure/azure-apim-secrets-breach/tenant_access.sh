# tenant_access.sh - turn OFF the legacy direct Management REST API
SUB=$(az account show --query id -o tsv)
RG=my-rg; APIM=my-apim; VER=2022-08-01
URL="https://management.azure.com/subscriptions/$SUB/resourceGroups/$RG"
URL="$URL/providers/Microsoft.ApiManagement/service/$APIM/tenant/access"

# 1. Check it: "enabled": true means the legacy endpoint is ON
az rest --method get --url "$URL?api-version=$VER" --query properties

# 2. Disable it (same as Portal > Management API > Enable: No)
az rest --method patch --url "$URL?api-version=$VER" \
  --headers "If-Match=*" --body '{"properties":{"enabled":false}}'

# 3. Rotate the tenant access keys that signed its SAS tokens
for k in regeneratePrimaryKey regenerateSecondaryKey; do
  az rest --method post --url "$URL/$k?api-version=$VER"
done
