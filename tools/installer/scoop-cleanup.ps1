# Scoop writes its install receipt after post_install returns.
$ErrorActionPreference = 'Stop'
$versionDir = Get-Item -LiteralPath $PSScriptRoot
$appDir = $versionDir.Parent
if ($appDir.Name -ne 'hibi-ai' -or $appDir.Parent.Name -ne 'apps' -or
    $versionDir.Name -notmatch '^\d+\.\d+\.\d+$' -or
    ($versionDir.Attributes -band [IO.FileAttributes]::ReparsePoint)) { return }
$version = [version]$versionDir.Name

function Read-Receipt($directory, $kind) {
    foreach ($name in @("scoop-$kind.json", "$kind.json")) {
        $file = Join-Path $directory $name
        if (Test-Path -LiteralPath $file -PathType Leaf) {
            try { return (Get-Content -Raw -LiteralPath $file | ConvertFrom-Json) }
            catch { return $null }
        }
    }
}

$homepage = 'https://github.com/devsepnine/hibi_ai'
function Is-InstalledHibi($directory, $expected) {
    $manifest = Read-Receipt $directory 'manifest'
    $install = Read-Receipt $directory 'install'
    return ($manifest.homepage -eq $homepage -and $manifest.version -eq $expected -and $install.architecture)
}

$deadline = [DateTime]::UtcNow.AddSeconds(60)
while (!(Is-InstalledHibi $versionDir.FullName $versionDir.Name)) {
    if ([DateTime]::UtcNow -ge $deadline) { return }
    Start-Sleep -Milliseconds 250
}
if ((& (Join-Path $versionDir.FullName 'hibi.exe') --version) -ne "hibi v$version (Config Installer)" -or $LASTEXITCODE -ne 0) { return }

foreach ($old in Get-ChildItem -LiteralPath $appDir.FullName -Directory) {
    if ($old.Name -notmatch '^(\d+\.\d+\.\d+)(-beta\.\d+)?$' -or
        ($old.Attributes -band [IO.FileAttributes]::ReparsePoint)) { continue }
    $oldVersion = $null
    if (![version]::TryParse($Matches[1], [ref]$oldVersion)) { continue }
    if ($oldVersion -gt $version -or ($oldVersion -eq $version -and !$Matches[2])) { continue }
    if (!(Is-InstalledHibi $old.FullName $old.Name)) { continue }
    $current = Join-Path $appDir.FullName 'current'
    if (!(Is-InstalledHibi $current $versionDir.Name)) { return }
    # Directory.Delete removes nested reparse points without recursing into their targets.
    [IO.Directory]::Delete($old.FullName, $true)
}
