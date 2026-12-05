LIVENESS READER — a copy-out starting point for a `DELEGATION_KIT_LIVENESS_CMD` override whose producers run off the host, a CI run or a scheduler job. Copy one worked reader into your tree, keep its contract, and edit its kinds. Owned by delegation-kit/SPEC.md §The turn-end liveness hook, which states the exit classes the hook reads and its wait bound.

## The contract

- **Exit 0 when no producer is live, exit 1 when one is, exit 3 when any sample failed.** Never exit 0 on a failed sample.
- **Compose, don't replace.** Run the default reader first, the gate binary's `check-producer-liveness` over the scratch dir the hook appends, then sample each off-host record. Resolve the set as the default does: exit 3 wins over 1, which wins over 0.
- **Off-host records live beside, never inside, `*.run`.** Write one file per off-host producer under the scratch dir with an extension of your own, the examples' `*.job`, holding its kind and its id. A `*.run` record is the gate's grammar and is read by the gate.
- **Map every sample to live, dead or unknown.** Read the sampling command's exit code and its first output token; a value the map does not name is unknown, and unknown exits 3.
- **Bound your own sample under the hook's wait bound** (delegation-kit/SPEC.md §The turn-end liveness hook), and exit 3 when it expires, whatever the stopped sample exits with. Stop the sample at your deadline and kill it outright after a short grace, both seconds inside the bound. Bound every wait on the sample, its output included: a descendant can hold that open past the sample's exit or kill.
- **Retract on completion.** Delete a `*.job` record once its producer is dead, as a `*.run` record is deleted.

## The record

Your launch step writes one line per off-host producer, in a file of its own under the scratch dir:

```
kind=<kind> id=<id>
```

The worked readers know two kinds. `ci` is a CI run, sampled by `gh run view <id> --json status --jq .status`: `queued`, `in_progress`, `waiting`, `requested` and `pending` are live, `completed` is dead, anything else is unknown. `sched` is a scheduler job: replace `scheduler-status` with your scheduler's status command and the two state lists with its states. Left as shipped, every `sched` record is unknown and the reader exits 3.

## The POSIX reader

Register it with the interpreter as the first element, and name the gate binary by an absolute path so a worktree-isolated dispatch resolves it (delegation-kit/SPEC.md §The turn-end liveness hook). The hook appends the scratch dir.

```
DELEGATION_KIT_LIVENESS_CMD[] = sh
DELEGATION_KIT_LIVENESS_CMD[] = scripts/liveness-reader.sh
DELEGATION_KIT_LIVENESS_CMD[] = /absolute/path/to/the/gate/binary
```

```sh
#!/bin/sh
gate=$1
dir=$2
deadline=$(( $(date +%s) + 6 ))
out="$dir/.liveness-sample.$$"
trap 'rm -f "$out"' EXIT

"$gate" check-producer-liveness "$dir" >/dev/null 2>/dev/null
case $? in
    0) worst=0 ;;
    1) worst=1 ;;
    *) exit 3 ;;
esac

sample() {
    left=$(( deadline - $(date +%s) ))
    [ "$left" -gt 0 ] || return 1
    "$@" >"$out" 2>/dev/null & p=$!
    { sleep "$left"; kill "$p"; sleep 1; kill -9 "$p"; } >/dev/null 2>/dev/null & w=$!
    wait "$p" 2>/dev/null; rc=$?
    kill "$w" 2>/dev/null
    [ "$rc" -eq 0 ] && [ "$(date +%s)" -lt "$deadline" ] || return 1
    first=''
    read -r first _ <"$out" || :
}

ci() {
    sample gh run view "$1" --json status --jq .status || return 3
    case $first in
        queued|in_progress|waiting|requested|pending) return 1 ;;
        completed) return 0 ;;
        *) return 3 ;;
    esac
}

sched() {
    sample scheduler-status "$1" || return 3
    case $first in
        PENDING|RUNNING) return 1 ;;
        COMPLETED|FAILED|CANCELLED) return 0 ;;
        *) return 3 ;;
    esac
}

for rec in "$dir"/*.job; do
    [ -e "$rec" ] || continue
    k='' i=''
    { read -r k i || [ -n "$k" ]; } < "$rec" || exit 3
    kind=${k#kind=}
    id=${i#id=}
    [ "$kind" != "$k" ] && [ "$id" != "$i" ] && [ -n "$id" ] || exit 3
    case $kind in
        ci) ci "$id" ;;
        sched) sched "$id" ;;
        *) exit 3 ;;
    esac
    case $? in
        0) ;;
        1) worst=1 ;;
        *) exit 3 ;;
    esac
done
exit "$worst"
```

## The PowerShell reader

Register it the same way, the PowerShell host as the first element:

```
DELEGATION_KIT_LIVENESS_CMD[] = pwsh
DELEGATION_KIT_LIVENESS_CMD[] = -NoProfile
DELEGATION_KIT_LIVENESS_CMD[] = -File
DELEGATION_KIT_LIVENESS_CMD[] = scripts/liveness-reader.ps1
DELEGATION_KIT_LIVENESS_CMD[] = C:\absolute\path\to\the\gate\binary.exe
```

```powershell
param([string]$Gate, [string]$Dir)
trap { exit 3 }
$deadline = (Get-Date).AddSeconds(6)

& $Gate check-producer-liveness $Dir *> $null
switch ($LASTEXITCODE) {
    0 { $worst = 0 }
    1 { $worst = 1 }
    default { exit 3 }
}

function Sample([string]$Exe, [string[]]$ArgList) {
    $left = ($deadline - (Get-Date)).TotalMilliseconds
    if ($left -le 0) { return $null }
    $path = Get-Command $Exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $path) { return $null }
    $psi = [System.Diagnostics.ProcessStartInfo]::new($path.Source)
    foreach ($a in $ArgList) { $psi.ArgumentList.Add($a) }
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.UseShellExecute = $false
    $p = [System.Diagnostics.Process]::Start($psi)
    $first = $p.StandardOutput.ReadLineAsync()
    $null = $p.StandardError.ReadToEndAsync()
    if (-not $p.WaitForExit([int]$left)) {
        try { $p.Kill($true) } catch { }
        return $null
    }
    if ($p.ExitCode -ne 0) { return $null }
    $left = [Math]::Max(($deadline - (Get-Date)).TotalMilliseconds, 0)
    if (-not $first.Wait([int]$left)) { return $null }
    return ($first.Result -split '\s+' | Where-Object { $_ } | Select-Object -First 1)
}

function Ci([string]$Id) {
    $tok = Sample 'gh' @('run', 'view', $Id, '--json', 'status', '--jq', '.status')
    if ($tok -cin 'queued', 'in_progress', 'waiting', 'requested', 'pending') { return 1 }
    if ($tok -ceq 'completed') { return 0 }
    return 3
}

function Sched([string]$Id) {
    $tok = Sample 'scheduler-status' @($Id)
    if ($tok -cin 'PENDING', 'RUNNING') { return 1 }
    if ($tok -cin 'COMPLETED', 'FAILED', 'CANCELLED') { return 0 }
    return 3
}

$records = Get-ChildItem -LiteralPath $Dir -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -eq '.job' }
foreach ($rec in $records) {
    $line = Get-Content -LiteralPath $rec.FullName -TotalCount 1
    if ($line -cnotmatch '^kind=(\S+) id=(\S+)$') { exit 3 }
    $id = $Matches[2]
    $state = switch -CaseSensitive ($Matches[1]) {
        'ci' { Ci $id }
        'sched' { Sched $id }
        default { 3 }
    }
    if ($state -eq 3) { exit 3 }
    if ($state -eq 1) { $worst = 1 }
}
exit $worst
```
