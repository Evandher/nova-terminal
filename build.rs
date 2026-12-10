use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/nova.ico");
    println!("cargo:rerun-if-changed=assets/nova.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }
    let sdk = PathBuf::from(
        env::var_os("ProgramFiles(x86)").expect("Windows SDK requires Program Files (x86)"),
    )
    .join("Windows Kits/10/bin");
    let mut versions: Vec<_> = std::fs::read_dir(sdk)
        .expect("Windows SDK bin directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    versions.sort();
    let rc = versions
        .into_iter()
        .rev()
        .map(|p| p.join("x64/rc.exe"))
        .find(|p| p.is_file())
        .expect("Windows SDK resource compiler rc.exe");
    let resource = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("nova.res");
    let output = Command::new(rc)
        .current_dir(PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets"))
        .arg("/nologo")
        .arg("/fo")
        .arg(&resource)
        .arg("nova.rc")
        .output()
        .expect("start Windows resource compiler");
    assert!(
        output.status.success(),
        "resource compilation: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("cargo:rustc-link-arg={}", resource.display());
}
