# Signs one file with Azure Artifact Signing. Tauri runs this for the app, the
# installer and the uninstaller. Only the release workflow can use it, because it
# has to be signed in to Azure. Run with -Setup first, to download Microsoft's tools.
param(
    [string] $File,
    [switch] $Setup
)

$ErrorActionPreference = "Stop"

$tools = Join-Path ([IO.Path]::GetTempPath()) "sabiyomi-signing"
$metadata = Join-Path $tools "metadata.json"

if ($Setup) {
    # The same versions that Microsoft's own GitHub Action uses.
    nuget install Microsoft.Windows.SDK.BuildTools -Version 10.0.26100.4188 -OutputDirectory $tools -ExcludeVersion -NonInteractive
    if ($LASTEXITCODE -ne 0) { throw "Couldn't download SignTool." }
    nuget install Microsoft.ArtifactSigning.Client -Version 1.0.151 -OutputDirectory $tools -ExcludeVersion -NonInteractive
    if ($LASTEXITCODE -ne 0) { throw "Couldn't download the Artifact Signing client." }

    @{
        Endpoint               = "https://eus.codesigning.azure.net"
        CodeSigningAccountName = "aarondyejr"
        CertificateProfileName = "sabiyomi"
        # Only leaves the Azure CLI, which the workflow signs in to. Trying the others is slow.
        ExcludeCredentials     = @(
            "EnvironmentCredential", "ManagedIdentityCredential", "WorkloadIdentityCredential",
            "SharedTokenCacheCredential", "VisualStudioCredential", "VisualStudioCodeCredential",
            "AzurePowerShellCredential", "AzureDeveloperCliCredential", "InteractiveBrowserCredential"
        )
    } | ConvertTo-Json | Set-Content $metadata
    return
}

function Find-Tool([string] $package, [string] $name) {
    $found = Get-ChildItem (Join-Path $tools $package) -Recurse -Filter $name |
        Where-Object { $_.Directory.Name -eq "x64" } | Select-Object -First 1
    if (-not $found) { throw "Can't find $name. Run this with -Setup first." }
    $found.FullName
}

$signtool = Find-Tool "Microsoft.Windows.SDK.BuildTools" "signtool.exe"
$dlib = Find-Tool "Microsoft.ArtifactSigning.Client" "Azure.CodeSigning.Dlib.dll"

# The certificate only lasts three days. The timestamp keeps signatures valid after that.
for ($try = 1; $try -le 3; $try++) {
    & $signtool sign /v /fd SHA256 /tr "http://timestamp.acs.microsoft.com" /td SHA256 /d "Sabiyomi" /du "https://github.com/aarondyejr/sabiyomi" /dlib $dlib /dmdf $metadata $File
    if ($LASTEXITCODE -eq 0) { exit 0 }
    if ($try -lt 3) { Start-Sleep -Seconds (10 * $try) }
}

Write-Error "Couldn't sign $File."
exit 1
