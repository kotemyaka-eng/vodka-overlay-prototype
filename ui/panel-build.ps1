$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    $version=& ..\version.ps1
    $null=New-Item -ItemType Directory -Force -Path payload
    $fx='C:\Windows\Microsoft.NET\Framework64\v4.0.30319'
    $resources=Join-Path $PSScriptRoot 'fonts.resources'
    $writer=[System.Resources.ResourceWriter]::new($resources)
    try {
        foreach($font in Get-ChildItem -LiteralPath fonts -File){
            $writer.AddResource('fonts/'+$font.Name.ToLowerInvariant(),[IO.File]::OpenRead($font.FullName),$true)
        }
    } finally { $writer.Dispose() }
    $refs=@('/nologo','/optimize+','/platform:x64','/codepage:65001','/r:System.Management.dll',"/r:$fx\WPF\PresentationFramework.dll","/r:$fx\WPF\PresentationCore.dll","/r:$fx\WPF\WindowsBase.dll",'/r:System.Xaml.dll')
    & "$fx\csc.exe" /target:winexe /out:payload\VodkaMenu.exe /resource:fonts.resources,VodkaMenu.g.resources @refs ..\PatchVersion.cs Panel.cs Gamepad.cs Search.cs Icons.cs Host.cs PerfPanel.cs Advisor.cs Presets.cs Comparison.cs Interface.cs Choices.cs NR.cs Screen.cs Embedded.cs Maintenance.cs ShaderScan.cs ..\patch\Model.cs
    if ($LASTEXITCODE) {throw 'panel compile failed'}
    & "$fx\csc.exe" /target:exe /main:PanelCheck /out:PanelCheck.exe /resource:fonts.resources,PanelCheck.g.resources @refs ..\PatchVersion.cs Panel.cs Gamepad.cs Search.cs Icons.cs PanelCheck.cs Presets.cs Comparison.cs Interface.cs Choices.cs NR.cs Screen.cs Host.cs Embedded.cs PerfPanel.cs Advisor.cs Maintenance.cs ShaderScan.cs ..\patch\Model.cs
    if ($LASTEXITCODE) {throw 'test compile failed'}
    & '.\PanelCheck.exe'
    if ($LASTEXITCODE) {throw 'panel checks failed'}
    & "$fx\csc.exe" /target:exe /out:PerfCheck.exe @refs PerfPanel.cs Advisor.cs PerfCheck.cs
    if ($LASTEXITCODE) {throw 'F9 test compile failed'}
    & '.\PerfCheck.exe'
    if ($LASTEXITCODE) {throw 'F9 checks failed'}
} finally {
    Pop-Location
}
