# Clones the BlackAxiom repositories beside this SDK, at the commits in RELEASE-MANIFEST.json.
# A folder that is already there is never changed.
param([switch]$Godot, [switch]$Sigil)
$ErrorActionPreference = 'Stop'
$sdk = Split-Path $PSScriptRoot -Parent
$workspace = Split-Path $sdk -Parent
$repositories = (Get-Content (Join-Path $sdk 'RELEASE-MANIFEST.json') -Raw | ConvertFrom-Json).repositories
foreach ($entry in $repositories.PSObject.Properties) {
    $name = $entry.Name
    $want = $entry.Value.commit
    if ($name -eq 'blackaxiom-godot' -and -not $Godot) { continue }
    if ($name -eq 'blackaxiom-sigil' -and -not $Sigil) { continue }
    $folder = Join-Path $workspace $name
    if (Test-Path $folder) {
        $have = git -C $folder rev-parse HEAD
        if ($have -eq $want) { Write-Output "$name is there, at the manifest's commit" }
        else { Write-Output "$name is there, at $have. The manifest names $want. Left as it is." }
        continue
    }
    git clone --quiet $entry.Value.remote $folder
    if ($LASTEXITCODE -ne 0) { throw "could not clone $name" }
    git -C $folder -c advice.detachedHead=false checkout --quiet $want
    if ($LASTEXITCODE -ne 0) { throw "$name has no commit $want" }
    Write-Output "$name cloned at $want"
}
