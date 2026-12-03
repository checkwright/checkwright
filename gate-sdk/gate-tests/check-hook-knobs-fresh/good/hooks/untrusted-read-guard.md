# Untrusted-read guard

<!-- hook-knobs:begin -->

| Knob | Kit | Shape | Default |
| --- | --- | --- | --- |
| `GUARD_KIT_UNTRUSTED_ROOTS` | guard-kit | indexed | `~/Downloads` |
| `GUARD_KIT_UNTRUSTED_PREFIXES` | guard-kit | scalar | (empty) |
| `GUARD_KIT_UNTRUSTED_HANDLERS` | guard-kit | scalar | `ls cp mv rm ln mkdir rmdir touch chmod stat du find xargs cd pushd test [ [[ echo printf realpath readlink basename dirname rsync cksum md5sum b2sum sha1sum sha224sum sha256sum sha384sum sha512sum shasum Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List` |

<!-- hook-knobs:end -->
