<# : batch
@echo off
powershell -NoProfile -ExecutionPolicy Bypass -Command "iex ([IO.File]::ReadAllText('%~f0'))"
echo.
pause
goto :eof
: fim do batch, comeco do PowerShell #>

# Baixa a versao mais nova do EffectCraft (VFX Roblox), compilada no GitHub, e cria o atalho.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$Repo   = '__REPO__'
$AppDir = Join-Path $env:LOCALAPPDATA 'EffectCraft-VFX\app'
$Exe    = Join-Path $AppDir 'EffectCraft-VFX.exe'
$Cli    = Join-Path $AppDir 'effectcraft-cli.exe'
$Ponte  = Join-Path $AppDir 'helpers\effectcraft-helper-aex.exe'
$Stamp  = Join-Path $AppDir 'versao.txt'
try {
  Write-Host 'EffectCraft (VFX Roblox) - instalar / atualizar' -ForegroundColor Yellow
  $todas = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases?per_page=50" -Headers @{ 'User-Agent' = 'effectcraft-vfx' } -UseBasicParsing
  $rel = $todas | Where-Object { $_.tag_name -like 'effectcraft-v*' } | Sort-Object { [int]($_.tag_name -replace '\D', '') } -Descending | Select-Object -First 1
  if (-not $rel) { throw 'Ainda nao ha uma versao pronta. Tente daqui a pouco.' }
  $a1 = $rel.assets | Where-Object { $_.name -eq 'EffectCraft-VFX.exe' } | Select-Object -First 1
  $a2 = $rel.assets | Where-Object { $_.name -eq 'effectcraft-cli.exe' } | Select-Object -First 1
  $a3 = $rel.assets | Where-Object { $_.name -eq 'effectcraft-helper-aex.exe' } | Select-Object -First 1
  if (-not $a1) { throw 'A versao mais nova ainda nao tem o EffectCraft-VFX.exe.' }
  $have = ''
  if ((Test-Path $Exe) -and (Test-Path $Stamp)) { $have = (Get-Content $Stamp -Raw).Trim() }
  if ($have -eq $rel.tag_name) {
    Write-Host "Ja esta na versao mais nova ($($rel.tag_name))." -ForegroundColor Green
  } else {
    while (Get-Process -Name 'EffectCraft-VFX' -ErrorAction SilentlyContinue) {
      Read-Host 'Feche o EffectCraft (VFX) e aperte Enter' | Out-Null
    }
    New-Item -ItemType Directory -Force -Path $AppDir | Out-Null
    New-Item -ItemType Directory -Force -Path (Split-Path $Ponte) | Out-Null
    foreach ($p in @(@($a1, $Exe), @($a2, $Cli), @($a3, $Ponte))) {
      if (-not $p[0]) { continue }
      Write-Host "Baixando $($p[0].name) ($([Math]::Round($p[0].size / 1MB)) MB)..."
      $tmp = "$($p[1]).baixando"
      Invoke-WebRequest -Uri $p[0].browser_download_url -OutFile $tmp -UseBasicParsing
      Move-Item -Force $tmp $p[1]
    }
    Set-Content -Path $Stamp -Value $rel.tag_name
    $desktop = [Environment]::GetFolderPath('Desktop')
    $sc = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $desktop 'EffectCraft (VFX).lnk'))
    $sc.TargetPath = $Exe
    $sc.WorkingDirectory = $AppDir
    $sc.IconLocation = "$Exe,0"
    $sc.Description = 'EffectCraft com ferramentas de VFX para Roblox'
    $sc.Save()
    Write-Host ''
    Write-Host "Pronto! EffectCraft (VFX) $($rel.tag_name) instalado. Abra pelo atalho na Area de Trabalho." -ForegroundColor Green
  }
} catch {
  Write-Host ''
  Write-Host "ERRO: $_" -ForegroundColor Red
}
