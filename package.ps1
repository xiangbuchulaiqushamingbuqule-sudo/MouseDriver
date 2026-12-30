$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$version=([regex]::Match((Get-Content -LiteralPath Cargo.toml -Raw), '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"')).Groups[1].Value
if (!$version) { throw 'Missing package version' }
$exe=Get-Item -LiteralPath 'bin/MouseDriver.exe'
if ($exe.VersionInfo.FileVersion -ne "$version.0") {
    throw "Build MouseDriver $version with rcedit-x64 before packaging."
}
$nsis="$env:TEMP/nsis-dl/nsis/Bin/makensis.exe"
if (!(Test-Path $nsis)) { $nsis=(Get-Command makensis.exe).Source }

# Only source, artwork, fixtures and build inputs. Keep local tools, caches,
# reports, node_modules, Cargo targets and settings out of the source archive.
$files=@(
    '.gitignore','Cargo.toml','Cargo.lock','import-profiles.mjs','app.ico',
    'wizard-side.bmp','wizard-header.bmp','build.ps1','package.ps1','setup.nsi',
    'COPYING','OpenMouse-LICENSE','README.md','协议迁移清单.csv',
    'protocol/Cargo.toml','protocol/README.md'
)
foreach ($pattern in @('src/*.rs','src/*.frag','src/*.json','tools/*.mjs',
        'protocol/src/*.rs','protocol/src/translated/*.rs','protocol/src/logitech/*.rs',
        'protocol/tests/*.rs','protocol/tests/*.json','protocol/tests/common/*.rs')) {
    $matchesForSource=Get-ChildItem -File -Path $pattern
    if (!$matchesForSource) { throw "Missing source files for $pattern" }
    foreach ($file in $matchesForSource) {
        $files+=$file.FullName.Substring($PSScriptRoot.Length+1).Replace('\','/')
    }
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=Join-Path $PSScriptRoot "bin/MouseDriver-Source-$version.zip"
$staged="$archive.build"
$zip=[IO.Compression.ZipFile]::Open($staged,[IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($name in ($files | Sort-Object -Unique)) {
        $source=Join-Path $PSScriptRoot $name
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$source,$name,[IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }
} finally {
    $zip.Dispose()
}
Move-Item -LiteralPath $staged -Destination $archive -Force
& $nsis /V2 "/DAPP_VERSION=$version" setup.nsi
if ($LASTEXITCODE) { throw 'NSIS build failed' }
