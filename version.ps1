$ErrorActionPreference='Stop'
$manifest=Join-Path $PSScriptRoot 'build/launcher/package.json'
$version=(Get-Content -Raw -LiteralPath $manifest | ConvertFrom-Json).version
if($version -notmatch '^\d+\.\d+\.\d+$'){throw 'Expected VODKA major.minor.patch'}
$tauri=(Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'build/launcher/src-tauri/tauri.conf.json') | ConvertFrom-Json).version
if($version -ne $tauri){throw 'Launcher version mismatch'}
if($version -ne '0.8.1'){throw 'This overlay targets VODKA 0.8.1'}
$source='internal static class PatchVersion { public const string Number="'+$version+'"; public const string File=Number+".1"; }'
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'PatchVersion.cs'),$source)
"$version.1"
