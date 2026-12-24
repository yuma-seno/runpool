# Fetch a runpool release, check it against SHA256SUMS and hand over to `runpool install`.
# RUNPOOL_VERSION pins a tag (default: latest); RUNPOOL_RELEASE_URL replaces the download
# location with a directory or URL holding the archives and SHA256SUMS.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
if (-not [Environment]::Is64BitOperatingSystem) { throw 'runpool: no release for 32-bit Windows' }
$t = 'x86_64-pc-windows-msvc'
$rel = 'https://github.com/yuma-seno/runpool/releases'
$base = $env:RUNPOOL_RELEASE_URL
if (-not $base) { $base = if ($env:RUNPOOL_VERSION) { "$rel/download/$env:RUNPOOL_VERSION" } else { "$rel/latest/download" } }
$base = $base.TrimEnd('/', '\')
function Get-Asset($n, $to) {
    if ($base -match '^https?://') { Invoke-WebRequest -UseBasicParsing "$base/$n" -OutFile $to } else { Copy-Item (Join-Path $base $n) $to }
}
$tmp = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    Get-Asset 'SHA256SUMS' "$tmp\SHA256SUMS"
    $line = Get-Content "$tmp\SHA256SUMS" | Where-Object { $_ -match "runpool-.*-$t\.zip\s*$" } | Select-Object -First 1
    if (-not $line) { throw "runpool: SHA256SUMS has no entry for $t" }
    $want, $name = $line -split '\s+', 2
    $name = $name.Trim().TrimStart('*')
    Get-Asset $name "$tmp\$name"
    if ((Get-FileHash -Algorithm SHA256 "$tmp\$name").Hash -ne $want) { throw "runpool: SHA-256 mismatch for $name" }
    # Not the bare name: Git for Windows puts a GNU tar on PATH that reads `C:\...` as a remote host.
    & "$env:SystemRoot\System32\tar.exe" -xf "$tmp\$name" -C $tmp
    if ($LASTEXITCODE) { throw 'runpool: tar.exe could not extract the archive' }
    & "$tmp\$($name -replace '\.zip$', '')\runpool.exe" install
    if ($LASTEXITCODE) { throw 'runpool: install failed' }
} finally {
    Remove-Item -Recurse -Force $tmp
}
