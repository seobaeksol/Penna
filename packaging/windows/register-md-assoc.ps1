param(
    [string]$ExePath = (Join-Path $PSScriptRoot "penna.exe")
)

if (-not (Test-Path $ExePath)) {
    Write-Error "penna.exe not found at: $ExePath"
    exit 1
}

$resolved = (Resolve-Path $ExePath).Path
$progId = "Penna.Markdown"

New-Item -Path "HKCU:\Software\Classes\.md" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\.md" -Name "(Default)" -Value $progId

New-Item -Path "HKCU:\Software\Classes\.markdown" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\.markdown" -Name "(Default)" -Value $progId

New-Item -Path "HKCU:\Software\Classes\$progId" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$progId" -Name "(Default)" -Value "Penna Markdown Document"

New-Item -Path "HKCU:\Software\Classes\$progId\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$progId\DefaultIcon" -Name "(Default)" -Value "$resolved,0"

New-Item -Path "HKCU:\Software\Classes\$progId\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$progId\shell\open\command" -Name "(Default)" -Value "`"$resolved`" `"%1`""

Write-Output "Registered .md and .markdown file associations for current user -> $resolved"
