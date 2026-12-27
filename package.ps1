param([string]$LmbRoot,[string]$ContinuedRoot,[string]$ProfileDir,[string]$Config)
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
python package.py
if($LASTEXITCODE){throw 'package'}
Set-Location installer
$target='Vodka Patch 1.1.2.1 + LMB 0.8.1.exe'
$common=@('/nologo','/platform:x64','/optimize+','/codepage:65001','/r:System.Drawing.dll','/r:System.Windows.Forms.dll','/r:System.IO.Compression.dll','/r:System.IO.Compression.FileSystem.dll','/resource:lmb.zip,Lmb','/r:System.Management.dll','/r:System.Web.Extensions.dll','PatchVersion.cs','Patch.cs','Model.cs','Lmb.cs','BuildHashes.cs','CHashes.cs','Continued.cs','/resource:continued.zip,Continued')
$fx='C:/Windows/Microsoft.NET/Framework64/v4.0.30319/csc.exe'
& $fx /target:winexe "/out:$target" /win32icon:Vodka-Patch.ico @common Start.cs
if($LASTEXITCODE){throw 'installer compile'}
if($LmbRoot -and $ContinuedRoot -and $ProfileDir -and $Config){
 & $fx /target:exe '/out:TestDeployment.exe' @common Check.cs ContinuedCheck.cs
 if($LASTEXITCODE){throw 'test compile'}
 & ./TestDeployment.exe $target $LmbRoot $ProfileDir $Config $ContinuedRoot
 if($LASTEXITCODE){throw 'deployment checks'}
}
(Get-Item -LiteralPath $target).VersionInfo.FileVersion
(Get-FileHash -LiteralPath $target).Hash
} finally {Pop-Location}
