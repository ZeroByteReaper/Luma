use std::{env, fs, path::PathBuf, process::Command};

// A regular PowerShell session may have the Windows SDK installed but not on PATH.
fn sdk_rc() -> PathBuf {
    let kits = env::var_os("WindowsSdkDir").map(PathBuf::from).or_else(|| {
        env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Windows Kits/10"))
    });
    let Some(bins) = kits.and_then(|kit| fs::read_dir(kit.join("bin")).ok()) else {
        return "rc.exe".into();
    };
    bins.flatten()
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|path| path.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into())
}

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=luma.rc");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    println!("cargo:rerun-if-env-changed=RC");
    println!("cargo:rerun-if-env-changed=WINDRES");

    // Compile from OUT_DIR using only relative filenames, even when the
    // checkout is in a Unicode path or contains spaces.
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for file in ["Luma.ico", "LICENSE", "THIRD-PARTY.txt"] {
        println!("cargo:rerun-if-changed={file}");
        fs::copy(file, dir.join(file)).expect("copy Luma resource");
    }
    let version = env!("CARGO_PKG_VERSION");
    let resource = include_str!("luma.rc")
        .replace("@VERSION@", version)
        .replace(
            "@VERSION_NUMBERS@",
            &format!("{},0", version.replace('.', ",")),
        );
    fs::write(dir.join("luma.rc"), resource).expect("write versioned resource script");

    let (mut command, output) = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let mut rc = Command::new(env::var_os("RC").map(PathBuf::from).unwrap_or_else(sdk_rc));
        rc.args(["/nologo", "/fo", "luma.res", "luma.rc"]);
        (rc, "luma.res")
    } else {
        let mut rc = Command::new(env::var_os("WINDRES").unwrap_or_else(|| "windres".into()));
        // The script has no C directives. The Windows GNU build needs only
        // binutils, so pass the file through without invoking a C compiler.
        if cfg!(windows) {
            rc.arg("--preprocessor=type");
        }
        rc.args(["-O", "coff", "-i", "luma.rc", "-o", "luma.o"]);
        (rc, "luma.o")
    };
    let status = command
        .current_dir(&dir)
        .status()
        .expect("Windows resources require the Windows SDK (rc.exe) or MinGW binutils (windres)");
    assert!(status.success(), "resource compiler failed: {status}");
    println!("cargo:rustc-link-arg={}", dir.join(output).display());
}
