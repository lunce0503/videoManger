$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/../.."
cargo build --release
if ($LASTEXITCODE) { throw 'Build failed' }
$name = "videoManager-$env:USERNAME"
$user = [Security.Principal.WindowsIdentity]::GetCurrent().Name
$action = New-ScheduledTaskAction -Execute (Resolve-Path 'target/release/video-manager.exe').Path
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $user
$settings = New-ScheduledTaskSettingsSet -RestartCount 10 -RestartInterval (New-TimeSpan -Minutes 1) -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
Register-ScheduledTask -TaskName $name -Action $action -Trigger $trigger -Settings $settings -User $user -RunLevel Limited -Force
Start-ScheduledTask -TaskName $name
