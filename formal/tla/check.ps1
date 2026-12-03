param([Parameter(Mandatory=$true)][string]$TlcJar)
$ErrorActionPreference = 'Stop'
$jar = (Resolve-Path -LiteralPath $TlcJar).Path
Push-Location $PSScriptRoot
try {
    foreach ($case in @('safety', 'liveness')) {
        & java -cp $jar tlc2.TLC -workers 1 -cleanup -config "$case.cfg" AutoLock.tla
        if ($LASTEXITCODE -ne 0) {
            throw "$case returned $LASTEXITCODE"
        }
        Write-Host "$case passed"
    }
} finally { Pop-Location }
