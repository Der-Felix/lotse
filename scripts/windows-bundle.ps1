# SPDX-License-Identifier: GPL-3.0-or-later
# Builds the Windows bundle of Lotse from the GTK stack of MSYS2 UCRT64:
# a folder with bin\lotse.exe, bin\lotse-line.exe, the DLLs they need and
# the data of GTK (share, lib), and a zip of it for GitHub. With -Installer
# it also makes the setup program from it with NSIS
# (packaging/windows/lotse.nsi). With -Msix it also lays out an MSIX package
# and packs it with makeappx of the Windows SDK (unsigned: the Store signs
# what it publishes).
#
# Needs: Rust 1.85.1 for x86_64-pc-windows-gnu, MSYS2 with the packages of
# the Windows job in .github/workflows/ci.yml, and the environment that
# docs/PORTING.md describes (gcc and pkg-config of UCRT64 on the PATH); for
# -Installer also mingw-w64-ucrt-x86_64-nsis.
#
#   scripts\windows-bundle.ps1 [-Out DIR] [-Docs DIR] [-Installer]
#   scripts\windows-bundle.ps1 -Msix -IdentityName NAME -Publisher CN=... -PublisherName NAME
#
# -Docs is a folder with the built pages of the documentation
# (scripts/build-site.py); without it the bundle has none and F1 finds no
# local pages. The script never removes anything: it stops if its output
# exists already.

param(
    [string]$Prefix = 'C:\msys64\ucrt64',
    [string]$Out = '',
    [string]$Docs = '',
    [switch]$Installer,
    [switch]$Msix,
    [string]$IdentityName = '',
    [string]$Publisher = '',
    [string]$PublisherName = ''
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

function Stop-Bundle([string]$Text) {
    Write-Host '######'
    Write-Host "###### $Text"
    Write-Host '######'
    exit 1
}

function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) {
        Stop-Bundle "$Program failed (exit code $LASTEXITCODE)."
    }
}

$msys = Split-Path -Parent $Prefix
$prefixName = Split-Path -Leaf $Prefix
$ldd = Join-Path $msys 'usr\bin\ldd.exe'
$pacman = Join-Path $msys 'usr\bin\pacman.exe'
foreach ($tool in @($ldd, $pacman, "$Prefix\bin\glib-compile-schemas.exe", "$Prefix\bin\msgfmt.exe")) {
    if (-not (Test-Path $tool)) {
        Stop-Bundle "Missing: $tool (MSYS2 with the UCRT64 packages of the Windows CI job)."
    }
}
$makensis = "$Prefix\bin\makensis.exe"
if ($Installer -and -not (Test-Path $makensis)) {
    Stop-Bundle "Missing: $makensis (the MSYS2 package mingw-w64-ucrt-x86_64-nsis)."
}
if ($Msix -and (-not $IdentityName -or -not $Publisher -or -not $PublisherName)) {
    Stop-Bundle '-Msix needs -IdentityName, -Publisher and -PublisherName (from Partner Center).'
}
$env:PATH = "$Prefix\bin;$env:PATH"

# The program, both binaries, as a release build.
Push-Location $repo
try {
    # The messages of cargo as JSON (its warnings and errors still go to the
    # console): the build script of Lotse names its OUT_DIR, where it left
    # the icon of the program.
    $messages = cargo build --locked --release --workspace --message-format=json-render-diagnostics
    if ($LASTEXITCODE -ne 0) {
        Stop-Bundle "cargo build failed (exit code $LASTEXITCODE)."
    }
    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
} finally {
    Pop-Location
}
$version = ($metadata.packages | Where-Object { $_.name -eq 'lotse' }).version
$icon = $messages | ForEach-Object { $_ | ConvertFrom-Json } |
    Where-Object { $_.reason -eq 'build-script-executed' -and $_.out_dir } |
    ForEach-Object { Join-Path $_.out_dir 'lotse.ico' } |
    Where-Object { Test-Path $_ } | Select-Object -Last 1
if (-not $icon) {
    Stop-Bundle 'The build script of Lotse left no lotse.ico.'
}
$target = $metadata.target_directory
$release = Join-Path $target 'release'
if (-not $Out) {
    $Out = Join-Path $target 'windows-dist'
}
$name = "lotse-$version-windows-x86_64"
$root = Join-Path $Out $name
if (Test-Path $root) {
    Stop-Bundle "$root exists already. Remove it, or choose another -Out."
}
Write-Host "###### Bundle $name in $Out"
$bin = New-Item -ItemType Directory -Force (Join-Path $root 'bin')
Copy-Item "$release\lotse.exe", "$release\lotse-line.exe" $bin
# GLib starts gdbus as the session bus of Windows, over which a second start
# of Lotse hands its arguments to the first, as on Linux.
Copy-Item "$Prefix\bin\gdbus.exe" $bin

# The providers of OpenSSL: NTLM of FreeRDP asks for MD4, which is in the
# legacy provider. OpenSSL of MSYS2 looks for them next to its prefix.
New-Item -ItemType Directory -Force "$root\lib\ossl-modules" | Out-Null
Copy-Item "$Prefix\lib\ossl-modules\*.dll" "$root\lib\ossl-modules"

# The image loaders of GTK, with the list of them (its paths are relative).
$loaders = 'lib\gdk-pixbuf-2.0\2.10.0'
New-Item -ItemType Directory -Force "$root\$loaders\loaders" | Out-Null
Copy-Item "$Prefix\$loaders\loaders\*.dll" "$root\$loaders\loaders"
Copy-Item "$Prefix\$loaders\loaders.cache" "$root\$loaders"

# Every DLL of MSYS2 that the programs and the loaders load, as ldd sees it
# (it lists the whole tree). DLLs of Windows itself stay out.
$needed = [System.Collections.Generic.SortedSet[string]]::new()
$roots = @(Get-ChildItem "$bin\*.exe") + @(Get-ChildItem "$root\$loaders\loaders\*.dll") +
    @(Get-ChildItem "$root\lib\ossl-modules\*.dll")
foreach ($file in $roots) {
    foreach ($line in (& $ldd $file.FullName)) {
        if ($line -match "=> (/$prefixName/bin/\S+\.dll)") {
            [void]$needed.Add($Matches[1])
        }
    }
}
foreach ($dll in $needed) {
    Copy-Item (Join-Path $msys $dll.TrimStart('/')) $bin
}
Write-Host "###### $($needed.Count) DLLs of MSYS2"

# The settings schemas of GTK (its file chooser reads them) and the icons.
$schemas = New-Item -ItemType Directory -Force "$root\share\glib-2.0\schemas"
Copy-Item "$Prefix\share\glib-2.0\schemas\org.gtk.gtk4.*.gschema.xml" $schemas
Invoke-Checked "$Prefix\bin\glib-compile-schemas.exe" @($schemas.FullName)
$icons = New-Item -ItemType Directory -Force "$root\share\icons"
Copy-Item -Recurse "$Prefix\share\icons\Adwaita" $icons
foreach ($kind in 'scalable', 'symbolic') {
    $apps = New-Item -ItemType Directory -Force "$icons\hicolor\$kind\apps"
    Copy-Item "$repo\data\icons\hicolor\$kind\apps\*.svg" $apps
}
Copy-Item "$Prefix\share\icons\hicolor\index.theme" "$icons\hicolor"

# Translations: those of Lotse and of the libraries that show text.
$languages = Get-Content "$repo\po\LINGUAS" | Where-Object { $_ -and -not $_.StartsWith('#') }
foreach ($language in $languages) {
    $messages = New-Item -ItemType Directory -Force "$root\share\locale\$language\LC_MESSAGES"
    Invoke-Checked "$Prefix\bin\msgfmt.exe" @('--check', '-o', "$messages\lotse.mo", "$repo\po\$language.po")
    foreach ($domain in 'gtk40', 'libadwaita', 'glib20') {
        $mo = "$Prefix\share\locale\$language\LC_MESSAGES\$domain.mo"
        if (Test-Path $mo) {
            Copy-Item $mo $messages
        }
    }
}

# The documentation, if it was built.
$doc = New-Item -ItemType Directory -Force "$root\share\doc\lotse"
Copy-Item "$repo\LICENSE", "$repo\README.md" $doc
# The commit it was built from: scripts/release.sh -W checks it.
$commit = git -C $repo rev-parse HEAD
if (git -C $repo status --porcelain) {
    Write-Host '###### Warning: the working tree has changes that are not committed.'
    $source = "Lotse $version, built from the commit $commit with changes that are not committed."
} else {
    $source = "Lotse $version, built from the commit $commit."
}
Set-Content "$doc\source.txt" $source
if ($Docs) {
    Copy-Item -Recurse $Docs "$doc\html"
} else {
    Write-Host '###### No -Docs: the bundle has no local documentation.'
}

# Licenses and versions of the MSYS2 packages whose files are in the bundle;
# their sources are those of these versions in the MSYS2 repositories.
$packages = [System.Collections.Generic.SortedSet[string]]::new()
foreach ($dll in $needed) {
    $owner = & $pacman -Qqo $dll 2>$null
    if ($LASTEXITCODE -eq 0 -and $owner) {
        [void]$packages.Add($owner)
    }
}
foreach ($package in 'gtk4', 'gdk-pixbuf2', 'librsvg', 'adwaita-icon-theme', 'glib2') {
    [void]$packages.Add("mingw-w64-ucrt-x86_64-$package")
}
$licenses = New-Item -ItemType Directory -Force "$root\share\licenses"
$list = foreach ($package in $packages) {
    & $pacman -Q $package
    $short = $package -replace '^mingw-w64-ucrt-x86_64-', ''
    if (Test-Path "$Prefix\share\licenses\$short") {
        Copy-Item -Recurse "$Prefix\share\licenses\$short" $licenses
    }
}
Set-Content "$doc\third-party.txt" (@(
        'Lotse for Windows contains files of these MSYS2 packages (UCRT64),',
        'in these versions. Their sources: https://packages.msys2.org/',
        ''
    ) + $list)

$zip = "$root.zip"
Compress-Archive -Path $root -DestinationPath $zip
Write-Host "###### $zip"

if ($Installer) {
    # Two lists for packaging/windows/lotse.nsi, made from the bundle itself:
    # what the setup puts where, and the same as what the uninstaller removes.
    $lists = Join-Path $Out "$name-setup"
    if (Test-Path $lists) {
        Stop-Bundle "$lists exists already. Remove it, or choose another -Out."
    }
    New-Item -ItemType Directory $lists | Out-Null
    function ConvertTo-Nsis([string]$Text) {
        $Text.Replace('$', '$$').Replace('"', '$\"')
    }
    $folders = @($root) + @(Get-ChildItem -Recurse -Directory $root | ForEach-Object FullName) | Sort-Object
    $files = [System.Collections.Generic.List[string]]::new()
    $remove = [System.Collections.Generic.List[string]]::new()
    $size = 0
    foreach ($folder in $folders) {
        $relative = $folder.Substring($root.Length)
        $inside = @(Get-ChildItem -File $folder)
        if ($inside.Count -gt 0) {
            $files.Add("SetOutPath `"`$INSTDIR$(ConvertTo-Nsis $relative)`"")
        }
        foreach ($file in $inside) {
            $files.Add("File `"$(ConvertTo-Nsis $file.FullName)`"")
            $remove.Add("Delete `"`$INSTDIR$(ConvertTo-Nsis "$relative\$($file.Name)")`"")
            $size += $file.Length
        }
    }
    # The folders after their files, the deepest first; RMDir removes only
    # an empty one.
    foreach ($folder in ($folders | Where-Object { $_ -ne $root } | Sort-Object -Descending)) {
        $remove.Add("RMDir `"`$INSTDIR$(ConvertTo-Nsis $folder.Substring($root.Length))`"")
    }
    Set-Content -Encoding utf8BOM "$lists\files.nsh" $files
    Set-Content -Encoding utf8BOM "$lists\remove.nsh" $remove
    $setup = "$root-setup.exe"
    Invoke-Checked $makensis @('-V2', "-DVERSION=$version", "-DOUTFILE=$setup", "-DICON=$icon",
        "-DFILES=$lists\files.nsh", "-DREMOVE=$lists\remove.nsh",
        "-DSIZE=$([math]::Ceiling($size / 1024))", "$repo\packaging\windows\lotse.nsi")
    Write-Host "###### $setup"
}

if (-not $Msix) {
    exit 0
}

# MSIX: the bundle, the manifest and the logos, packed by makeappx.
$sdk = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\makeappx.exe' -ErrorAction SilentlyContinue |
    Sort-Object FullName | Select-Object -Last 1
if (-not $sdk) {
    Stop-Bundle 'makeappx.exe was not found: install the Windows SDK.'
}
$layout = Join-Path $Out "$name-msix"
if (Test-Path $layout) {
    Stop-Bundle "$layout exists already. Remove it, or choose another -Out."
}
Copy-Item -Recurse $root $layout
$assets = New-Item -ItemType Directory -Force "$layout\Assets"
$svg = "$repo\data\icons\hicolor\scalable\apps\io.github.der_felix.lotse.svg"
foreach ($logo in @(@('StoreLogo', 50), @('Square44x44Logo', 44), @('Square150x150Logo', 150))) {
    Invoke-Checked "$Prefix\bin\rsvg-convert.exe" @('-w', $logo[1], '-h', $logo[1], '-o', "$assets\$($logo[0]).png", $svg)
}
$parts = $version.Split('.')
$manifest = (Get-Content -Raw "$repo\packaging\windows\AppxManifest.xml.in").
    Replace('@IDENTITY_NAME@', $IdentityName).
    Replace('@PUBLISHER@', $Publisher).
    Replace('@PUBLISHER_NAME@', $PublisherName).
    Replace('@VERSION@', "$($parts[0]).$($parts[1]).$($parts[2]).0")
Set-Content -NoNewline "$layout\AppxManifest.xml" $manifest
$package = "$root.msix"
Invoke-Checked $sdk.FullName @('pack', '/o', '/d', $layout, '/p', $package)
Write-Host "###### $package (unsigned)"
