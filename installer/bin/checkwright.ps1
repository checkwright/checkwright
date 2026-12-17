#!/usr/bin/env pwsh
# spec: installer/SPEC.md §The install boundary — the second hand-kept bootstrap, authored against that section's five steps in the one language a native Windows host runs without a POSIX shell; installer/bin/checkwright.sh is its twin, not its original and not a transliteration of it
#
# usage: checkwright.ps1 [argv...]
#   Resolves, verifies and executes this package's gate binary. A dashless leading token is prefixed
#   with `--`; everything after it is forwarded verbatim.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# spec: installer/SPEC.md §The install boundary — step 5 forwards the caller's tokens through unrewritten, so the two settings that would rewrite them are pinned rather than inherited: 'Standard' stops the binder re-quoting the caller's tokens, and the native-error preference would otherwise turn the artifact's own non-zero status into a thrown exception and lose it
if (Test-Path Variable:PSNativeCommandArgumentPassing) { Set-Variable -Name PSNativeCommandArgumentPassing -Value 'Standard' }
if (Test-Path Variable:PSNativeCommandUseErrorActionPreference) { $PSNativeCommandUseErrorActionPreference = $false }

function Die {
    param([string] $Message, [string] $Help, [int] $Code = 2)
    [Console]::Error.WriteLine("checkwright: $Message")
    if ($Help) { [Console]::Error.WriteLine("  help: $Help") }
    exit $Code
}

$UNROSTERED_HELP = 'the support roster is fixed at pack time and this platform is not on it, so there is nothing to verify or run here and no adopter action to take.'

# spec: installer/SPEC.md §The install boundary — step 1: the package's own payload directory, resolved from the script's own location through the symlink chain, because npm installs a bin entry as a link and the unresolved path's parent is node_modules
function Resolve-InstallerRoot {
    $self = $PSCommandPath
    while ($true) {
        $item = Get-Item -LiteralPath $self -Force
        if (-not $item.LinkType) { break }
        $target = @($item.Target)[0]
        if (-not $target) { break }
        if (-not [System.IO.Path]::IsPathRooted($target)) {
            $target = Join-Path (Split-Path -Parent $self) $target
        }
        $self = $target
    }
    return (Split-Path -Parent (Split-Path -Parent $self))
}

# spec: installer/SPEC.md §The gate binary — the detector's whole input, factored out so a refusal can name what the host was detected AS rather than only that it mapped to nothing; the twin of installer/bin/checkwright.sh's host_shape()
function Get-HostShape {
    $rt = 'System.Runtime.InteropServices.RuntimeInformation' -as [type]
    if ($rt) {
        $p = [System.Runtime.InteropServices.OSPlatform]
        $os = ''
        if ($rt::IsOSPlatform($p::Windows)) { $os = 'windows' }
        elseif ($rt::IsOSPlatform($p::Linux)) { $os = 'linux' }
        elseif ($rt::IsOSPlatform($p::OSX)) { $os = 'darwin' }
        $arch = $rt::OSArchitecture.ToString()
    } else {
        # comment-tier-exempt: the runtime type is absent only on a Windows PowerShell below .NET 4.7.1, which is a Windows-only host by construction, so the environment's own architecture is the whole of what is left to read
        $os = 'windows'
        $arch = $env:PROCESSOR_ARCHITECTURE
    }
    return "$os/$arch"
}

# spec: installer/SPEC.md §Platform resolution — step 2: the twin of installer/bin/checkwright.sh's target_of_host(). It reads the platform and architecture off the runtime rather than shelling out to uname, because the host this half exists for need carry no POSIX shell at all
# spec: installer/SPEC.md §Platform resolution — every mapped triple here is the sole single-quoted operand of a `return` and the empty `return ''` is the no-mapping arm, which is the shape check-install-platforms extracts this detector's triple set from
function Get-HostTarget {
    switch -Regex (Get-HostShape) {
        '^windows/(x64|amd64)$' { return 'x86_64-pc-windows-msvc' }
        '^windows/arm64$'       { return 'aarch64-pc-windows-msvc' }
        '^linux/x64$'           { return 'x86_64-unknown-linux-gnu' }
        '^linux/arm64$'         { return 'aarch64-unknown-linux-gnu' }
        '^darwin/x64$'          { return 'x86_64-apple-darwin' }
        '^darwin/arm64$'        { return 'aarch64-apple-darwin' }
    }
    return ''
}

# spec: installer/SPEC.md §Platform resolution — the twin of installer/bin/checkwright.sh's fallback_of_target(): each fallback is the sole single-quoted operand of a `return`, and `return ''` is the no-fallback arm
function Get-FallbackTarget {
    param([string] $Target)
    switch ($Target) {
        'x86_64-unknown-linux-gnu'  { return 'x86_64-unknown-linux-musl' }
        'aarch64-unknown-linux-gnu' { return 'aarch64-unknown-linux-musl' }
    }
    return ''
}

# spec: installer/SPEC.md §Selection — step 4's probe: a start failure is the exception `&` throws, and a non-zero exit is the artifact's own answer
function Test-ArtifactRun {
    param([string] $Artifact)
    $ErrorActionPreference = 'Continue'
    $global:LASTEXITCODE = -1
    try {
        $null = & $Artifact --help 2>&1
        return ($LASTEXITCODE -eq 0)
    } catch {
        return $false
    }
}

# spec: installer/SPEC.md §Selection — step 3: the payload's own roster is read rather than a directory's presence inferred from — a platform never committed to and one whose artifact went missing are different answers, told apart by message and remedy
function Read-RosterLine {
    param([string] $Payload)
    $dir = Join-Path $Payload 'artifact'
    if (-not (Test-Path -LiteralPath $dir -PathType Container)) {
        Die "this host, detected as $(Get-HostShape), maps to no target this payload declares" $UNROSTERED_HELP
    }
    $roster = Join-Path $dir 'targets.list'
    if (-not (Test-Path -LiteralPath $roster -PathType Leaf)) {
        Die 'this payload carries prebuilt gate binaries but no target roster' `
            'the roster is copied verbatim beside them at pack time; artifacts without one cannot be selected from and the payload is broken, not narrower.'
    }
    return @(Get-Content -LiteralPath $roster)
}

function Get-Roster {
    param([string] $Payload)
    return @(Read-RosterLine -Payload $Payload |
        Where-Object { $_ -notmatch '^\s*(#|$)' } |
        ForEach-Object { $_.Trim() })
}

# spec: gate-sdk/SPEC.md §Consumer payload — the roster's two comment forms that are read, by word: retired, absent
function Get-NotedRelease {
    param([string] $Payload, [string] $Word, [string] $Target)
    if (-not $Target) { return '' }
    foreach ($line in @(Read-RosterLine -Payload $Payload)) {
        if ($line -cmatch "^# ${Word}: $([regex]::Escape($Target)) (\S+)$") { return $Matches[1] }
    }
    return ''
}

function Resolve-Pair {
    param([string] $Payload, [string] $Target)
    $src = Join-Path (Join-Path $Payload 'artifact') $Target
    $names = @(Get-ChildItem -LiteralPath $src -File -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -notlike '*.sha256' } | Sort-Object Name)
    if ($names.Count -ne 1 -or -not (Test-Path -LiteralPath ($names[0].FullName + '.sha256') -PathType Leaf)) {
        Die "the payload declares $Target but carries no complete artifact for it" `
            'a declared target whose binary or .sha256 sidecar is missing is a publisher defect you cannot act on; refusing rather than running a battery that silently shrank.' 1
    }
    return [pscustomobject]@{ Path = $names[0].FullName; Sidecar = $names[0].FullName + '.sha256' }
}

# spec: installer/SPEC.md §The install boundary — step 4, and the one step where this half is simpler than the POSIX one rather than parallel to it: PowerShell carries Get-FileHash, so there is no hasher to resolve between and this half reaches no refusal the POSIX one owes a resolution first
function Test-ArtifactDigest {
    param([string] $Artifact, [string] $Sidecar)
    $want = (@(Get-Content -LiteralPath $Sidecar -TotalCount 1) -split '\s+')[0]
    $got = (Get-FileHash -LiteralPath $Artifact -Algorithm SHA256).Hash
    # comment-tier-exempt: Get-FileHash returns upper-case hex where the sidecar was written by sha256sum in lower case, so the comparison folds case rather than the two halves disagreeing on a digest they both computed correctly
    if (-not $want -or $want.ToLowerInvariant() -ne $got.ToLowerInvariant()) {
        Die "the prebuilt gate binary does not match its published digest" `
            'nothing unverified is ever executed, so this refuses rather than warning. Re-download the package; a persistent mismatch means the artifact was altered after it was built.' 1
    }
}

# spec: installer/SPEC.md §Selection — the preferred candidate first; a candidate the roster lacks, or a verified one that does not run, passes to its fallback, and no refusal does
function Select-Artifact {
    param([string] $Payload)
    $declared = @(Get-Roster -Payload $Payload)
    $target = Get-HostTarget
    $fallback = Get-FallbackTarget -Target $target
    if (-not $target -or $declared -notcontains $target) {
        if (-not $fallback -or $declared -notcontains $fallback) {
            $last = Get-NotedRelease -Payload $Payload -Word 'retired' -Target $target
            if ($last) {
                Die "this host, detected as $(Get-HostShape), maps to $target, which this release no longer publishes; $last was the last release that carried it" `
                    "install that release instead: set CHECKWRIGHT_VERSION to $last for the one-line install, or run npx checkwright@$last init. It stays available and gets no further update."
            }
            $last = Get-NotedRelease -Payload $Payload -Word 'absent' -Target $target
            if ($last -ceq 'none') {
                Die "this host, detected as $(Get-HostShape), maps to $target, which this release shipped without, and no earlier release carries it" `
                    'there is nothing to install on this platform yet. The next release is expected to carry it.'
            }
            if ($last) {
                Die "this host, detected as $(Get-HostShape), maps to $target, which this release shipped without; $last is the last release that carries it" `
                    "install that release instead: set CHECKWRIGHT_VERSION to $last for the one-line install, or run npx checkwright@$last init. A tree already installed is unchanged and keeps working, and the next release is expected to carry this platform again."
            }
            Die "this host, detected as $(Get-HostShape), maps to no target this payload declares" $UNROSTERED_HELP
        }
        $target = $fallback
        $fallback = ''
    }
    $pair = Resolve-Pair -Payload $Payload -Target $target
    Test-ArtifactDigest -Artifact $pair.Path -Sidecar $pair.Sidecar
    if (-not $fallback -or (Test-ArtifactRun -Artifact $pair.Path)) { return $pair }
    if ($declared -notcontains $fallback) {
        Die "the $target gate binary does not run on this host, and this payload carries no fallback for it" `
            'no adopter action; report the host, the triple and the release.'
    }
    $pair = Resolve-Pair -Payload $Payload -Target $fallback
    Test-ArtifactDigest -Artifact $pair.Path -Sidecar $pair.Sidecar
    return $pair
}

$INSTALLER = Resolve-InstallerRoot
$PAYLOAD = Join-Path $INSTALLER 'payload'
if (-not (Test-Path -LiteralPath $PAYLOAD -PathType Container)) {
    Die 'this package carries no payload' `
        "the bootstrap runs the gate binary out of the package's own payload/, assembled at pack time; run it from an installed package, not from a source checkout."
}

$selected = Select-Artifact -Payload $PAYLOAD

# spec: installer/SPEC.md §The install boundary — step 5 is execute and not install: the artifact runs in place out of the payload, where the step above just verified it, under one unconditional argv rule — a dashless leading token is prefixed with `--` and everything after it is forwarded verbatim. The rule introduces no verb table into either bootstrap, so the two halves agree on the verb word instead of one forwarding it and the other consuming it
$forward = @($args)
if ($forward.Count -gt 0 -and $forward[0] -notlike '-*') {
    $forward[0] = '--' + $forward[0]
}
& $selected.Path @forward
exit $LASTEXITCODE
