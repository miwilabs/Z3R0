# Pinned release-candidate checks, separate from editable compiler builds.
[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    & .\test.ps1 | Format-Table | Out-Host
    & .\test-span.ps1 | Format-Table | Out-Host
    $pins=@{
        'out/z0c.exe'='B80B89327D384ED3FD0C1096B0BDB15849DD08BC1354A463AC380D14C548FDEA'
        'out/span.exe'='D69FC22A4EAC3B091BC7DB23301A18A52D44B9D9F7679B27FF0BBF322E04DCAD'
    }
    foreach ($item in $pins.Keys) {
        if ((Get-FileHash -LiteralPath $item).Hash -ne $pins[$item]) { throw "Pinned build changed for $item" }
    }
    $dst="out/test & sample-$([guid]::NewGuid().ToString('N')).exe"
    try {
        & .\compile.ps1 examples/sum.z0 $dst -Span | Out-Null
        if ((Get-FileHash -LiteralPath $dst).Hash -ne (Get-FileHash out/span-sum.exe).Hash) {
            throw 'Wrapper output mismatch.'
        }
        $failed=$false
        try { & .\compile.ps1 examples/sum.z0 $dst | Out-Null }
        catch { $failed=$_.Exception.Message.Contains('already exists') }
        if (!$failed) { throw 'Expected overwrite refusal.' }
    } finally { Remove-Item -LiteralPath $dst -ErrorAction SilentlyContinue }
    $diag="out/bad-$([guid]::NewGuid().ToString('N')).exe"
    $failed=$false
    try { & .\compile.ps1 out/reject.z0 $diag | Out-Null }
    catch { $failed=$_.Exception.Message.Contains('near line') }
    if (!$failed -or (Test-Path -LiteralPath $diag)) { throw 'Missing source diagnostic.' }
    Write-Host 'Verified compiler pins, scalar and vector checks, CLI paths and diagnostics.'
} finally { Pop-Location }
