# Installs Palco from dist\*.exe, tells it of a newer version (the same installer under
# another number) and checks that it installs it and opens again.
$ErrorActionPreference = "Stop"
$setup = Get-Item dist\*-setup.exe | Select-Object -First 1
Start-Process $setup.FullName -ArgumentList "/VERYSILENT","/SUPPRESSMSGBOXES","/NORESTART","/CURRENTUSER" -Wait
$app = "$env:LOCALAPPDATA\Programs\Palco"
Get-ChildItem $app
$www = "$env:RUNNER_TEMP\www"; New-Item -ItemType Directory -Force $www | Out-Null
Copy-Item $setup.FullName "$www\new.exe"
$sum = (Get-FileHash "$www\new.exe" -Algorithm SHA256).Hash.ToLower()
function List($sum) {
  '[{"tag_name":"v99.0.0","draft":false,"prerelease":false,"assets":[{"name":"Palco-99.0.0-windows-x64-setup.exe","state":"uploaded","size":' + $setup.Length + ',"digest":"sha256:' + $sum + '","browser_download_url":"http://127.0.0.1:8150/new.exe"}]}]' | Set-Content -Encoding ascii "$www\list"
}
$server = Start-Process python -ArgumentList "-m","http.server","8150","--bind","127.0.0.1","-d",$www -PassThru -WindowStyle Hidden
Start-Sleep 3
$env:PALCO_UPDATES = "http://127.0.0.1:8150/list"
# back again only if the installer ran
Remove-Item "$app\LICENSE.txt"

# a file that is not the published one
List ("0" * 64)
$p = Start-Process "$app\palco.exe" -ArgumentList "--update" -Wait -PassThru
Start-Sleep 5
if ($p.ExitCode -eq 0 -or (Test-Path "$app\LICENSE.txt")) { throw "a wrong file was accepted" }

$data = "$env:APPDATA\Palco"
Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue
List $sum
$p = Start-Process "$app\palco.exe" -ArgumentList "--update" -PassThru
$ok = $false; $open = $false
foreach ($i in 1..90) {
  Start-Sleep 1
  $ok = Test-Path "$app\LICENSE.txt"
  # made when Palco opens with its window (this machine may have no graphics to keep it open)
  $open = Test-Path "$data\palco.aberto"
  if ($ok -and $open) { break }
}
Get-Process palco* -ErrorAction SilentlyContinue | Stop-Process -Force
Stop-Process $server
Get-ChildItem -Recurse "$env:LOCALAPPDATA\Palco" -Filter *.log -ErrorAction SilentlyContinue | Get-Content | Select-String "Run entry|palco.exe|Exit|error" | Select-Object -Last 15
"installed again: $ok; opened again: $open"
if (-not ($ok -and $open)) { throw "the update did not go through" }
