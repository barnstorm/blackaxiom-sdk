# Clones the BlackAxiom repositories beside this SDK, at the commits in RELEASE-MANIFEST.json.
# A folder that is already there is never changed.
param([switch]$Godot)
$ErrorActionPreference = 'Stop'
$sdk = Split-Path $PSScriptRoot -Parent
$workspace = Split-Path $sdk -Parent
$repositories = (Get-Content (Join-Path $sdk 'RELEASE-MANIFEST.json') -Raw | ConvertFrom-Json).repositories
foreach ($entry in $repositories.PSObject.Properties) {
    $name = $entry.Name
    $want = $entry.Value.commit
    if ($name -eq 'blackaxiom-godot' -and -not $Godot) { continue }
    $folder = Join-Path $workspace $name
    if (Test-Path $folder) {
        $prefix = git -C $folder rev-parse --show-prefix
        if ($LASTEXITCODE -ne 0 -or $prefix) { throw "$folder is not a Git checkout root. Left untouched. Use a fresh workspace." }
        $have = git -C $folder rev-parse HEAD
        if ($LASTEXITCODE -ne 0 -or $have -ne $want) { throw "$name is at $have. Expected $want. Left untouched. Use a fresh workspace." }
        $changes = git -C $folder status --porcelain
        if ($LASTEXITCODE -ne 0 -or $changes) { throw "$name has local changes or could not be inspected. Left untouched. Use a fresh workspace." }
        Write-Output "$name is there, at the manifest's commit"
        continue
    }
    git clone --quiet $entry.Value.remote $folder
    if ($LASTEXITCODE -ne 0) { throw "could not clone $name" }
    git -C $folder -c advice.detachedHead=false checkout --quiet $want
    if ($LASTEXITCODE -ne 0) { throw "$name has no commit $want" }
    Write-Output "$name cloned at $want"
}
