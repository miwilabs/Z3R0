[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    & .\build.ps1 | Format-List | Out-Host
    [IO.File]::WriteAllBytes("$PSScriptRoot/out/bytes.bin",[byte[]](0..255))
    function Test-CompiledBytes([string]$Compiler,[string]$File,[byte[]]$Oracle) {
        cmd.exe /d /c "out\$Compiler.exe <$File >out\run.exe"
        if ($LASTEXITCODE) { throw "$Compiler rejected $File near byte $LASTEXITCODE" }
        cmd.exe /d /c 'out\run.exe <out\bytes.bin >out\actual.bin'
        if ($LASTEXITCODE) { throw "$Compiler runtime failure for $File. Exit $LASTEXITCODE" }
        $actual=[IO.File]::ReadAllBytes("$PSScriptRoot/out/actual.bin")
        if ($actual.Length -ne $Oracle.Length) { throw "$Compiler output size mismatch for $File" }
        for ($k=0;$k -lt $Oracle.Length;$k++) {
            if ($actual[$k] -ne $Oracle[$k]) {
                throw "$Compiler $File byte $k expected $($Oracle[$k]), got $($actual[$k])"
            }
        }
        (Get-Item out/run.exe).Length
    }
    $fixed=[byte[]](17,39,247,44,1,1,1,12,252,6,1,0,116,96,17,1)
    & .\build-span.ps1 | Out-Null
    foreach ($compiler in 'baseline','z0c','span') {
        Test-CompiledBytes $compiler 'tests\operands.z0' $fixed | Out-Null
    }
    Test-CompiledBytes 'z0c' 'tests\nested.z0' ([byte[]](58)) | Out-Null
    $sanitized=foreach($v in 0..255) {
        if ($v -in 9,10 -or $v -ge 32) {
            if ($v -ge 97 -and $v -le 122) { $v-32 } else { $v }
        }
    }
    Test-CompiledBytes 'z0c' 'examples\sanitize.z0' $sanitized | Out-Null
    foreach ($body in 'continue','while 1 { break } continue','return missing(1)','return x[2]') {
        "export fn forge(w:*i64,src:*u8,n:i64,dst:*u8) -> i64 { $body }" |
            Set-Content -Encoding ascii out/reject.z0
        cmd.exe /d /c 'out\z0c.exe <out\reject.z0 >out\reject.exe'
        if ($LASTEXITCODE -le 0 -or $LASTEXITCODE -gt 200 -or (Get-Item out/reject.exe).Length -ne 0) {
            throw "Expected a source diagnostic for $body"
        }
    }
    Write-Host 'Passed operands, nested continue, input filter and four invalid programs.'
    # Same generated source through the original and candidate compilers.
    # The expected bytes are derived independently with signed 64-bit arithmetic.
    foreach ($seed in 17,211,4099) {
        $rng=[Random]::new($seed)
        $body=[Text.StringBuilder]::new()
        [void]$body.AppendLine('export fn forge(w:*i64,src:*u8,n:i64,dst:*u8) -> i64 {')
        [void]$body.AppendLine('let mut i:i64=0 while i<n { let x:i64=(src[i] as i64)-128')
        $expected=[byte[]]::new(256*64)
        $ops='+','-','*','&','|','^','<<','>>','==','!=','<','>','<=','>='
        for ($k=0;$k -lt 64;$k++) {
            $op=$ops[$k%$ops.Count]
            [long]$value=$rng.Next(0,240)
            if ($k -ge 42) { $value=$rng.Next(256,10000) }
            [void]$body.AppendLine("dst[i*64+$k]=(x $op $value) as u8")
            for ([long]$x=-128;$x -le 127;$x++) {
                [long]$result=switch ($op) {
                    '+' { $x+$value }
                    '-' { $x-$value }
                    '*' { $x*$value }
                    '&' { $x -band $value }
                    '|' { $x -bor $value }
                    '^' { $x -bxor $value }
                    '<<' { $x -shl ($value -band 63) }
                    '>>' { $x -shr ($value -band 63) }
                    '==' { [int]($x -eq $value) }
                    '!=' { [int]($x -ne $value) }
                    '<' { [int]($x -lt $value) }
                    '>' { [int]($x -gt $value) }
                    '<=' { [int]($x -le $value) }
                    '>=' { [int]($x -ge $value) }
                }
                $expected[($x+128)*64+$k]=$result -band 255
            }
        }
        [void]$body.AppendLine('i+=1 } return n*64 }')
        $file="out\seed-$seed.z0"
        $body.ToString() | Set-Content -Encoding ascii $file
        $baseline=Test-CompiledBytes 'baseline' $file $expected
        $candidate=Test-CompiledBytes 'z0c' $file $expected
        $vector=Test-CompiledBytes 'span' $file $expected
        if ($vector -ne $candidate) { throw "Unexpected size change outside reduction for $seed" }
        if ($candidate -gt $baseline) { throw "Code size increased for seed $seed" }
        [pscustomobject]@{Seed=$seed;Checks=$expected.Length;BaselineBytes=$baseline;CandidateBytes=$candidate}
    }
} finally { Pop-Location }
