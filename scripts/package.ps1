# Builds the optimized game and packs everything players need into
# dist\Bleat-and-Tidy-<version>-windows.zip, ready to upload to itch.io or hand around.
#
#   .\scripts\package.ps1

Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

cargo build --locked --profile dist
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Set after cargo, because Windows PowerShell can treat cargo's progress output as an error.
$ErrorActionPreference = 'Stop'

$meta = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
$name = "Bleat-and-Tidy-$($meta.packages[0].version)-windows"
$folder = Join-Path 'dist' $name
$zip = "$folder.zip"

if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse -Force }
New-Item -ItemType Directory -Path $folder | Out-Null

# Bevy looks for the assets folder next to the exe.
$exe = Join-Path $meta.target_directory 'dist\bleat-and-tidy.exe'
Copy-Item -LiteralPath $exe -Destination (Join-Path $folder 'Bleat & Tidy.exe')
Copy-Item -LiteralPath 'assets' -Destination $folder -Recurse

# The exe loads the Steam API from its own folder. steamworks-sys leaves it in its build output.
$steamApi = Get-ChildItem -LiteralPath (Join-Path $meta.target_directory 'dist\build') -Recurse -Filter 'steam_api64.dll' |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $steamApi) { throw 'steam_api64.dll is missing from the dist build output.' }
Copy-Item -LiteralPath $steamApi.FullName -Destination $folder

Compress-Archive -LiteralPath $folder -DestinationPath $zip -Force
Write-Host "Packed $zip"
