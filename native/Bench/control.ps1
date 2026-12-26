[CmdletBinding()]
param([string]$Compiler = "$PSScriptRoot/../Public/out/span.exe")
$ErrorActionPreference = 'Stop'
$compilerPath = (Get-Item -LiteralPath $Compiler).FullName
$folder = "$PSScriptRoot/out/control"
New-Item -ItemType Directory -Path $folder -Force | Out-Null
Copy-Item "$PSScriptRoot/run.ps1","$PSScriptRoot/kernels.z0","$PSScriptRoot/harness.rs" $folder
$basic = [IO.File]::ReadAllText("$PSScriptRoot/kernels.rs")
$simd = [IO.File]::ReadAllText("$PSScriptRoot/rust-simd.rs")
$first = $basic.IndexOf('#[no_mangle]')
$second = $basic.IndexOf('#[no_mangle]', $first + 1)
if ($first -lt 0 -or $second -le $first) { throw 'Missing kernel declarations' }
$candidate = $basic.Substring(0,$first) + $simd + $basic.Substring($second)
[IO.File]::WriteAllText("$folder/kernels.rs", $candidate, [Text.Encoding]::ASCII)
& "$folder/run.ps1" -Compiler $compilerPath
