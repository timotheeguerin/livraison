$ErrorActionPreference = 'Stop'
$cli = (Resolve-Path ./target/debug/livraison.exe).Path
$work = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP msi-install)
$binary = Join-Path $work l-probe.exe
$log = Join-Path $work install.log
Copy-Item $cli $binary

function New-Package($version) {
    & $cli pack --target msi --name msiprobe --version $version --publisher 'Livraison Test' --bin-file $binary --out (Join-Path $work $version) | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "Packaging $version failed: $LASTEXITCODE" }
    return Join-Path $work "$version/msiprobe.msi"
}

function Invoke-Installer($operation, $package, $expectedExitCode = 0) {
    $process = Start-Process msiexec.exe -ArgumentList "$operation `"$package`" /qn /norestart /l*v `"$log`"" -Wait -PassThru
    if ($process.ExitCode -ne $expectedExitCode) {
        throw "Expected msiexec exit code $expectedExitCode, got $($process.ExitCode)"
    }
}

function Assert-Installed($version) {
    $installer = New-Object -ComObject WindowsInstaller.Installer
    # Enumerate both per-user and machine registrations for the current user.
    $registrations = $installer.GetType().InvokeMember('ProductsEx', 'GetProperty', $null, $installer, @('', '', 7))
    $products = @($registrations | Where-Object { $_.InstallProperty('InstalledProductName') -eq 'msiprobe' })
    if ($products.Count -ne 1 -or $products[0].Context -eq 4 -or
        $products[0].InstallProperty('VersionString') -ne $version -or
        $products[0].InstallProperty('Publisher') -ne 'Livraison Test') {
        throw "Expected only msiprobe $version from Livraison Test in the current user's installed products"
    }

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $installDirs = @($userPath -split ';' | Where-Object { $_.TrimEnd('\') -like '*\msiprobe' })
    if ($installDirs.Count -ne 1) { throw "Expected one msiprobe entry on the user's PATH: $userPath" }
    $previousPath = $env:Path
    try {
        $env:Path = $userPath
        & l-probe.exe --version
        if ($LASTEXITCODE -ne 0) { throw "Installed executable failed: $LASTEXITCODE" }
    } finally {
        $env:Path = $previousPath
    }
}

$old = New-Package '1.0.0'
$new = New-Package '2.0.0'
try {
    Invoke-Installer /i $old
    Assert-Installed '1.0.0'
    Invoke-Installer /i $new
    Assert-Installed '2.0.0'
    Invoke-Installer /i $old 1603
    Assert-Installed '2.0.0'
    Invoke-Installer /x $new
    if ([Environment]::GetEnvironmentVariable('Path', 'User') -split ';' |
        Where-Object { $_.TrimEnd('\') -like '*\msiprobe' }) {
        throw "Uninstall did not remove the msiprobe PATH entry"
    }
} catch {
    if (Test-Path $log) { Get-Content $log }
    throw
}
