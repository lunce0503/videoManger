@echo off
setlocal
cd /d "%~dp0"
set "dest=%LOCALAPPDATA%\videoManager"
if not exist "%dest%" mkdir "%dest%"
copy /y "video-manager.exe" "%dest%\video-manager.exe" || goto fail
powershell.exe -NoProfile -Command "$ErrorActionPreference='Stop'; $name='videoManager-'+$env:USERNAME; $user=[Security.Principal.WindowsIdentity]::GetCurrent().Name; $action=New-ScheduledTaskAction -Execute ($env:dest+'\video-manager.exe'); $trigger=New-ScheduledTaskTrigger -AtLogOn -User $user; $settings=New-ScheduledTaskSettingsSet -RestartCount 10 -RestartInterval (New-TimeSpan -Minutes 1) -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries; Register-ScheduledTask -TaskName $name -Action $action -Trigger $trigger -Settings $settings -User $user -RunLevel Limited -Force; Start-ScheduledTask -TaskName $name; $dir=if($env:VM_HOME){$env:VM_HOME}else{$env:LOCALAPPDATA+'\.videoManager'}; for($i=0;$i -lt 20;$i++){Start-Sleep -Milliseconds 500; if(Test-Path ($dir+'\state.json')){$key=(Get-Content -Raw -Encoding UTF8 ($dir+'\state.json')|ConvertFrom-Json).admin; $url='http://127.0.0.1:7810/'; try {Invoke-RestMethod ($url+'state') -Headers @{Authorization=('Bearer '+$key)} | Out-Null} catch {continue}; Start-Process ($url+'#'+$key); exit 0}}; throw 'Daemon did not respond'"
if errorlevel 1 goto fail
exit /b 0
:fail
echo Installation or startup failed. Check the errors above.
pause
exit /b 1
