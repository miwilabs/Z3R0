# Compile a trusted source to a new executable or DLL. Never run user code.
[CmdletBinding()]
param(
    [Parameter(Mandatory,Position=0)][string]$Source,
    [Parameter(Mandatory,Position=1)][string]$Destination,
    [switch]$Span
)
$ErrorActionPreference='Stop'
$src=Get-Item -LiteralPath $Source
$dst=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
if ($src.PSIsContainer -or $src.Length -lt 1 -or $src.Length -ge 125000) {
    throw 'Expected one non-empty source file smaller than 125000 bytes.'
}
if ([IO.Path]::GetExtension($dst) -notin '.exe','.dll') { throw 'Use an .exe or .dll target.' }
if ([IO.File]::Exists($dst)) { throw "Choose a new name. $dst already exists." }
$compiler=if ($Span) { 'span' } else { 'z0c' }
if (!(Test-Path -LiteralPath "$PSScriptRoot/out/$compiler.exe")) {
    if ($Span) { & "$PSScriptRoot/build-span.ps1" | Out-Null }
    else { & "$PSScriptRoot/build.ps1" | Out-Null }
}
Push-Location -LiteralPath $PSScriptRoot
# Only these two controlled names are exposed to shell redirection.
$id=[guid]::NewGuid().ToString('N')
$inputPath="out\$id.z0"
$outputPath="out\$id.bin"
try {
    Copy-Item -LiteralPath $src.FullName -Destination $inputPath
    cmd.exe /d /c "out\$compiler.exe <$inputPath >$outputPath"
    if ($LASTEXITCODE) {
        $status=$LASTEXITCODE
        if ($status -lt 1 -or $status -gt ($src.Length+1)) { throw "Compiler exit $status" }
        $bytes=[IO.File]::ReadAllBytes("$PSScriptRoot\$inputPath")
        $offset=[Math]::Min($bytes.Length,($status-1))
        $prefix=[Text.Encoding]::ASCII.GetString($bytes,0,$offset)
        $line=1+([regex]::Matches($prefix,"`n")).Count
        $column=$offset-$prefix.LastIndexOf("`n")
        throw "$($src.Name) near line $line, byte column $column. Check the preceding expression and declaration."
    }
    [IO.File]::Copy("$PSScriptRoot\$outputPath",$dst,$false)
    Get-Item -LiteralPath $dst
} finally {
    Remove-Item -LiteralPath $inputPath,$outputPath -ErrorAction SilentlyContinue
    Pop-Location
}
