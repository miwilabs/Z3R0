# Compose the optional CLI-only compiler from the pinned scalar source and
# the byte reduction pass. No changes to the scalar compiler on disk.
[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    & .\build.ps1 | Out-Null
    $src=[IO.File]::ReadAllText("$PSScriptRoot/compiler.z0")
    $pass=[IO.File]::ReadAllText("$PSScriptRoot/span.z0")
    $before='fn block(w:*i64) -> i64 {'
    $loop='    let head:i64=w[1]'
    $clear=" while i<2000000 { w[i]=0`n i+=1 }`n i=0`n"
    $src=$src.Replace("`r`n","`n")
    foreach($needle in $before,$loop,$clear) {
        if ($src.IndexOf($needle) -lt 0 -or $src.IndexOf($needle) -ne $src.LastIndexOf($needle)) {
            throw 'Review compiler integration points after scalar source changes.'
        }
    }
    $src=$src.Replace($before,"$pass`n$before")
    $src=$src.Replace($loop,"    if id==921469849 { spanPrefix(w) }`n$loop")
    # This binary is a one-shot PE. Its Windows loader supplies a new zeroed
    # BSS on every invocation. Reusable in-process forge MUST keep the clear.
    $src=$src.Replace($clear," // CLI entry requires a fresh, zeroed workspace.`n")
    [IO.File]::WriteAllText("$PSScriptRoot/out/span-compiler.z0",$src,[Text.Encoding]::ASCII)
    foreach ($step in 'z0c span1','span1 span2','span2 span3') {
        $from,$to=$step.Split(' ')
        cmd.exe /d /c "out\$from.exe <out\span-compiler.z0 >out\$to.exe"
        if ($LASTEXITCODE) { throw "Span compilation from $from failed near byte $LASTEXITCODE" }
    }
    $hash=(Get-FileHash out/span2.exe).Hash
    if ((Get-FileHash out/span3.exe).Hash -ne $hash) { throw 'Span self-build did not converge.' }
    Copy-Item -LiteralPath out/span3.exe -Destination out/span.exe -Force
    [pscustomobject]@{SpanBytes=(Get-Item out/span.exe).Length;RebuiltSHA256=$hash}
} finally { Pop-Location }
