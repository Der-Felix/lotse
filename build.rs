// SPDX-License-Identifier: GPL-3.0-or-later
//! Compiles the C shim and links FreeRDP and libsecret, and compiles Lotse's
//! own symbols into a GResource bundle. Uses std only.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const PACKAGES: &[&str] = &[
    "freerdp3 >= 3.15",
    "freerdp-client3 >= 3.15",
    "winpr3 >= 3.15",
    "libvncclient >= 0.9.14",
];
const SOURCES: &[&str] = &["csrc/shim.c", "csrc/vnc.c"];
const HEADERS: &[&str] = &["csrc/shim.h", "csrc/keyring.h", "csrc/vnc.h"];
/// Only where passwords are kept in the Secret Service.
const LINUX_PACKAGES: &[&str] = &["libsecret-1 >= 0.21"];
const LINUX_SOURCES: &[&str] = &["csrc/keyring.c"];
/// Its libraries name the folder of libintl, which Lotse calls itself.
const MACOS_PACKAGES: &[&str] = &["glib-2.0"];

/// Lotse's own symbols, relative to their folder.
const ICONS: &str = "data/icons/lotse";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    compile_icons();
    let linux = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "linux");
    let windows = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "windows");
    if windows {
        windows_resources();
    }
    let (mut packages, mut sources) = (PACKAGES.to_vec(), SOURCES.to_vec());
    if linux {
        packages.extend(LINUX_PACKAGES);
        sources.extend(LINUX_SOURCES);
    }
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "macos") {
        packages.extend(MACOS_PACKAGES);
    }
    for path in sources.iter().chain(HEADERS) {
        println!("cargo::rerun-if-changed={path}");
    }
    for var in [
        "PKG_CONFIG_PATH",
        "PKG_CONFIG_LIBDIR",
        "PKG_CONFIG_SYSROOT_DIR",
        "CPATH",
        "C_INCLUDE_PATH",
    ] {
        println!("cargo::rerun-if-env-changed={var}");
    }

    let cc = tool("CC", "cc");
    let ar = tool("AR", "ar");
    let pkg_config = tool("PKG_CONFIG", "pkg-config");
    let cppflags = flags("CPPFLAGS");
    let cflags = flags("CFLAGS");
    let pc_cflags = pkg_config_query(&pkg_config, "--cflags", &packages);
    let pc_libs = pkg_config_query(&pkg_config, "--libs", &packages);

    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let debug = env::var("DEBUG").is_ok_and(|v| v != "false" && v != "0" && v != "none");
    let optimise = env::var("PROFILE").is_ok_and(|v| v == "release");

    let mut objects = Vec::new();
    for source in &sources {
        let stem = Path::new(source).file_stem().expect("source has a name");
        let object = out.join(stem).with_extension("o");
        let mut cmd = command(&cc);
        // Defaults first, so that the CFLAGS from the environment win.
        cmd.args(["-std=gnu17", "-Wall", "-Wextra"]);
        if windows {
            // The C11 threads.h that winpr wants is not in mingw-w64; without
            // it winpr takes __thread. Code there is never position dependent.
            cmd.arg("-D__STDC_NO_THREADS__");
        } else {
            cmd.arg("-fPIC");
        }
        cmd.arg(if optimise { "-O2" } else { "-O0" });
        if debug {
            cmd.arg("-g");
        }
        // System headers, so that their warnings stay out of our output.
        for flag in &pc_cflags {
            match flag.strip_prefix("-I") {
                Some(dir) if !dir.is_empty() => cmd.arg("-isystem").arg(dir),
                _ => cmd.arg(flag),
            };
        }
        cmd.args(&cppflags).args(&cflags);
        // Keep LTO from CFLAGS out of the archive, which rustc links itself.
        cmd.arg("-fno-lto")
            .arg("-c")
            .arg(source)
            .arg("-o")
            .arg(&object);
        run(&mut cmd);
        objects.push(object);
    }

    let archive = out.join("liblotse_shim.a");
    // "ar r" adds to an existing archive, so drop a stale one first.
    let _ = std::fs::remove_file(&archive);
    run(command(&ar).arg("crs").arg(&archive).args(&objects));

    // The archive comes before the libraries it needs: rustc links with
    // --as-needed.
    println!("cargo::rustc-link-search=native={}", out.display());
    println!("cargo::rustc-link-lib=static=lotse_shim");
    for flag in pc_libs {
        if let Some(dir) = flag.strip_prefix("-L") {
            println!("cargo::rustc-link-search=native={dir}");
        } else if let Some(lib) = flag.strip_prefix("-l") {
            println!("cargo::rustc-link-lib=dylib={lib}");
        } else if flag != "-pthread" {
            println!("cargo::rustc-link-arg={flag}");
        }
    }
}

/// The symbols as a GResource bundle in OUT_DIR, which the program includes
/// with `gio::resources_register_include!`.
fn compile_icons() {
    let xml = Path::new(ICONS).join("lotse.gresource.xml");
    println!("cargo::rerun-if-changed={}", xml.display());
    // The application symbol, bundled for the about dialog.
    println!(
        "cargo::rerun-if-changed=data/icons/hicolor/scalable/apps/io.github.der_felix.lotse.svg"
    );
    for size in ["scalable", "16x16"] {
        let dir = Path::new(ICONS).join(size).join("apps");
        println!("cargo::rerun-if-changed={}", dir.display());
        let entries = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", dir.display())));
        for entry in entries.flatten() {
            println!("cargo::rerun-if-changed={}", entry.path().display());
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let tool = tool_or("GLIB_COMPILE_RESOURCES", "glib-compile-resources");
    run(command(&tool)
        .arg("--sourcedir")
        .arg(ICONS)
        .arg("--target")
        .arg(out.join("lotse.gresource"))
        .arg(&xml));
}

/// The application symbol.
const APP_ICON: &str = "data/icons/hicolor/scalable/apps/io.github.der_felix.lotse.svg";
/// The sizes Windows asks an icon for, at 100 to 200 percent.
const ICON_SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];

/// Windows: the icon of the program and its version, linked into lotse.exe.
/// Explorer, the Start menu and the taskbar show that icon. It is drawn from
/// the application symbol by rsvg-convert and kept as OUT_DIR/lotse.ico,
/// where scripts/windows-bundle.ps1 takes it for the setup program.
fn windows_resources() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let rsvg = tool_or("RSVG_CONVERT", "rsvg-convert");
    let mut images = Vec::new();
    for size in ICON_SIZES {
        let png = out.join(format!("icon-{size}.png"));
        run(command(&rsvg)
            .args(["-w", &size.to_string(), "-h", &size.to_string(), "-o"])
            .arg(&png)
            .arg(APP_ICON));
        let data = std::fs::read(&png)
            .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", png.display())));
        images.push((size, data));
    }
    let ico = out.join("lotse.ico");
    std::fs::write(&ico, icon_file(&images))
        .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", ico.display())));

    let version = env::var("CARGO_PKG_VERSION").expect("cargo sets the version");
    let number = ["MAJOR", "MINOR", "PATCH"]
        .map(|part| env::var(format!("CARGO_PKG_VERSION_{part}")).expect("cargo sets it"))
        .join(",");
    // windres reads backslashes in strings as escapes; it takes slashes.
    let icon_path = ico.display().to_string().replace('\\', "/");
    let rc = format!(
        r#"1 ICON "{icon_path}"
1 VERSIONINFO
FILEVERSION {number},0
PRODUCTVERSION {number},0
FILEOS 0x40004
FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "Lotse"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "lotse"
      VALUE "OriginalFilename", "lotse.exe"
      VALUE "ProductName", "Lotse"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let script = out.join("lotse.rc");
    std::fs::write(&script, rc)
        .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", script.display())));
    let object = out.join("lotse-resources.o");
    run(command(&tool("WINDRES", "windres"))
        .args(["-O", "coff", "-i"])
        .arg(&script)
        .arg("-o")
        .arg(&object));
    // Only the program: the tests and lotse-line need no icon.
    println!("cargo::rustc-link-arg-bins={}", object.display());
}

/// An ICO file of PNG images, each (size in pixels, PNG data). Windows reads
/// PNG in an icon since Vista.
fn icon_file(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let count = u16::try_from(images.len()).expect("few images");
    let mut file = Vec::new();
    file.extend(0u16.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(count.to_le_bytes());
    let mut offset = 6 + 16 * u32::from(count);
    for (size, data) in images {
        // 256 is written as 0.
        let side = u8::try_from(*size).unwrap_or(0);
        let length = u32::try_from(data.len()).expect("an image under 4 GB");
        file.extend([side, side, 0, 0]);
        file.extend(1u16.to_le_bytes());
        file.extend(32u16.to_le_bytes());
        file.extend(length.to_le_bytes());
        file.extend(offset.to_le_bytes());
        offset += length;
    }
    for (_, data) in images {
        file.extend(data);
    }
    file
}

/// A tool that produces no machine code: the native one serves any target.
fn tool_or(var: &str, default: &str) -> Vec<String> {
    let words = flags(var);
    if words.is_empty() {
        vec![default.to_owned()]
    } else {
        words
    }
}

/// Reads a tool from the environment. The value may carry arguments, as in
/// `CC="ccache gcc"`. A cross build without the variable is an error, because
/// the native tool would produce objects for the wrong architecture.
fn tool(var: &str, default: &str) -> Vec<String> {
    let words = flags(var);
    if !words.is_empty() {
        return words;
    }
    let host = env::var("HOST").unwrap_or_default();
    let target = env::var("TARGET").unwrap_or_default();
    if host != target {
        fail(&format!("cross build for {target}: set {var}"));
    }
    vec![default.to_owned()]
}

/// Splits a flag variable on whitespace. No shell quoting is interpreted.
fn flags(var: &str) -> Vec<String> {
    println!("cargo::rerun-if-env-changed={var}");
    env::var(var)
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

fn command(words: &[String]) -> Command {
    let mut cmd = Command::new(&words[0]);
    cmd.args(&words[1..]);
    cmd
}

fn pkg_config_query(pkg_config: &[String], query: &str, packages: &[&str]) -> Vec<String> {
    let output = command(pkg_config)
        .arg(query)
        .args(packages)
        .output()
        .unwrap_or_else(|e| fail(&format!("cannot run {}: {e}", pkg_config[0])));
    if !output.status.success() {
        fail(&format!(
            "pkg-config failed: {}",
            String::from_utf8_lossy(&output.stderr)
                .trim()
                .replace('\n', " ")
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// Runs a tool. Cargo hides the output of a successful build script, so
/// compiler warnings are passed on as cargo warnings.
fn run(cmd: &mut Command) {
    let output = cmd
        .output()
        .unwrap_or_else(|e| fail(&format!("cannot run {cmd:?}: {e}")));
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        fail(&format!("{cmd:?}: {}\n{stderr}", output.status));
    }
    for line in stderr.lines() {
        println!("cargo::warning={line}");
    }
}

fn fail(message: &str) -> ! {
    eprintln!("build.rs: {message}");
    std::process::exit(1);
}
