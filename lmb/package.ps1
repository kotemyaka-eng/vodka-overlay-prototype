$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
python package.py
if($LASTEXITCODE){throw 'package'}
Set-Location installer
$target='Vodka Patch 0.9.2.3 + LMB 0.8.1.exe'
$common=@('/nologo','/platform:x64','/optimize+','/codepage:65001','/r:System.Drawing.dll','/r:System.Windows.Forms.dll','/r:System.IO.Compression.dll','/r:System.IO.Compression.FileSystem.dll','/resource:vodka.zip,Payload','/resource:lmb.zip,Lmb','/r:System.Management.dll','/r:System.Web.Extensions.dll','PatchVersion.cs','Patch.cs','Dual.cs','ProfileMigration.cs','Model.cs','Lmb.cs','BuildHashes.cs')
$fx='C:/Windows/Microsoft.NET/Framework64/v4.0.30319/csc.exe'
& $fx /target:winexe "/out:$target" /win32icon:Vodka-Patch.ico @common Start.cs
if($LASTEXITCODE){throw 'installer compile'}
& $fx /target:exe '/out:TestDeployment.exe' @common Check.cs
if($LASTEXITCODE){throw 'test compile'}
Get-FileHash -LiteralPath $target
