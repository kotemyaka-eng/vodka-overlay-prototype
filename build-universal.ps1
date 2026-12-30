# PowerShell 7 from the complete source release on Windows x64.
$ErrorActionPreference='Stop'
function Invoke-VerifiedCargo([string[]]$Arguments){
    & cargo +1.98.1 @Arguments
    if($LASTEXITCODE){throw "cargo exit $LASTEXITCODE"}
}
$root=$PSScriptRoot
$lm=Join-Path $root 'lmb/source'
$vc=Join-Path $root 'continued/build'
if(!(Test-Path "$vc/Cargo.toml") -or !(Test-Path "$lm/Cargo.toml")){
    throw 'Extract the Vodka-Patch-1.1.5-source.zip asset from Releases before building.'
}
# Overlay edits in the review tree have priority.
foreach($target in 'continued','lmb'){
    $overlay=Join-Path $root "$target/overlay"
    $tree=if($target -eq 'continued'){$vc}else{$lm}
    foreach($src in Get-ChildItem -LiteralPath $overlay -Recurse -File -Force){
        $dest=Join-Path $tree ([IO.Path]::GetRelativePath($overlay,$src.FullName))
        [IO.Directory]::CreateDirectory((Split-Path -Parent $dest))|Out-Null
        Copy-Item -LiteralPath $src.FullName -Destination $dest -Force
    }
}
if(!$env:DXC){$env:DXC=(Get-ChildItem 'C:/Program Files (x86)/Windows Kits/10/bin/*/x64/dxc.exe'|Sort-Object FullName|Select-Object -Last 1).FullName}
if(!$env:DXC){throw 'Set DXC to the Windows SDK x64 dxc.exe.'}
$env:PATH=(Split-Path -Parent $env:DXC)+';'+$env:PATH
$env:CARGO_PROFILE_RELEASE_DEBUG=0
$env:CARGO_PROFILE_RELEASE_STRIP='symbols'
$sep=[char]31
$flags="--remap-path-prefix=$env:USERPROFILE=/builder"+$sep+"--remap-path-prefix=$($env:USERPROFILE.Replace('\','/'))=/builder"+$sep+"--remap-path-prefix=$root=/sources"
$vcflags=$flags+$sep+'-C'+$sep+'link-arg=/PDBALTPATH:%_PDB%'
$env:VODKA_SOURCE_COMMIT='c978c8851fe659db5a63454476f54d959ac47920'
$env:VODKA_BUILD_ID='c978c8851fe6-20261230161736'
$env:LARP_FFX_DIR=Join-Path $root 'continued/ffx-stock'
$env:VP_FFX_STAGE=Join-Path $vc 'target/ffx-stage'
$env:VP_LMB_SOURCE=$lm
$env:VP_CONTINUED_SOURCE=$vc
$env:VP_PANEL=Join-Path $root 'continued/ui'
Push-Location $vc
try {
    if(!(Test-Path "$env:LARP_FFX_DIR/Kits")){& ./scripts/fetch-ffx.ps1 -Dest $env:LARP_FFX_DIR}
    $env:CARGO_ENCODED_RUSTFLAGS=$vcflags+$sep+'-C'+$sep+'target-cpu=x86-64-v3'
    Invoke-VerifiedCargo @('build','--release','--locked','-p','larp','--bin','vodka')
    $env:CARGO_ENCODED_RUSTFLAGS=$vcflags
    Set-Location "$vc/native"
    $env:HUSTLER_BUILD_ID='vodka-patch-continued-1.1.5'
    $env:LARP_OPUS_SRC='../../../third-party/opus-1.5.2'
    $env:CARGO_ENCODED_RUSTFLAGS=$flags
    Invoke-VerifiedCargo @('build','--locked','--release','--target','x86_64-pc-windows-msvc','-p','hustler-game','--lib')
    $env:LARP_OPUS_SRC=$null
    $env:CARGO_ENCODED_RUSTFLAGS=$vcflags
    Set-Location "$vc/launcher"
    & pnpm install --frozen-lockfile
    if($LASTEXITCODE){throw 'pnpm install failed'}
    & pnpm run build
    if($LASTEXITCODE){throw 'frontend failed'}
    Set-Location "$vc/launcher/src-tauri"
    Invoke-VerifiedCargo @('build','--locked','--release','--bin','larp-launcher')
    & "$root/continued/ui/panel-build.ps1"
    Set-Location $lm
    $env:_LINK_="/PDBALTPATH:%_PDB%"
    $env:CARGO_ENCODED_RUSTFLAGS=$flags+$sep+'-C'+$sep+'target-cpu=x86-64-v3'
    Invoke-VerifiedCargo @('build','--locked','--release','-p','larp','--lib')
    $env:CARGO_ENCODED_RUSTFLAGS=$flags+$sep+'-C'+$sep+'target-cpu=znver5'
    Invoke-VerifiedCargo @('build','--locked','--release','--target','x86_64-pc-windows-msvc','-p','larp','--lib')
    $env:_LINK_=$null
    Set-Location "$lm/launcher"
    $env:CARGO_ENCODED_RUSTFLAGS=$flags
    Invoke-VerifiedCargo @('build','--locked','--release','-p','larp-launcher','--bin','larp-launcher','--example','vpimport')
    & "$root/package.ps1"
} finally {Pop-Location}
