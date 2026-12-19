# mdtohtml installer for Windows
#
#   irm https://raw.githubusercontent.com/Kz1wg/mdtohtml/master/install.ps1 | iex
#
# Downloads the executable from GitHub Releases, verifies its SHA256,
# puts it in %LOCALAPPDATA%\Programs\mdtohtml and adds that folder to the user PATH.
# No administrator rights are needed.
#
# Environment variables:
#   MDTOHTML_VERSION      version to install (e.g. v0.5.1). Default: latest
#   MDTOHTML_INSTALL_DIR  install folder. Default: %LOCALAPPDATA%\Programs\mdtohtml
#   MDTOHTML_BASE_URL     download location (for testing or mirrors). Default: GitHub Releases
#
# This file is ASCII only, so that Windows PowerShell 5.1 reads it correctly
# whatever the system code page is.

& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'   # the progress bar makes downloads very slow on Windows PowerShell 5.1
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $repo = 'Kz1wg/mdtohtml'
    $version = if ($env:MDTOHTML_VERSION) { $env:MDTOHTML_VERSION } else { 'latest' }
    # Accept a version without the leading v (0.7.0)
    if ($version -ne 'latest' -and -not $version.StartsWith('v')) { $version = "v$version" }
    $installDir = if ($env:MDTOHTML_INSTALL_DIR) { $env:MDTOHTML_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\mdtohtml' }

    if ($env:MDTOHTML_BASE_URL) {
        $base = $env:MDTOHTML_BASE_URL
    } elseif ($version -eq 'latest') {
        $base = "https://github.com/$repo/releases/latest/download"
    } else {
        $base = "https://github.com/$repo/releases/download/$version"
    }

    # Pick the ARM64 build on ARM64 Windows. The environment variables can report x64 when
    # this PowerShell runs under emulation, so also ask WMI about the CPU (Architecture 12 = ARM64).
    $isArm64 = ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') -or ($env:PROCESSOR_ARCHITEW6432 -eq 'ARM64')
    if (-not $isArm64) {
        try {
            $cpu = Get-CimInstance -ClassName Win32_Processor -ErrorAction Stop | Select-Object -First 1
            $isArm64 = $cpu.Architecture -eq 12
        } catch { }
    }
    $target = if ($isArm64) { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
    $archive = "mdtohtml-$target.zip"
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ("mdtohtml-" + [Guid]::NewGuid())
    New-Item -ItemType Directory -Path $tmp | Out-Null

    try {
        # -- download and verify --
        Write-Host "Downloading $archive ($version)"
        Invoke-WebRequest -UseBasicParsing -Uri "$base/$archive" -OutFile (Join-Path $tmp $archive)
        Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS.txt" -OutFile (Join-Path $tmp 'SHA256SUMS.txt')

        $expected = $null
        foreach ($line in Get-Content (Join-Path $tmp 'SHA256SUMS.txt')) {
            $parts = $line -split '\s+', 2
            if ($parts.Count -eq 2 -and $parts[1].TrimStart('*') -eq $archive) { $expected = $parts[0] }
        }
        if (-not $expected) { throw "$archive is not listed in SHA256SUMS.txt" }
        $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $archive)).Hash
        if ($actual -ne $expected) {
            throw 'SHA256 mismatch. The download is corrupted or has been tampered with.'
        }

        # -- install --
        Expand-Archive -Path (Join-Path $tmp $archive) -DestinationPath $tmp -Force
        New-Item -ItemType Directory -Path $installDir -Force | Out-Null
        $exe = Join-Path $installDir 'mdtohtml.exe'
        Copy-Item (Join-Path $tmp "mdtohtml-$target\mdtohtml.exe") $exe -Force
        Unblock-File $exe

        # Make sure the installed executable actually runs on this PC.
        # Its error output is shown only when it fails (for example a missing DLL). When it runs,
        # its note about other copies on PATH is left out; the check below explains that in more detail.
        # With 'Stop', Windows PowerShell 5.1 would turn the redirected error output into an exception.
        $ErrorActionPreference = 'Continue'
        $out = @(& $exe --version 2>&1)
        $code = $LASTEXITCODE
        $ErrorActionPreference = 'Stop'
        $out | Where-Object { $_ -isnot [Management.Automation.ErrorRecord] } | ForEach-Object { Write-Host $_ }
        if ($code -ne 0) {
            $out | Where-Object { $_ -is [Management.Automation.ErrorRecord] } | ForEach-Object { Write-Host $_.ToString() }
            throw "Installed $exe, but it does not run on this PC (exit code $code). If you have Rust, install it with: cargo install mdtohtml-cli"
        }

        # -- add to the user PATH --
        # Read the raw value, so that entries such as %USERPROFILE%\... stay as they are,
        # and write it back with the same registry type (normally REG_EXPAND_SZ).
        # [Environment]::GetEnvironmentVariable would expand them and save them as fixed paths.
        $envKey = Get-Item -Path 'HKCU:\Environment'
        $userPath = $envKey.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        $entries = @($userPath -split ';' | Where-Object { $_ })
        $present = $entries | Where-Object {
            [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') -eq $installDir.TrimEnd('\')
        }
        if (-not $present) {
            $kind = if ($envKey.GetValueNames() -contains 'Path') { $envKey.GetValueKind('Path') } else { 'ExpandString' }
            Set-ItemProperty -Path 'HKCU:\Environment' -Name 'Path' -Value (($entries + $installDir) -join ';') -Type $kind
            # Tell Windows that the environment changed, so that new terminals get the new PATH.
            # Setting and removing a variable through .NET sends that notification.
            [Environment]::SetEnvironmentVariable('MDTOHTML_INSTALL_NOTIFY', '1', 'User')
            [Environment]::SetEnvironmentVariable('MDTOHTML_INSTALL_NOTIFY', $null, 'User')
            Write-Host "Added to PATH: $installDir (takes effect in new terminals)"
        }
        if (($env:Path -split ';') -notcontains $installDir) { $env:Path = "$env:Path;$installDir" }

        Write-Host "Installed: $exe"

        # -- other copies on PATH (for example from cargo install) --
        # New terminals search the machine PATH first, then the user PATH.
        $searchPath = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')
        $first = $null
        $others = @()
        $seen = @()
        $installed = (Resolve-Path -LiteralPath $exe).ProviderPath
        foreach ($dir in ($searchPath -split ';' | Where-Object { $_ })) {
            $candidate = Join-Path ([Environment]::ExpandEnvironmentVariables($dir)) 'mdtohtml.exe'
            if (-not (Test-Path -LiteralPath $candidate -PathType Leaf)) { continue }
            $full = (Resolve-Path -LiteralPath $candidate).ProviderPath
            if ($seen -contains $full) { continue }
            $seen += $full
            if (-not $first) { $first = $full }
            if ($full -ne $installed) { $others += $full }
        }
        if ($others.Count -gt 0) {
            Write-Host ''
            if ($first -in $others) {
                Write-Host "Note: $first comes earlier on your PATH, so it is used instead of the one just installed."
            } else {
                Write-Host 'Note: there are other copies of mdtohtml on your PATH (the one just installed is used).'
            }
            $others | ForEach-Object { Write-Host "  $_" }
            Write-Host 'Updating only one of them leaves the old version running. Remove the ones you do not use. To see how each was installed and how to remove it, run:'
            Write-Host "  & `"$exe`" --install-info"
        }

        Write-Host ''
        Write-Host 'Usage: mdtohtml --help'
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}
