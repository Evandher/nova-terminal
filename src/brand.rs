//! Pre-rasterized identity asset shared by the native window and workspace header.
const LOGO: &[u8] = include_bytes!("../assets/nova.rgba");
#[cfg(windows)]
const ICON_RESOURCE: u16 = 1; // assets/nova.rc

pub fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    ctx.load_texture(
        "Nova logo",
        egui::ColorImage::from_rgba_unmultiplied([64, 64], LOGO),
        egui::TextureOptions::LINEAR,
    )
}

pub fn window_icon() -> winit::window::Icon {
    #[cfg(windows)]
    if let Ok(icon) = windows_icon(Some(winit::dpi::PhysicalSize::new(16, 16))) {
        return icon;
    }
    rgba_icon()
}

#[cfg(windows)]
pub fn taskbar_icon() -> winit::window::Icon {
    // Let Windows select its default large-icon size from the executable's ICO.
    windows_icon(None).unwrap_or_else(|_| rgba_icon())
}

#[cfg(windows)]
fn windows_icon(
    size: Option<winit::dpi::PhysicalSize<u32>>,
) -> Result<winit::window::Icon, winit::window::BadIcon> {
    use winit::platform::windows::IconExtWindows;
    winit::window::Icon::from_resource(ICON_RESOURCE, size)
}

fn rgba_icon() -> winit::window::Icon {
    winit::window::Icon::from_rgba(LOGO.to_vec(), 64, 64)
        .expect("bundled Nova icon has a validated 64×64 RGBA buffer")
}

#[cfg(windows)]
pub fn identify_to_windows_shell() {
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let app_id: Vec<u16> = "Evandher.NovaTerminal".encode_utf16().chain([0]).collect();
    // SAFETY: the NUL-terminated UTF-16 buffer is valid for the duration of this call.
    let hr = unsafe { SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr()) };
    if hr < 0 {
        eprintln!("Nova Terminal: could not register taskbar identity ({hr:#x})");
    }
}

#[cfg(all(test, windows, target_env = "msvc"))]
#[test]
fn windows_loads_the_embedded_taskbar_icon() {
    windows_icon(None).expect("Windows must load the same native icon that Explorer extracts");
}
