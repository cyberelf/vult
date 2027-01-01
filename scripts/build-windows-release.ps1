#Requires -Version 7.0
# Build locally. Publishing is a separate step so a failed check never changes GitHub.
[CmdletBinding()]
param(
    [string]$KeyPath = (Join-Path $HOME '.tauri/vult-updater.key.dpapi'),
    [string]$Notes
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $config = Get-Content tauri.conf.json -Raw | ConvertFrom-Json
    $version = $config.version
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or $version -ne (Get-Content VERSION -Raw).Trim()) {
        throw 'Use the same stable version in VERSION and tauri.conf.json.'
    }
    if (-not $Notes) {
        $changelog = Get-Content CHANGELOG.md -Raw
        $section = "(?ms)^## \[" + [regex]::Escape($version) + "\][^\n]*\n(.+?)(?=^## |\z)"
        $Notes = [regex]::Match($changelog, $section).Groups[1].Value.Trim()
        $Notes = $Notes -replace '(?m)^### ', ''
    }
    if (-not $Notes) { throw 'Missing release notes. Update CHANGELOG.md or pass -Notes.' }
    if ((Get-Content -LiteralPath "$KeyPath.pub" -Raw).Trim() -cne $config.plugins.updater.pubkey) {
        throw 'The signing key does not match the public key embedded in Vult.'
    }
    $cli = (Resolve-Path 'ui-sveltekit/node_modules/@tauri-apps/cli/tauri.js').Path
    $node = (Get-Command node -CommandType Application).Source
    & $node $cli build --ci --bundles nsis,msi -- --locked
    if ($LASTEXITCODE) { throw 'Tauri build failed.' }

    $packages = [ordered]@{
        'windows-x86_64-msi'  = "msi/Vult_${version}_x64_en-US.msi"
        'windows-x86_64-nsis' = "nsis/Vult_${version}_x64-setup.exe"
    }
    $dir = (New-Item -ItemType Directory -Force -Path "dist/v$version").FullName
    $platforms = [ordered]@{}
    $sums = foreach ($entry in $packages.GetEnumerator()) {
        $source = Get-Item -LiteralPath (Join-Path 'target/release/bundle' $entry.Value)
        $file = Join-Path $dir $source.Name
        Copy-Item -LiteralPath $source.FullName -Destination $file -Force

        # Only the signer receives the key. Neither npm nor Cargo builds inherit it.
        $start = [Diagnostics.ProcessStartInfo]::new($node)
        $start.UseShellExecute = $false
        $start.RedirectStandardInput = $true
        $start.CreateNoWindow = $true
        foreach ($arg in @($cli, 'signer', 'sign', '--app-version', $version, $file)) {
            $start.ArgumentList.Add($arg)
        }
        $bytes = [Security.Cryptography.ProtectedData]::Unprotect(
            [IO.File]::ReadAllBytes($KeyPath), $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
        try {
            $start.Environment['TAURI_SIGNING_PRIVATE_KEY'] = [Text.Encoding]::UTF8.GetString($bytes)
            $start.Environment['TAURI_SIGNING_PRIVATE_KEY_PASSWORD'] = ''
            $signer = [Diagnostics.Process]::Start($start)
        } finally {
            [Array]::Clear($bytes, 0, $bytes.Length)
            $null = $start.Environment.Remove('TAURI_SIGNING_PRIVATE_KEY')
        }
        $signer.StandardInput.Close()
        $signer.WaitForExit()
        if ($signer.ExitCode) { throw "Signing failed for $($source.Name)." }
        $signer.Dispose()
        $platforms[$entry.Key] = @{
            url = "https://github.com/cyberelf/vult/releases/download/v$version/$($source.Name)"
            signature = (Get-Content -LiteralPath "$file.sig" -Raw).Trim()
        }
        (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $source.Name
    }
    $sums | Set-Content -LiteralPath "$dir/SHA256SUMS.txt" -Encoding ascii
    [ordered]@{
        version = $version
        notes = $Notes
        pub_date = [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
        platforms = $platforms
    } | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath "$dir/latest.json" -Encoding utf8NoBOM

    $env:VULT_RELEASE_DIR = $dir
    cargo test --locked --features gui --lib gui::updates::tests::verify_windows_release -- --ignored --exact
    if ($LASTEXITCODE) { throw 'Updater verification failed. Do not publish these files.' }
    Write-Host "Verified Windows release assets in $dir"
} finally {
    Remove-Item Env:VULT_RELEASE_DIR -ErrorAction SilentlyContinue
    Pop-Location
}
