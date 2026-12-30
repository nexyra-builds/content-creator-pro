# CC-11 / CC-16 / CC-17. Package only the prepared native payload.
# Optional signing uses a pre-imported CurrentUser\My certificate selected by
# WINDOWS_SIGNING_THUMBPRINT. No private key or PFX password is read or logged.
# NSIS compiler and /S documentation: https://nsis.sourceforge.io/Docs/Chapter3.html
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Payload,
    [Parameter(Mandatory)][string]$Output,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+(?:\.\d+)?$')][string]$Version,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{40}$')][string]$SourceSha
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Run Windows packaging on the native Windows CI runner with PowerShell 7.' }
if (@($Version.Split('.') | Where-Object { [uint64]$_ -gt 65535 }).Count) {
    throw 'Each Windows version component must fit in an unsigned 16-bit value.'
}
$payloadPath = (Resolve-Path -LiteralPath $Payload).ProviderPath.TrimEnd('\')
$outputPath = [IO.Path]::GetFullPath($Output).TrimEnd('\')
if ($outputPath.Equals($payloadPath, [StringComparison]::OrdinalIgnoreCase) -or
    $outputPath.StartsWith($payloadPath + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Output must be outside the input payload.'
}
if (-not (Test-Path -LiteralPath $payloadPath -PathType Container)) { throw 'Payload is not a directory.' }
$required = @('creator-desktop.exe', 'creator-analysis.exe', 'creator-capture.exe',
    'creator-render.exe', 'creator-animation.exe', 'ffmpeg.exe', 'ffprobe.exe', 'LICENSE',
    'resources\icon.ico', 'runtime-manifest.json')
foreach ($relative in $required) {
    if (-not (Test-Path -LiteralPath (Join-Path $payloadPath $relative) -PathType Leaf)) {
        throw "Required staged file is missing: $relative"
    }
}
$entries = @(Get-Item -LiteralPath $payloadPath) + @(Get-ChildItem -LiteralPath $payloadPath -Recurse -Force)
foreach ($entry in $entries) {
    if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "The prepared payload must not contain links or reparse points: $($entry.Name)"
    }
}
$manifestBytes = [IO.File]::ReadAllBytes((Join-Path $payloadPath 'runtime-manifest.json'))
$manifest = [Text.Encoding]::UTF8.GetString($manifestBytes) | ConvertFrom-Json -Depth 64
if ($manifest.schema -ne 1 -or $manifest.version -cne $Version -or
    $manifest.source_sha -ine $SourceSha -or $manifest.target -cne 'x86_64-pc-windows-msvc') {
    throw 'The runtime manifest does not match this version, source revision and Windows x64 target.'
}
if ($manifest.toolchain -isnot [string] -or [string]::IsNullOrWhiteSpace($manifest.toolchain) -or
    $null -eq $manifest.media -or $manifest.files -isnot [array] -or $manifest.files.Count -eq 0) {
    throw 'The runtime manifest is missing toolchain, media provenance or its complete file inventory.'
}
$manifestDigest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($manifestBytes)).ToLowerInvariant()
$expected = [Collections.Generic.Dictionary[string, object]]::new([StringComparer]::OrdinalIgnoreCase)
foreach ($record in $manifest.files) {
    if ($record.path -isnot [string] -or $record.path -match '[\\:\x00-\x1f]' -or
        $record.path.StartsWith('/') -or @($record.path.Split('/') | Where-Object { $_ -in @('', '.', '..') }).Count -or
        $record.path -ieq 'runtime-manifest.json' -or $record.sha256 -notmatch '^[0-9a-fA-F]{64}$' -or
        ($record.size -isnot [long] -and $record.size -isnot [int]) -or $record.size -lt 0) {
        throw 'The runtime manifest contains an invalid path, size or digest.'
    }
    if (-not $expected.TryAdd($record.path, $record)) { throw 'The runtime manifest repeats a Windows file path.' }
}
$compiler = Get-Command makensis.exe -ErrorAction SilentlyContinue
if (-not $compiler) {
    $candidate = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe'
    if (Test-Path -LiteralPath $candidate -PathType Leaf) { $compiler = Get-Item -LiteralPath $candidate }
}
if (-not $compiler) { throw 'Install the pinned NSIS 3.13 compiler before packaging.' }
$compilerPath = if ($compiler -is [Management.Automation.CommandInfo]) { $compiler.Source } else { $compiler.FullName }
$compilerVersion = (& $compilerPath /VERSION | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $compilerVersion -ne 'v3.13') {
    throw "Expected NSIS v3.13, received '$compilerVersion'."
}
$thumbprint = [string]$env:WINDOWS_SIGNING_THUMBPRINT
$signingEnabled = -not [string]::IsNullOrEmpty($thumbprint)
$certificate = $null
$signTool = $null
if ($signingEnabled) {
    if ($thumbprint -notmatch '^[0-9a-fA-F]{40}$') { throw 'WINDOWS_SIGNING_THUMBPRINT must be exactly 40 hexadecimal characters.' }
    $thumbprint = $thumbprint.ToUpperInvariant()
    $certificate = Get-Item -LiteralPath "Cert:\CurrentUser\My\$thumbprint"
    $now = [DateTime]::UtcNow
    $codeSigning = @($certificate.Extensions | Where-Object {
        $_ -is [Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension]
    } | ForEach-Object { $_.EnhancedKeyUsages } | Where-Object { $_.Value -eq '1.3.6.1.5.5.7.3.3' })
    if (-not $certificate.HasPrivateKey -or $codeSigning.Count -eq 0 -or
        $certificate.NotBefore.ToUniversalTime() -gt $now -or $certificate.NotAfter.ToUniversalTime() -le $now -or
        [string]::IsNullOrWhiteSpace($certificate.Subject)) {
        throw 'The selected Windows certificate must be current, identify its subject, permit code signing and have its private key.'
    }
    $sdkRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $signTool = Get-ChildItem -Path (Join-Path $sdkRoot '*\x64\signtool.exe') -File |
        Where-Object { $_.Directory.Parent.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
        Sort-Object { [Version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
    if (-not $signTool) { throw 'Configured signing requires the Windows SDK x64 signtool.exe.' }
}
[IO.Directory]::CreateDirectory($outputPath) | Out-Null
$names = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'installer_names.json') | ConvertFrom-Json
$artifactName = $names.exe.Replace('{version}', $Version)
$artifact = Join-Path $outputPath $artifactName
if (Test-Path -LiteralPath $artifact) { throw "Refusing to overwrite an existing candidate: $artifactName" }
$msiName = $names.msi.Replace('{version}', $Version)
$msi = Join-Path $outputPath $msiName
if (Test-Path -LiteralPath $msi) { throw "Refusing to overwrite $msiName" }
$buildPath = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
[IO.Directory]::CreateDirectory($buildPath) | Out-Null

function ConvertTo-NsisLiteral([string]$Value) {
    if ($Value.IndexOfAny([char[]]"`r`n`0") -ge 0) { throw 'A payload path contains a control character.' }
    return $Value.Replace('$', '$$').Replace('"', '$\"')
}

try {
    $stage = Join-Path $buildPath 'payload'
    [IO.Directory]::CreateDirectory($stage) | Out-Null
    Get-ChildItem -LiteralPath $payloadPath -Force | Copy-Item -Destination $stage -Recurse -Force
    foreach ($entry in @(Get-ChildItem -LiteralPath $stage -Recurse -Force)) {
        if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'The copied payload contains a reparse point.' }
    }
    $files = @(Get-ChildItem -LiteralPath $stage -File -Recurse -Force | Sort-Object FullName)
    $inventory = @($files | ForEach-Object {
        $relative = [IO.Path]::GetRelativePath($stage, $_.FullName).Replace('\', '/')
        $digest = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($relative -ceq 'runtime-manifest.json') {
            if ($digest -ne $manifestDigest) { throw 'The runtime manifest changed while staging the installer.' }
        } else {
            if (-not $expected.ContainsKey($relative)) { throw "Unlisted payload file: $relative" }
            $record = $expected[$relative]
            if ($record.path -cne $relative -or $record.size -ne $_.Length -or $record.sha256 -ine $digest) {
                throw "Payload integrity mismatch: $relative"
            }
            $null = $expected.Remove($relative)
        }
        [ordered]@{ path = $relative; bytes = $_.Length; sha256 = $digest }
    })
    if ($expected.Count -ne 0 -or $files.Count -ne $manifest.files.Count + 1) {
        throw 'The copied payload does not have the exact manifest file set.'
    }
    $signHook = Join-Path $buildPath 'sign-artifact.ps1'
    $signRecords = Join-Path $buildPath 'signing-records.jsonl'
    if ($signingEnabled) {
        # This same protected build hook signs the publisher executables, the
        # NSIS-generated uninstaller before embedding, and the finished EXE.
        # NSIS !uninstfinalize requires an actual zero exit; no signing fallback.
        $hook = @'
param([Parameter(Mandatory)][string]$Artifact,
      [Parameter(Mandatory)][ValidateSet('publisher','uninstaller','installer','msi')][string]$Kind)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
try {
    $file = Get-Item -LiteralPath $Artifact
    if ($file.PSIsContainer -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Signing requires a regular artifact file.'
    }
    & $env:CCPRO_WINDOWS_SIGNTOOL sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /s My /sha1 $env:WINDOWS_SIGNING_THUMBPRINT $file.FullName 2>&1 |
        Tee-Object -FilePath $env:CCPRO_WINDOWS_SIGNING_LOG -Append
    if ($LASTEXITCODE -ne 0) { throw "Windows signing or timestamping failed with exit code $LASTEXITCODE." }
    & $env:CCPRO_WINDOWS_SIGNTOOL verify /pa /all /v $file.FullName 2>&1 |
        Tee-Object -FilePath $env:CCPRO_WINDOWS_SIGNING_LOG -Append
    if ($LASTEXITCODE -ne 0) { throw "Authenticode verification failed with exit code $LASTEXITCODE." }
    $signature = Get-AuthenticodeSignature -LiteralPath $file.FullName
    if ($signature.Status -ne 'Valid' -or $null -eq $signature.SignerCertificate -or
        $signature.SignerCertificate.Thumbprint -ine $env:WINDOWS_SIGNING_THUMBPRINT -or
        $signature.SignerCertificate.Subject -cne $env:CCPRO_WINDOWS_SIGNING_SUBJECT -or
        $null -eq $signature.TimeStamperCertificate) {
        throw 'The verified artifact must have the selected publisher certificate and an RFC3161 timestamp.'
    }
    $record = [ordered]@{ kind = $Kind;
        filename = $(if ($Kind -eq 'uninstaller') { 'Uninstall.exe' } else { $file.Name });
        sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant();
        bytes = (Get-Item -LiteralPath $file.FullName).Length;
        certificate_thumbprint = $signature.SignerCertificate.Thumbprint;
        subject = $signature.SignerCertificate.Subject;
        timestamp_certificate_thumbprint = $signature.TimeStamperCertificate.Thumbprint;
        authenticode_verified = $true }
    [IO.File]::AppendAllText($env:CCPRO_WINDOWS_SIGNING_RECORDS, ($record | ConvertTo-Json -Compress) + "`n", [Text.UTF8Encoding]::new($false))
    exit 0
} catch {
    Write-Error $_ -ErrorAction Continue
    exit 1
}
'@
        [IO.File]::WriteAllText($signHook, $hook, [Text.UTF8Encoding]::new($false))
        $env:CCPRO_WINDOWS_SIGNTOOL = $signTool.FullName
        $env:CCPRO_WINDOWS_SIGNING_SUBJECT = $certificate.Subject
        $env:CCPRO_WINDOWS_SIGNING_LOG = Join-Path $outputPath "$artifactName.signing.log"
        $env:CCPRO_WINDOWS_SIGNING_RECORDS = $signRecords
        foreach ($publisherFile in @('creator-desktop.exe', 'creator-analysis.exe', 'creator-capture.exe',
                'creator-render.exe', 'creator-animation.exe')) {
            & (Join-Path $PSHOME 'pwsh.exe') -NoProfile -NonInteractive -File $signHook -Artifact (Join-Path $stage $publisherFile) -Kind publisher
            if ($LASTEXITCODE -ne 0) { throw "Publisher signing failed: $publisherFile" }
        }
        # Worker integrity checks run against the installed, signed bytes.
        foreach ($record in $manifest.files) {
            if ($record.path -match '^creator-[a-z]+\.exe$') {
                $signedFile = Get-Item -LiteralPath (Join-Path $stage $record.path)
                $record.size = $signedFile.Length
                $record.sha256 = (Get-FileHash -LiteralPath $signedFile.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
            }
        }
        $signedManifest = Join-Path $stage 'runtime-manifest.json'
        [IO.File]::WriteAllText($signedManifest, ($manifest | ConvertTo-Json -Depth 64 -Compress), [Text.UTF8Encoding]::new($false))
        $manifestDigest = (Get-FileHash -LiteralPath $signedManifest -Algorithm SHA256).Hash.ToLowerInvariant()
        # FFmpeg, FFprobe and other vendor files retain their original verified
        # bytes. Only the explicit publisher-owned list above may be re-signed.
        $inventory = @($files | ForEach-Object {
            [ordered]@{ path = [IO.Path]::GetRelativePath($stage, $_.FullName).Replace('\', '/');
                bytes = (Get-Item -LiteralPath $_.FullName).Length;
                sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() }
        })
    }
    $release = [ordered]@{ schema = 1; product = 'Content Creator Pro by Nexyra'; version = $Version;
        source_sha = $SourceSha.ToLowerInvariant(); target = 'x86_64-pc-windows-msvc';
        toolchain = $manifest.toolchain; media = $manifest.media; runtime_manifest_sha256 = $manifestDigest;
        runtime_manifest_role = 'installed-runtime';
        channel = $(if ($signingEnabled) { 'signed-windows-preview' } else { 'unsigned-preview' });
        publisher_signature_verified = $signingEnabled; payload = $inventory;
        signing = $(if ($signingEnabled) { [ordered]@{ certificate_thumbprint = $thumbprint; subject = $certificate.Subject;
            sdk_version = $signTool.Directory.Parent.Name; signtool_version = $signTool.VersionInfo.FileVersion;
            digest = 'SHA256'; timestamp_url = 'http://timestamp.digicert.com'; timestamp_digest = 'SHA256' } } else { $null }) }
    $metadata = Join-Path $stage 'release.json'
    if (Test-Path -LiteralPath $metadata) { throw 'release.json is reserved for candidate metadata.' }
    [IO.File]::WriteAllText($metadata, ($release | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))
    # Give NSIS the most compression workspace for the largest native libraries.
    $files = @(Get-ChildItem -LiteralPath $stage -File -Recurse -Force |
        Sort-Object -Property @{ Expression = 'Length'; Descending = $true }, FullName)
    $payloadBytes = ($files | Measure-Object -Property Length -Sum).Sum
    Write-Host "NSIS per-file LZMA input: $($files.Count) files, $payloadBytes bytes unpacked"
    foreach ($large in ($files | Select-Object -First 10)) {
        Write-Host "  $($large.Length) bytes  $([IO.Path]::GetRelativePath($stage, $large.FullName))"
    }
    if ($files[0].Length -gt [int]::MaxValue) {
        throw "Single file exceeds the NSIS file size limit: $($files[0].Name)"
    }
    $install = [Collections.Generic.List[string]]::new()
    $uninstall = [Collections.Generic.List[string]]::new()
    $lockCheck = [Collections.Generic.List[string]]::new()
    $install.Add('!macro InstallPayload')
    $uninstall.Add('!macro UninstallPayload')
    $lockCheck.Add('!macro CheckOwnedCodeLocks')
    $lockCheck.Add('  !insertmacro CheckOwnedDirectory "$INSTDIR"')
    foreach ($folder in @(Get-ChildItem -LiteralPath $stage -Directory -Recurse -Force)) {
        $relative = ConvertTo-NsisLiteral ([IO.Path]::GetRelativePath($stage, $folder.FullName))
        $lockCheck.Add('  !insertmacro CheckOwnedDirectory "$INSTDIR\' + $relative + '"')
    }
    foreach ($file in $files) {
        $relative = [IO.Path]::GetRelativePath($stage, $file.FullName)
        if ($relative -ieq 'Uninstall.exe') { throw 'Uninstall.exe is reserved for the package uninstaller.' }
        $folder = [IO.Path]::GetDirectoryName($relative)
        $destination = if ($folder) { '$INSTDIR\' + (ConvertTo-NsisLiteral $folder) } else { '$INSTDIR' }
        $install.Add('  SetOutPath "' + $destination + '"')
        $install.Add('  File "' + (ConvertTo-NsisLiteral $file.FullName) + '"')
        $owned = '$INSTDIR\' + (ConvertTo-NsisLiteral $relative)
        $uninstall.Add('  !insertmacro DeleteOwnedFile "' + $owned + '"')
        if ($file.Extension -in @('.exe', '.dll')) {
            $lockCheck.Add('  !insertmacro CheckCodeFile "' + $owned + '"')
        }
    }
    # Remove only empty directories created by this payload, deepest first.
    # No wildcard Delete, RMDir /r, profile cleanup or project-file deletion.
    foreach ($folder in @(Get-ChildItem -LiteralPath $stage -Directory -Recurse -Force | Sort-Object { $_.FullName.Length } -Descending)) {
        $relative = ConvertTo-NsisLiteral ([IO.Path]::GetRelativePath($stage, $folder.FullName))
        $uninstall.Add('  RMDir "$INSTDIR\' + $relative + '"')
    }
    $install.Add('!macroend'); $uninstall.Add('!macroend'); $lockCheck.Add('!macroend')
    $include = Join-Path $buildPath 'payload.nsh'
    [IO.File]::WriteAllLines($include, @($install) + @($uninstall) + @($lockCheck), [Text.UTF8Encoding]::new($true))
    $compiled = Join-Path $buildPath $artifactName
    $numericVersion = if ($Version.Split('.').Count -eq 3) { "$Version.0" } else { $Version }
    $defines = @('/NOCONFIG', "/DNUMERIC_VERSION=$numericVersion", '/V3', "/DVERSION=$Version", "/DSOURCE_SHA=$($SourceSha.ToLowerInvariant())",
        "/DOUTFILE=$compiled", "/DPAYLOAD_INCLUDE=$include", "/DPAYLOAD_ICON=$(Join-Path $stage 'resources\icon.ico')")
    if ($signingEnabled) {
        $defines += @('/DSIGN_WINDOWS', "/DSIGN_PWSH=$(Join-Path $PSHOME 'pwsh.exe')", "/DSIGN_HOOK=$signHook")
    }
    & $compilerPath @defines (Join-Path $PSScriptRoot 'windows.nsi') 2>&1 |
        Tee-Object -FilePath (Join-Path $outputPath "$artifactName.build.log")
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $compiled -PathType Leaf)) {
        throw "NSIS failed with exit code $LASTEXITCODE packing $payloadBytes unpacked bytes. No installer was published."
    }
    if ($signingEnabled) {
        & (Join-Path $PSHOME 'pwsh.exe') -NoProfile -NonInteractive -File $signHook -Artifact $compiled -Kind installer
        if ($LASTEXITCODE -ne 0) { throw 'The finished installer could not be signed and verified.' }
        $records = @(Get-Content -LiteralPath $signRecords | ForEach-Object { $_ | ConvertFrom-Json })
        if (@($records | Where-Object kind -eq 'publisher').Count -ne 5 -or
            @($records | Where-Object kind -eq 'uninstaller').Count -ne 1 -or
            @($records | Where-Object kind -eq 'installer').Count -ne 1) {
            throw 'Required publisher, uninstaller or installer signing evidence is missing.'
        }
        $release.signing['verified_artifacts'] = $records
    }
    $digest = (Get-FileHash -LiteralPath $compiled -Algorithm SHA256).Hash.ToLowerInvariant()
    $release['installer'] = [ordered]@{ filename = $artifactName; sha256 = $digest;
        bytes = (Get-Item -LiteralPath $compiled).Length; compiler = $compilerVersion;
        silent_arguments = '/S'; successful_exit_code = 0; native_lifecycle_verified = $false;
        publisher_signature_verified = $signingEnabled }
    # CC-18. Both formats consume exactly the same post-signing payload.
    $compiledMsi = Join-Path $buildPath $msiName
    $wix = Join-Path $env:RUNNER_TEMP 'ccpro-wix\wix.exe'
    & $wix build (Join-Path $PSScriptRoot 'Product.wxs') -arch x64 -d "ProductVersion=$Version" `
        -b "Payload=$stage" -intermediateFolder (Join-Path $buildPath 'obj') -o $compiledMsi 2>&1 |
        Tee-Object -FilePath (Join-Path $outputPath "$msiName.build.log")
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $compiledMsi -PathType Leaf)) {
        throw "WiX build or MSI validation failed with exit code $LASTEXITCODE."
    }
    if ($signingEnabled) {
        & (Join-Path $PSHOME 'pwsh.exe') -NoProfile -NonInteractive -File $signHook -Artifact $compiledMsi -Kind msi
        if ($LASTEXITCODE -ne 0) { throw 'MSI signing or verification failed.' }
        $release.signing['verified_artifacts'] = @(Get-Content -LiteralPath $signRecords | ForEach-Object { $_ | ConvertFrom-Json })
    }
    $msiDigest = (Get-FileHash -LiteralPath $compiledMsi -Algorithm SHA256).Hash.ToLowerInvariant()
    $release['msi'] = [ordered]@{ filename = $msiName; sha256 = $msiDigest;
        bytes = (Get-Item -LiteralPath $compiledMsi).Length; compiler = 'WiX 5.0.2';
        upgrade_code = 'AA6038BE-2E0E-43EF-865B-764608B373E1'; publisher_signature_verified = $signingEnabled }
    Copy-Item (Join-Path $stage 'runtime-manifest.json') (Join-Path $outputPath 'runtime-windows.json')
    [IO.File]::Move($compiledMsi, $msi)
    [IO.File]::WriteAllText("$msi.sha256", "$msiDigest  $msiName`n", [Text.UTF8Encoding]::new($false))
    [IO.File]::Move($compiled, $artifact)
    [IO.File]::WriteAllText("$artifact.sha256", "$digest  $artifactName`n", [Text.UTF8Encoding]::new($false))
    [IO.File]::WriteAllText("$artifact.inventory.json", ($release | ConvertTo-Json -Depth 8), [Text.UTF8Encoding]::new($false))
    Write-Host "Created $($release.channel): $artifactName"
} finally {
    # This unique directory was created above and contains only packaging scratch.
    Remove-Item -LiteralPath $buildPath -Recurse -Force
    Remove-Item Env:CCPRO_WINDOWS_SIGNTOOL, Env:CCPRO_WINDOWS_SIGNING_SUBJECT,
        Env:CCPRO_WINDOWS_SIGNING_LOG, Env:CCPRO_WINDOWS_SIGNING_RECORDS -ErrorAction SilentlyContinue
}
