# Builds dist\: the exe without local paths in it, plus the license files.
$ErrorActionPreference = "Stop"
$name = "EmbassyEspressoBoilerPIDSimulator"
$root = $PSScriptRoot
$cargoHome = $env:CARGO_HOME ?? "$HOME\.cargo"
$dist = "$root\dist"
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS

python "$root\tools\notices.py"
if ($LASTEXITCODE) { throw "notices.py failed" }

try {
    $env:CARGO_ENCODED_RUSTFLAGS = @(
        "--remap-path-prefix=$cargoHome=cargo"
        "--remap-path-prefix=$(rustc --print sysroot)=rust"
        "--remap-path-prefix=$root=."
        "-Clink-arg=/PDBALTPATH:%_PDB%"
    ) -join [char]0x1f
    cargo build --release --locked --manifest-path "$root\Cargo.toml" --target-dir "$root\target\package"
    if ($LASTEXITCODE) { throw "cargo build failed" }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
}

$exe = "$root\target\package\release\$name.exe"
$content = [Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes($exe))
foreach ($path in $HOME, $HOME.Replace("\", "/"), $root) {
    if ($content.Contains($path, "OrdinalIgnoreCase")) { throw "$path is still in the exe" }
}

New-Item -ItemType Directory -Force $dist | Out-Null
Copy-Item $exe, "$root\LICENSE", "$root\THIRD-PARTY-NOTICES.txt" $dist
Get-ChildItem $dist | Select-Object Name, Length
