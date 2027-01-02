param([Parameter(Mandatory=$true)][string]$TlcJar)
$ErrorActionPreference = 'Stop'
$jar = (Resolve-Path -LiteralPath $TlcJar).Path
Push-Location $PSScriptRoot
try {
    $models = [ordered]@{
        safety = 'AutoLock'
        liveness = 'AutoLock'
        'key-lifecycle' = 'KeyLifecycle'
        updater = 'Updater'
    }
    foreach ($case in $models.Keys) {
        $model = $models[$case]
        & java -XX:+UseParallelGC -cp $jar tlc2.TLC -workers 1 -cleanup -config "$case.cfg" "$model.tla"
        if ($LASTEXITCODE -ne 0) {
            throw "$case returned $LASTEXITCODE"
        }
        Write-Host "$case passed"
    }
} finally { Pop-Location }
