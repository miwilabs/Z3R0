# Verify the public bootstrap and reproduce the optimized native compiler twice.
[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    if ($env:OS -ne 'Windows_NT' -or ![Environment]::Is64BitOperatingSystem) {
        throw 'This compiler targets Windows x64.'
    }
    $expected='2A188E35425C9251FD79ADB4270B2CF092536F0B9F896675727E5F7CF6AFBEEE'
    $source='43C952377FFD0D0B059CCAC8255B495058467F0A0805ADF739089A62561105C6'
    if ((Get-FileHash bootstrap/linklean.exe).Hash -ne $expected -or
        (Get-FileHash bootstrap/linklean.z0).Hash -ne $source) {
        throw 'Bootstrap changed. Review the original tagged artifacts before building.'
    }
    New-Item -ItemType Directory -Force -Path out | Out-Null
    # Use real file handles. A pipe may return a short read to this compiler.
    cmd.exe /d /c 'bootstrap\linklean.exe <bootstrap\linklean.z0 >out\baseline.exe'
    if ($LASTEXITCODE -or (Get-FileHash out/baseline.exe).Hash -ne $expected) {
        throw 'Public compiler did not rebuild identically.'
    }
    foreach ($step in 'baseline stage1','stage1 stage2','stage2 stage3') {
        $from,$to=$step.Split(' ')
        cmd.exe /d /c "out\$from.exe <compiler.z0 >out\$to.exe"
        if ($LASTEXITCODE) { throw "Compilation from $from failed near byte $LASTEXITCODE" }
    }
    $hash=(Get-FileHash out/stage2.exe).Hash
    if ((Get-FileHash out/stage3.exe).Hash -ne $hash) { throw 'Self-build did not converge.' }
    Copy-Item -LiteralPath out/stage3.exe -Destination out/z0c.exe -Force
    [pscustomobject]@{
        OriginalCodegenBytes=(Get-Item out/stage1.exe).Length
        NewCodegenBytes=(Get-Item out/stage2.exe).Length
        RebuiltSHA256=$hash
    }
} finally { Pop-Location }
