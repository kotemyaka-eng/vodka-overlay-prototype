$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    $version=& ..\version.ps1
    $target="Vodka Patch $version.exe"
    $panel=(Get-Item -LiteralPath '..\ui\payload\VodkaMenu.exe').VersionInfo.FileVersion
    if($panel -ne "$version.0"){throw 'Rebuild the matching panel first'}
    $sources=@('..\PatchVersion.cs','Patch.cs','Dual.cs','ProfileMigration.cs','Model.cs')
    python package.py
    if($LASTEXITCODE){throw 'Package failed'}
    $fx='C:\Windows\Microsoft.NET\Framework64\v4.0.30319'
    $common=@('/nologo','/platform:x64','/optimize+','/codepage:65001','/r:System.Drawing.dll','/r:System.Windows.Forms.dll','/r:System.IO.Compression.dll','/r:System.IO.Compression.FileSystem.dll','/resource:payload.zip,Payload')
    & "$fx\csc.exe" /target:winexe "/out:$target" /win32icon:Vodka-Patch.ico @common /r:System.Management.dll /r:System.Web.Extensions.dll @sources Start.cs
    if($LASTEXITCODE){throw 'Patcher compile failed'}
    & "$fx\csc.exe" /target:exe '/out:PatchCheck.exe' @common /r:System.Management.dll /r:System.Web.Extensions.dll @sources PatchCheck.cs
    if($LASTEXITCODE){throw 'Test compile failed'}
} finally {Pop-Location}
