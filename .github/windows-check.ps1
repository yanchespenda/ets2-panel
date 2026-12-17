# Checks the built files on a real Windows, with a made-up Steam library in
# place of the game. Changes the registry and Documents, so it is meant for CI.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

function Check($name, $ok, $details) {
    if (-not $ok) { Write-Host $details; throw "FAILED: $name" }
    Write-Host "ok: $name"
}

$root = Join-Path $env:RUNNER_TEMP 'ets2 check'
$app = "$root\app"
$library = "$root\Library"
$bin = "$library\steamapps\common\Euro Truck Simulator 2\bin\win_x64"
New-Item -ItemType Directory -Force $app, $bin, "$root\Steam\steamapps" | Out-Null
Copy-Item target\release\ets2-panel.exe, target\release\ets2_panel_plugin.dll $app
$panel = "$app\ets2-panel.exe"

# The game loads the DLL like this.
$dll = [System.Runtime.InteropServices.NativeLibrary]::Load("$app\ets2_panel_plugin.dll")
foreach ($name in 'scs_telemetry_init', 'scs_telemetry_shutdown', 'scs_input_init', 'scs_input_shutdown') {
    $address = [IntPtr]::Zero
    Check "DLL exports $name" ([System.Runtime.InteropServices.NativeLibrary]::TryGetExport($dll, $name, [ref]$address))
}
[System.Runtime.InteropServices.NativeLibrary]::Free($dll)

# Steam: the game is in a second library, found through the registry.
New-Item -Force 'HKCU:\Software\Valve\Steam' | Out-Null
Set-ItemProperty 'HKCU:\Software\Valve\Steam' SteamPath ("$root\Steam" -replace '\\', '/')
$escaped = $library -replace '\\', '\\'
Set-Content "$root\Steam\steamapps\libraryfolders.vdf" "`"libraryfolders`" { `"0`" { `"path`" `"$escaped`" } }"
Copy-Item server\tests\fixtures\appmanifest_227300.acf "$library\steamapps"
Copy-Item "$env:SystemRoot\System32\PING.EXE" "$bin\eurotrucks2.exe"

$output = & $panel plugin install 2>&1 | Out-String
Check 'finds the game through Steam and installs' ($LASTEXITCODE -eq 0 -and (Test-Path "$bin\plugins\ets2_panel_plugin.dll")) $output

$game = Start-Process "$bin\eurotrucks2.exe" '-n 30 127.0.0.1' -PassThru -WindowStyle Hidden
Start-Sleep 1
foreach ($command in 'install', 'uninstall') {
    $output = & $panel plugin $command 2>&1 | Out-String
    Check "refuses to $command while the game runs" ($LASTEXITCODE -ne 0 -and $output -match 'Euro Truck Simulator 2 is running') $output
}
Stop-Process $game
$game.WaitForExit()

# doctor: first everything is off, then everything is on.
$output = & $panel doctor 2>&1 | Out-String
Check 'doctor fails without the game' ($LASTEXITCODE -ne 0 -and $output -match 'FAIL\] Telemetry') $output
$documents = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Euro Truck Simulator 2'
New-Item -ItemType Directory -Force $documents | Out-Null
$fake = Start-Process target\release\examples\fakegame.exe 20 -PassThru -WindowStyle Hidden -RedirectStandardOutput "$documents\game.log.txt"
Start-Sleep 2
$output = & $panel doctor 2>&1 | Out-String
Check 'doctor passes with the game' ($LASTEXITCODE -eq 0) $output
Write-Host $output
Stop-Process $fake
$fake.WaitForExit()

$output = & $panel uninstall 2>&1 | Out-String
Check 'uninstall removes the plugin' ($LASTEXITCODE -eq 0 -and -not (Test-Path "$bin\plugins\ets2_panel_plugin.dll")) $output
