# Run in a new source folder using PowerShell 7 with Git, Rust, DXC, MSVC,
# Python, pnpm and Node available. The release source archive includes baseline.
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
function Invoke-BuildTool([string]$Tool, [string[]]$Arguments) {
    & $Tool @Arguments
    if ($LASTEXITCODE) {throw "$Tool failed with code $LASTEXITCODE"}
}
if (Test-Path -LiteralPath 'build'){throw 'Use a fresh source directory. The existing build tree is untouched.'}
if (!(Test-Path -LiteralPath 'baseline')) {
    Invoke-BuildTool git @('clone','--branch','v0.9.0','--single-branch','--depth','1','https://github.com/skuza-oss/vodka.git','baseline')
    if ((git -C baseline rev-parse HEAD) -ne 'e71f45ab581e2a6e4562e3dd4413ee72a29add5b'){throw 'Unexpected upstream commit'}
}
$null=New-Item -ItemType Directory -Path build
Get-ChildItem -LiteralPath baseline -Force | Where-Object {$_.Name -ne '.git'} | Copy-Item -Destination build -Recurse
Invoke-BuildTool git @('-C','build','apply','--no-index','--whitespace=nowarn',"$PSScriptRoot/runner.patch","$PSScriptRoot/launcher.patch")
Copy-Item -LiteralPath profile.ini -Destination build
$version=& ./version.ps1
if($version -ne '0.9.0'){throw 'This release supports VODKA 0.9.0 only'}
$flags="--remap-path-prefix=$env:USERPROFILE=/builder" + [char]31 + "--remap-path-prefix=$($env:USERPROFILE.Replace('\','/'))=/builder" + [char]31 + '-C' + [char]31 + 'link-arg=/PDBALTPATH:%_PDB%'
$env:VODKA_SOURCE_COMMIT='e71f45ab581e2a6e4562e3dd4413ee72a29add5b'
$env:VODKA_BUILD_ID='e71f45ab581e-'+[DateTime]::UtcNow.ToString('yyyyMMddHHmmss')
$env:CARGO_PROFILE_RELEASE_DEBUG='0'
$env:CARGO_PROFILE_RELEASE_STRIP='symbols'
$env:CARGO_ENCODED_RUSTFLAGS=$flags+[char]31+'-C'+[char]31+'target-cpu=x86-64-v3'
Push-Location build
try {Invoke-BuildTool cargo @('build','--release','--locked','-p','larp','--bin','vodka')} finally {Pop-Location}
$env:CARGO_ENCODED_RUSTFLAGS=$flags
Push-Location build/launcher
try {
    Invoke-BuildTool pnpm @('install','--frozen-lockfile')
    Invoke-BuildTool pnpm @('run','build')
    Set-Location src-tauri
    Invoke-BuildTool cargo @('build','--release','--locked')
} finally {Pop-Location}
& ./ui/panel-build.ps1
& ./patch/patch-build.ps1
Get-FileHash -LiteralPath "patch/Vodka Patch $version.exe"
