use std::{
    path::{Path, PathBuf},
    process::Command,
};
pub const SHELLS: &[&str] = &["PowerShell 7", "Windows PowerShell", "CMD", "Git Bash"];
pub fn shell(name: &str) -> (String, Vec<String>) {
    match name {
        "CMD" => (
            "cmd.exe".into(),
            vec!["/Q".into(), "/K".into(), "chcp 65001>nul".into()],
        ),
        "Git Bash" => (
            "C:\\Program Files\\Git\\bin\\bash.exe".into(),
            vec!["--login".into(), "-i".into()],
        ),
        "Windows PowerShell" => (
            "powershell.exe".into(),
            vec!["-NoLogo".into(), "-NoProfile".into()],
        ),
        _ => (
            "pwsh.exe".into(),
            vec!["-NoLogo".into(), "-NoProfile".into()],
        ),
    }
}
pub fn hidden(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
}
pub fn git(root: &Path, args: &[&str]) -> anyhow::Result<String> {
    let mut c = Command::new("git");
    hidden(&mut c);
    let out = c
        .env("GIT_OPTIONAL_LOCKS", "0")
        .current_dir(root)
        .args(args)
        .output()?;
    anyhow::ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
pub fn error_dialog(message: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let text = message
            .replace('\0', " ")
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let title = "Nova Terminal"
            .encode_utf16()
            .chain(Some(0))
            .collect::<Vec<_>>();
        // SAFETY: both buffers are NUL-terminated UTF-16 and live through the synchronous call.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(windows))]
    eprintln!("Nova Terminal: {message}");
}
pub fn safe_child(root: &Path, parent: &Path, name: &str) -> anyhow::Result<PathBuf> {
    anyhow::ensure!(
        !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != "..",
        "Enter a single valid filename"
    );
    let parent = parent.canonicalize()?;
    anyhow::ensure!(
        parent.starts_with(root.canonicalize()?),
        "Path outside workspace"
    );
    Ok(parent.join(name))
}
