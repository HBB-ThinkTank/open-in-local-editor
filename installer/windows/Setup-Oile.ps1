# Windows per-user development installer for OILE.
[CmdletBinding()]
param(
    [ValidateSet('Install', 'Status', 'Uninstall')]
    [string]$Action = 'Install',

    [ValidateSet('chrome', 'edge', 'firefox')]
    [string[]]$Browser = @(),

    [ValidateSet('Debug', 'Release')]
    [string]$BuildProfile = 'Release'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Keep installed application files separate from the user's settings and registration manifests.
if ($env:OS -ne 'Windows_NT' -or [string]::IsNullOrWhiteSpace($env:LOCALAPPDATA) -or
    $env:LOCALAPPDATA -notmatch '^[A-Za-z]:\\') {
    throw 'A local Windows user configuration directory is required.'
}
$projectDirectory = Join-Path $env:LOCALAPPDATA 'Open in Local Editor'
$installation = Join-Path $projectDirectory 'installation'
$manifestName = '.oile-installation.txt'
$hostName = 'open-in-local-editor-host.exe'
$configuratorName = 'open-in-local-editor-configurator.exe'
$allBrowsers = @('chrome', 'edge', 'firefox')
$selectedBrowsers = @($Browser | ForEach-Object { $_.ToLowerInvariant() } | Sort-Object -Unique)

function Assert-Directory {
    param([string]$Path)

    # Refuse non-directory and reparse-point roots before traversing their contents.
    $item = Get-Item -LiteralPath $Path -Force
    if (-not $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Expected an ordinary directory: $Path"
    }
}

function Assert-File {
    param([string]$Path)

    # Never follow a symbolic link or other reparse point when copying or verifying a file.
    $item = Get-Item -LiteralPath $Path -Force
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Expected an ordinary file: $Path"
    }
}

function Get-InventoryLines {
    param([string]$Directory, [string]$Relative = '')

    # Descend explicitly, checking every item before opening or following it.
    Assert-Directory $Directory
    foreach ($item in @(Get-ChildItem -LiteralPath $Directory -Force | Sort-Object Name)) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Unexpected reparse point: $($item.FullName)"
        }
        if ($Relative -eq '' -and $item.Name -eq $manifestName) {
            # The ownership manifest is checked separately and is not included in its own inventory.
            if ($item.PSIsContainer) {
                throw 'The installation manifest is not a regular file.'
            }
            continue
        }
        $name = if ($Relative) { "$Relative/$($item.Name)" } else { $item.Name }
        if ($item.PSIsContainer) {
            "D|$name"
            Get-InventoryLines -Directory $item.FullName -Relative $name
        } else {
            $hash = (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash
            "F|$name|$hash"
        }
    }
}

function Get-InventoryText {
    param([string]$Directory)

    # Record relative names and file hashes; never interpret manifest contents as filesystem paths.
    $lines = @('OILE installation manifest v1') + @(Get-InventoryLines -Directory $Directory)
    return (($lines -join "`n") + "`n")
}

function Assert-OwnedInstallation {
    param([string]$Directory)

    # Refuse to replace or remove an unrecognised directory, including user-added or modified files.
    Assert-Directory $Directory
    $marker = Join-Path $Directory $manifestName
    Assert-File $marker
    $item = Get-Item -LiteralPath $marker -Force
    if ($item.Length -gt 1048576) {
        throw "The OILE installation manifest is unexpectedly large: $marker"
    }
    $expected = [IO.File]::ReadAllText($marker)
    if ($expected -cne (Get-InventoryText $Directory)) {
        throw "Installation contents differ from the recorded files. No automatic removal or replacement: $Directory"
    }
}

function Remove-OwnedInstallation {
    param([string]$Directory)

    # Only a verified, installer-managed application directory can be removed recursively.
    Assert-OwnedInstallation $Directory
    Remove-Item -LiteralPath $Directory -Recurse -Force
}

function Invoke-HostCommand {
    param([string]$HostPath, [string]$Command, [string]$BrowserName)

    # Call the project's existing registration CLI directly and check its actual exit code.
    Assert-File $HostPath
    $output = @(& $HostPath $Command $BrowserName 2>&1)
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        throw "Native host $Command failed for $BrowserName (exit $code): $($output -join ' ')"
    }
    return $output
}

function Get-RegistrationState {
    param([string]$HostPath, [string]$BrowserName)

    # Interpret the host's fixed status format rather than editing the registry in PowerShell.
    $output = @(Invoke-HostCommand -HostPath $HostPath -Command '--status' -BrowserName $BrowserName)
    $pattern = '^' + [regex]::Escape($BrowserName) + ': registry=(matching|missing|conflicting), manifest=(matching|missing|conflicting)$'
    $status = @($output | Where-Object { [string]$_ -match $pattern })
    if ($status.Count -ne 1) {
        throw "Unexpected native host registration status for $BrowserName."
    }
    $match = [regex]::Match([string]$status[0], $pattern)
    if (-not $match.Success) {
        throw "Cannot parse native host registration status for $BrowserName."
    }
    return [PSCustomObject]@{ Registry = $match.Groups[1].Value; Manifest = $match.Groups[2].Value }
}

function Copy-Payload {
    param([string]$Stage, [string]$Repository, [string]$BuildProfile)

    # Use only the two known build artefacts and the two unpacked browser package directories.
    $build = $BuildProfile.ToLowerInvariant()
    $sourceHost = Join-Path $Repository "native-host\target\$build\$hostName"
    $sourceConfigurator = Join-Path $Repository "configurator\target\$build\$configuratorName"
    $chromium = Join-Path $Repository 'extensions\chromium'
    $gecko = Join-Path $Repository 'extensions\gecko'

    # Validate the source trees before copying. The inventory walk rejects all reparse points.
    Assert-File $sourceHost
    Assert-File $sourceConfigurator
    Assert-File (Join-Path $chromium 'manifest.json')
    Assert-File (Join-Path $gecko 'manifest.json')
    $chromiumInventory = Get-InventoryText $chromium
    $geckoInventory = Get-InventoryText $gecko
    $hostHash = (Get-FileHash -LiteralPath $sourceHost -Algorithm SHA256).Hash
    $configuratorHash = (Get-FileHash -LiteralPath $sourceConfigurator -Algorithm SHA256).Hash

    # Stage a complete installation off to the side; never modify the live files in place.
    $bin = Join-Path $Stage 'bin'
    $extensions = Join-Path $Stage 'extensions'
    $null = [IO.Directory]::CreateDirectory($bin)
    $null = [IO.Directory]::CreateDirectory($extensions)
    Copy-Item -LiteralPath $sourceHost -Destination (Join-Path $bin $hostName)
    Copy-Item -LiteralPath $sourceConfigurator -Destination (Join-Path $bin $configuratorName)
    Copy-Item -LiteralPath $chromium -Destination (Join-Path $extensions 'chromium') -Recurse
    Copy-Item -LiteralPath $gecko -Destination (Join-Path $extensions 'gecko') -Recurse

    # Verify the staged payload against its sources before recording ownership.
    if ((Get-FileHash -LiteralPath (Join-Path $bin $hostName) -Algorithm SHA256).Hash -cne $hostHash -or
        (Get-FileHash -LiteralPath (Join-Path $bin $configuratorName) -Algorithm SHA256).Hash -cne $configuratorHash -or
        (Get-InventoryText (Join-Path $extensions 'chromium')) -cne $chromiumInventory -or
        (Get-InventoryText (Join-Path $extensions 'gecko')) -cne $geckoInventory) {
        throw 'Staged payload differs from the build artefacts.'
    }

    # Record the exact staged files before the directory can become an active installation.
    $marker = Join-Path $Stage $manifestName
    [IO.File]::WriteAllText($marker, (Get-InventoryText $Stage), [Text.UTF8Encoding]::new($false))
    Assert-OwnedInstallation $Stage
}

function Install-Oile {
    param([string]$Repository, [string[]]$Browsers, [string]$BuildProfile)

    # Registration is explicit. Never infer the user's preferred browser or register all implicitly.
    if ($Browsers.Count -eq 0) {
        throw 'Specify at least one browser with -Browser chrome,edge (or firefox).'
    }
    if (Test-Path -LiteralPath $projectDirectory) {
        Assert-Directory $projectDirectory
    } else {
        $null = [IO.Directory]::CreateDirectory($projectDirectory)
    }
    $hasPrevious = Test-Path -LiteralPath $installation
    if ($hasPrevious) {
        Assert-OwnedInstallation $installation
    }

    # Use unique staging and backup directories in the same parent so the final rename is local.
    $nonce = [guid]::NewGuid().ToString('N')
    $stage = Join-Path $projectDirectory "installation.stage.$nonce"
    $backup = Join-Path $projectDirectory "installation.backup.$nonce"
    $activeHost = Join-Path (Join-Path $installation 'bin') $hostName
    $movedPrevious = $false
    $activated = $false
    $attempted = [System.Collections.Generic.List[string]]::new()

    try {
        # Prepare the complete payload before moving any existing installation.
        $null = [IO.Directory]::CreateDirectory($stage)
        Copy-Payload -Stage $stage -Repository $Repository -BuildProfile $BuildProfile
        if ($hasPrevious) {
            Assert-OwnedInstallation $installation
            [IO.Directory]::Move($installation, $backup)
            $movedPrevious = $true
        }
        [IO.Directory]::Move($stage, $installation)
        $activated = $true

        # Inspect every requested browser before performing any registration.
        $toRegister = @()
        foreach ($name in $Browsers) {
            $state = Get-RegistrationState -HostPath $activeHost -BrowserName $name
            if ($state.Registry -eq 'matching' -and $state.Manifest -eq 'matching') {
                continue
            }
            if ($state.Registry -ne 'missing' -or $state.Manifest -ne 'missing') {
                throw "Existing or incomplete registration for $name. Unregister it using the executable that owns it, then retry."
            }
            $toRegister += $name
        }

        # Register only previously absent entries. Keep track of partial attempts for rollback.
        foreach ($name in $toRegister) {
            $attempted.Add($name)
            Invoke-HostCommand -HostPath $activeHost -Command '--install' -BrowserName $name | Write-Host
            $state = Get-RegistrationState -HostPath $activeHost -BrowserName $name
            if ($state.Registry -ne 'matching' -or $state.Manifest -ne 'matching') {
                throw "Registration verification failed for $name."
            }
        }
    } catch {
        # Roll back only registrations that were absent before this attempt; retain all user settings.
        $failure = $_
        $rollbackSafe = $true
        foreach ($name in $attempted) {
            try {
                Invoke-HostCommand -HostPath $activeHost -Command '--uninstall' -BrowserName $name | Write-Host
                $state = Get-RegistrationState -HostPath $activeHost -BrowserName $name
                if ($state.Registry -ne 'missing' -or $state.Manifest -ne 'missing') {
                    throw "Registration remains for $name."
                }
            } catch {
                $rollbackSafe = $false
                Write-Warning "Could not roll back registration for $name. $($_.Exception.Message)"
            }
        }
        if ($rollbackSafe) {
            try {
                # Restore the prior installation only after new registrations have been removed.
                if ($activated) {
                    Remove-OwnedInstallation $installation
                }
                if ($movedPrevious) {
                    [IO.Directory]::Move($backup, $installation)
                }
            } catch {
                Write-Warning "Could not fully restore the previous installation: $($_.Exception.Message)"
            }
        } else {
            Write-Warning "Installation files were retained to avoid dangling registrations: $installation"
        }
        if (Test-Path -LiteralPath $stage) {
            Write-Warning "Staging files were retained for inspection: $stage"
        }
        if (Test-Path -LiteralPath $backup) {
            Write-Warning "Previous installation retained: $backup"
        }
        throw $failure
    }

    # After successful activation and registration, remove only the verified superseded payload.
    if ($movedPrevious) {
        try {
            Remove-OwnedInstallation $backup
        } catch {
            Write-Warning "The update succeeded, but the previous installation remains at $backup."
        }
    }
    Write-Host "OILE installed: $installation"
    Write-Host "Chromium extension directory: $(Join-Path $installation 'extensions\chromium')"
    Write-Host "Gecko extension directory: $(Join-Path $installation 'extensions\gecko')"
    Write-Host "Configurator: $(Join-Path (Join-Path $installation 'bin') $configuratorName)"
    Write-Host 'Load the extension manually in each selected browser. Existing configuration was retained.'
}

function Show-OileStatus {
    param([string[]]$Browsers)

    # Status does not create any directories, write files or register browsers.
    if (-not (Test-Path -LiteralPath $installation)) {
        Write-Host 'OILE is not installed at the permanent location.'
        return
    }
    Assert-Directory $projectDirectory
    Assert-OwnedInstallation $installation
    $activeHost = Join-Path (Join-Path $installation 'bin') $hostName
    Write-Host "OILE installation: $installation"
    foreach ($name in $Browsers) {
        Invoke-HostCommand -HostPath $activeHost -Command '--status' -BrowserName $name | Write-Host
    }
}

function Uninstall-Oile {
    # Never delete the configuration directory; remove only the owned application payload.
    if (-not (Test-Path -LiteralPath $installation)) {
        Write-Host 'No permanent OILE installation found. No registration was changed.'
        return
    }
    Assert-Directory $projectDirectory
    Assert-OwnedInstallation $installation
    $activeHost = Join-Path (Join-Path $installation 'bin') $hostName
    $toRemove = @()
    foreach ($name in $allBrowsers) {
        $state = Get-RegistrationState -HostPath $activeHost -BrowserName $name
        if ($state.Registry -eq 'conflicting' -or $state.Manifest -eq 'conflicting') {
            throw "Conflicting registration for $name. No automatic uninstallation; inspect it first."
        }
        if ($state.Registry -eq 'matching' -or $state.Manifest -eq 'matching') {
            $toRemove += $name
        }
    }

    # Unregister all matching entries before removing the executable they reference.
    foreach ($name in $toRemove) {
        Invoke-HostCommand -HostPath $activeHost -Command '--uninstall' -BrowserName $name | Write-Host
        $state = Get-RegistrationState -HostPath $activeHost -BrowserName $name
        if ($state.Registry -ne 'missing' -or $state.Manifest -ne 'missing') {
            throw "Registration removal failed for $name; installation files were retained."
        }
    }
    Remove-OwnedInstallation $installation
    Write-Host 'OILE application files and matching per-user registrations were removed.'
    Write-Host 'The local configuration was retained. Remove the browser extensions manually.'
}

# Dispatch only the explicit local installer action; never run through Native Messaging.
switch ($Action) {
    'Install' {
        $repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
        Install-Oile -Repository $repository -Browsers $selectedBrowsers -BuildProfile $BuildProfile
    }
    'Status' {
        if ($selectedBrowsers.Count -eq 0) { $selectedBrowsers = $allBrowsers }
        Show-OileStatus -Browsers $selectedBrowsers
    }
    'Uninstall' {
        if ($selectedBrowsers.Count -gt 0) {
            throw 'Uninstall removes the permanent application for all registered browsers; do not specify -Browser.'
        }
        Uninstall-Oile
    }
}
