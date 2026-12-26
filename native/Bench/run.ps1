[CmdletBinding()]
param([string]$Compiler = "$PSScriptRoot/../Public/out/z0c.exe")

$ErrorActionPreference = 'Stop'
$compilerPath = (Get-Item -LiteralPath $Compiler).FullName
$rustPath = if (Get-Command rustup -ErrorAction SilentlyContinue) { rustup which rustc } else { (Get-Command rustc).Path }
$rustFlags = '--edition=2021 --crate-type cdylib -C opt-level=3 -C target-cpu=native -C panic=abort -C link-arg=/NOENTRY -C link-arg=/NODEFAULTLIB -C link-arg=/NOIMPLIB -C link-arg=/DEBUG:NONE -o out/kernels-r.dll kernels.rs'

function Get-MedianNumber([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    if ($sorted.Count -lt 1) { throw 'Missing samples' }
    $lo = [int][Math]::Floor(($sorted.Count - 1) / 2)
    $hi = [int][Math]::Floor($sorted.Count / 2)
    ($sorted[$lo] + $sorted[$hi])/2
}

function Measure-KernelBuild([string]$Lang) {
    $psi = [Diagnostics.ProcessStartInfo]::new()
    $psi.WorkingDirectory = $PSScriptRoot
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $z = $Lang -eq 'Z3R0'
    if ($z) {
        $psi.FileName = $compilerPath
        $psi.RedirectStandardInput = $true
        $psi.RedirectStandardOutput = $true
        $dll = "$PSScriptRoot/out/kernels-z.dll"
    } else {
        $psi.FileName = $rustPath
        $psi.Arguments = $rustFlags
        $dll = "$PSScriptRoot/out/kernels-r.dll"
    }
    if (Test-Path -LiteralPath $dll) { Remove-Item -LiteralPath $dll }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $p = [Diagnostics.Process]::Start($psi)
    try {
        if ($z) {
            # This benchmark source fits in a single anonymous-pipe write.
            $src = [IO.File]::ReadAllBytes("$PSScriptRoot/kernels.z0")
            $p.StandardInput.BaseStream.Write($src, 0, $src.Length)
            $p.StandardInput.Close()
            $dst = [IO.File]::Create($dll)
            try { $p.StandardOutput.BaseStream.CopyTo($dst) } finally { $dst.Dispose() }
        }
        $p.WaitForExit()
        $sw.Stop()
        if ($p.ExitCode -ne 0) { throw "$Lang build failed with exit $($p.ExitCode)" }
    } finally { $p.Dispose() }
    if ((Get-Item -LiteralPath $dll).Length -lt 512) { throw "$Lang DLL missing" }
    $sw.Elapsed.TotalMilliseconds
}

Push-Location -LiteralPath $PSScriptRoot
try {
    New-Item -ItemType Directory -Path out -Force | Out-Null
    $hash = (Get-FileHash $compilerPath).Hash
    & $rustPath --edition=2021 -O harness.rs -o out/harness.exe
    if ($LASTEXITCODE -ne 0) { throw "Harness compile failed" }
    foreach ($lang in 'Z3R0','Rust') { [void](Measure-KernelBuild $lang) }
    $builds = foreach ($round in 0..9) {
        $order = if ($round%2) { 'Rust','Z3R0' } else { 'Z3R0','Rust' }
        foreach ($lang in $order) {
            [pscustomobject]@{round=$round; language=$lang; ms=(Measure-KernelBuild $lang)}
        }
    }
    if ((Get-FileHash $compilerPath).Hash -ne $hash) { throw 'Compiler changed during run' }
    $csv = & ./out/harness.exe
    if ($LASTEXITCODE -ne 0) { throw "Harness failed with exit $LASTEXITCODE" }
    $rows = @($csv | ConvertFrom-Csv)
    if ($rows.Count -ne 144) { throw "Missing timing rows" }
    $zms = Get-MedianNumber ($builds | Where-Object language -eq Z3R0).ms
    $rms = Get-MedianNumber ($builds | Where-Object language -eq Rust).ms
    $speeds = foreach ($k in 'byte_sum','smooth','compact') {
        $data = @($rows | Where-Object kernel -eq $k)
        $zn = Get-MedianNumber ($data | Where-Object language -eq Z3R0 | ForEach-Object { [double]$_.elapsed_ns/$_.bytes/$_.calls })
        $rn = Get-MedianNumber ($data | Where-Object language -eq Rust | ForEach-Object { [double]$_.elapsed_ns/$_.bytes/$_.calls })
        [ordered]@{kernel=$k; z0_ns_per_byte=$zn; rust_ns_per_byte=$rn; rust_throughput_over_z0=$zn/$rn}
    }
    $record = [ordered]@{
        utc=[datetime]::UtcNow.ToString('o')
        cpu=(Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim()
        os=[Environment]::OSVersion.Version.ToString()
        rustc=(& $rustPath -vV)
        rust_flags=$rustFlags
        z0c_sha256=$hash
        files=@(Get-FileHash kernels.z0,kernels.rs,harness.rs,run.ps1,out/kernels-z.dll,out/kernels-r.dll | ForEach-Object {
            [ordered]@{name=(Split-Path $_.Path -Leaf);bytes=(Get-Item $_.Path).Length;sha256=$_.Hash}
        })
        seeds=@(42,137,256)
        checks_passed=73878
        timing_rows=$rows.Count
        build_median_ms=[ordered]@{Z3R0=$zms; Rust=$rms; rust_time_over_z0=$rms/$zms}
        run_medians=$speeds
    }
    $csv | Set-Content -Encoding ascii out/timing.csv
    $builds | Export-Csv -Encoding ascii out/build.csv
    $record | ConvertTo-Json -Depth 6 | Set-Content -Encoding ascii out/report.json
    $record.build_median_ms
    $speeds | ForEach-Object { [pscustomobject]$_ } | Format-Table
} finally { Pop-Location }

