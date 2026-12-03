param([Parameter(Mandatory=$true)][string]$TlcJar)
$ErrorActionPreference = 'Stop'
$jar = (Resolve-Path -LiteralPath $TlcJar).Path
Push-Location $PSScriptRoot
try {
    foreach ($case in @('safety','liveness','legacy','race','race_fixed')) {
        $expected = switch ($case) { legacy {13} race {12} default {0} }
        & java -cp $jar tlc2.TLC -workers 1 -cleanup -config "$case.cfg" AutoLock.tla
        if ($LASTEXITCODE -ne $expected) {
            throw "$case returned $LASTEXITCODE; expected $expected"
        }
        Write-Host "$case matched expected exit $expected"
    }
} finally { Pop-Location }
