# Windows x64, PowerShell 7. Use a fresh copy of the complete source release.
$ErrorActionPreference='Stop'
function Invoke-VerifiedCargo([string[]]$Arguments) {
    & cargo +1.98.1 @Arguments
    if ($LASTEXITCODE) {throw "cargo exited with $LASTEXITCODE"}
}
Set-Location -LiteralPath $PSScriptRoot
$lm=Join-Path $PSScriptRoot 'lmb'
$tree=Join-Path $lm 'source'
if(!(Test-Path -LiteralPath "$tree/Cargo.toml") -or !(Test-Path -LiteralPath "$PSScriptRoot/baseline/Cargo.toml")){
    throw 'Extract the complete Vodka-Patch-0.9.2.3-source.zip release asset before building.'
}
# Build the original VODKA 0.9.2 targets, including the shared payload used by the universal installer.
& "$PSScriptRoot/build.ps1"
Set-Location -LiteralPath $PSScriptRoot
Copy-Item -LiteralPath 'patch/payload.zip' -Destination "$lm/installer/vodka.zip"
# Apply only tracked overlay files to the bundled private build tree.
foreach($file in Get-ChildItem -LiteralPath "$lm/overlay" -Recurse -File -Force){
    $rel=[IO.Path]::GetRelativePath("$lm/overlay",$file.FullName)
    $dest=Join-Path $tree $rel
    [IO.Directory]::CreateDirectory((Split-Path -Parent $dest))|Out-Null
    Copy-Item -LiteralPath $file.FullName -Destination $dest -Force
}
Set-Location -LiteralPath $tree
if(!$env:DXC){
    $env:DXC=(Get-ChildItem 'C:/Program Files (x86)/Windows Kits/10/bin/*/x64/dxc.exe'|Sort-Object FullName|Select-Object -Last 1).FullName
}
if(!$env:DXC){throw 'Set DXC to the Windows SDK x64 dxc.exe.'}
$env:PATH=(Split-Path -Parent $env:DXC)+';'+$env:PATH
$flags="--remap-path-prefix=$env:USERPROFILE=/builder"+[char]31+"--remap-path-prefix=$($env:USERPROFILE.Replace('\','/'))=/builder"
$env:CARGO_PROFILE_RELEASE_DEBUG=0
$env:CARGO_PROFILE_RELEASE_STRIP='symbols'
$env:CARGO_ENCODED_RUSTFLAGS=$flags+[char]31+'-C'+[char]31+'target-cpu=x86-64-v3'
Invoke-VerifiedCargo @('build','--locked','--release','-p','larp','--bin','larp')
$env:CARGO_ENCODED_RUSTFLAGS=$flags+[char]31+'-C'+[char]31+'target-cpu=znver5'
Invoke-VerifiedCargo @('build','--locked','--release','--target','x86_64-pc-windows-msvc','-p','larp','--bin','larp')
Set-Location -LiteralPath "$tree/launcher"
$env:CARGO_ENCODED_RUSTFLAGS=$flags
$env:CARGO_PROFILE_RELEASE_DEBUG=$null
$env:CARGO_PROFILE_RELEASE_STRIP=$null
Invoke-VerifiedCargo @('build','--locked','--release','-p','larp-launcher','--bin','larp-launcher','--example','vpimport')
& "$lm/package.ps1"
