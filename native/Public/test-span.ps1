[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    & .\build-span.ps1 | Format-List | Out-Host
    foreach ($compiler in 'baseline','z0c','span') {
        cmd.exe /d /c "out\$compiler.exe <tests\spans.z0 >out\$compiler-cases.exe"
        if ($LASTEXITCODE) { throw "Failed to build boundary test with $compiler" }
        cmd.exe /d /c "out\$compiler.exe <examples\sum.z0 >out\$compiler-sum.exe"
        if ($LASTEXITCODE) { throw "Failed to build long sum with $compiler" }
    }
    foreach ($seed in 17,211,4099,-1) {
        $bytes=[byte[]]::new(124999)
        if ($seed -lt 0) {
            for ($i=0;$i -lt $bytes.Length;$i++) { $bytes[$i]=255 }
        } else { [Random]::new($seed).NextBytes($bytes) }
        [IO.File]::WriteAllBytes("$PSScriptRoot/out/span-data.bin",$bytes)
        [long]$sum=0
        foreach ($v in $bytes) { $sum+=$v }
        $want=[int[]]::new(16*263*2)
        $at=0
        for ($off=0;$off -lt 16;$off++) {
            $full=17
            $skip=17
            for ($len=-1;$len -le 261;$len++) {
                if ($len -gt 0) { $full+=$bytes[$off+$len-1] }
                if ($len -gt 1) { $skip+=$bytes[$off+$len-1] }
                $want[$at++]=$full*1024+[Math]::Max($len,0)
                $want[$at++]=$skip*1024+[Math]::Max($len,1)
            }
        }
        foreach ($compiler in 'baseline','z0c','span') {
            cmd.exe /d /c "out\$compiler-cases.exe <out\span-data.bin >out\cases.bin"
            if ($LASTEXITCODE) { throw "$compiler cases failed with $LASTEXITCODE" }
            $got=[IO.File]::ReadAllBytes("$PSScriptRoot/out/cases.bin")
            if ($got.Length -ne 4*$want.Length) { throw 'Unexpected case count' }
            for ($i=0;$i -lt $want.Length;$i++) {
                if ([BitConverter]::ToInt32($got,4*$i) -ne $want[$i]) {
                    throw "$compiler mismatch at seed $seed case $i"
                }
            }
            cmd.exe /d /c "out\$compiler-sum.exe <out\span-data.bin >out\long.bin"
            if ($LASTEXITCODE) { throw "$compiler long input failed with $LASTEXITCODE" }
            $got=[IO.File]::ReadAllBytes("$PSScriptRoot/out/long.bin")
            if ($got.Length -ne 4 -or [BitConverter]::ToInt32($got,0) -ne $sum) {
                throw "$compiler long input mismatch for $seed"
            }
        }
        [pscustomobject]@{Seed=$seed;Cases=$want.Length;LongInputBytes=$bytes.Length;LongSum=$sum}
    }
} finally { Pop-Location }
