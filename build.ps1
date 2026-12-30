$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$tools=Join-Path (Split-Path $PSScriptRoot) 'work/rust-tools'
if (Test-Path "$tools/cargo/bin/cargo.exe") {
    $env:RUSTUP_HOME="$tools/rustup"
    $env:CARGO_HOME="$tools/cargo"
    $env:Path="$env:CARGO_HOME/bin;$env:Path"
    $link='D:\MD-RustBuild-029-xian\toolchain'
    if (Test-Path "$link/bin/rustc.exe") {
        $env:CARGO_TARGET_DIR=Split-Path $link
        $env:RUSTFLAGS="--sysroot=$link"
        if (Test-Path "$env:CARGO_TARGET_DIR/imports") {
            $env:RUSTFLAGS+=" -Lnative=$env:CARGO_TARGET_DIR\imports"
        }
    }
}
$version=([regex]::Match((Get-Content -LiteralPath Cargo.toml -Raw), '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"')).Groups[1].Value
if (!$version) { throw 'Missing package version' }
if (!$env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS='6' }
$env:RUST_MIN_STACK='16777216'
cargo test --workspace --release --locked
if ($LASTEXITCODE) { throw 'Tests failed' }
cargo build --release --locked
if ($LASTEXITCODE) { throw 'Build failed' }
$target=if ($env:CARGO_TARGET_DIR) {$env:CARGO_TARGET_DIR} else {'target'}
New-Item -ItemType Directory -Force bin | Out-Null
$staged='bin/MouseDriver.build.exe'
Copy-Item -LiteralPath "$target/release/mouse-driver.exe" -Destination $staged -Force
$editor="$env:LOCALAPPDATA/Temp/rcedit/rcedit-x64.exe"
if (!(Test-Path $editor)) { $editor=(Get-Command rcedit-x64.exe -ErrorAction SilentlyContinue).Source }
if ($editor) {
    & $editor $staged --set-icon app.ico --set-version-string ProductName 'MouseDriver' --set-version-string FileDescription 'MouseDriver' --set-file-version "$version.0" --set-product-version "$version.0"
    if ($LASTEXITCODE) { throw 'Resource update failed' }
} else {
    Write-Warning 'rcedit-x64 unavailable. Using the original executable resources.'
}
Move-Item -LiteralPath $staged -Destination (Join-Path $PSScriptRoot 'bin/MouseDriver.exe') -Force
