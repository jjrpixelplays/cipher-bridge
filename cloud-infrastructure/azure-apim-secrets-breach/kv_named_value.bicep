// The secret lives in Key Vault; APIM keeps only a reference to it
param apimName string
// e.g. https://<vault>.vault.azure.net/secrets/backend-key
param secretUri string

resource apim 'Microsoft.ApiManagement/service@2022-08-01' existing = {
  name: apimName
  resource backendKey 'namedValues' = {
    name: 'backend-key'
    properties: {
      displayName: 'backend-key'
      secret: true
      keyVault: {
        secretIdentifier: secretUri  // versionless URI = auto-refresh
      }                              // no identityClientId = system MI
    }
  }
}
// APIM's identity needs "Key Vault Secrets User" on that vault
