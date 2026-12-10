//! Pre-rasterized identity asset: no runtime SVG/PNG decoder and no font atlas growth.
pub fn window_icon() -> winit::window::Icon {
    winit::window::Icon::from_rgba(include_bytes!("../assets/nova.rgba").to_vec(), 64, 64)
        .expect("bundled Nova icon has a validated 64×64 RGBA buffer")
}
