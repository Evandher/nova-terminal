//! Capture the application's own software framebuffer for deterministic render inspection.
//! This does not capture the desktop or other applications.
pub fn frame(
    path: &std::path::Path,
    width: u32,
    height: u32,
    pixels: &[u32],
) -> std::io::Result<()> {
    use std::io::Write;
    let stride = (width * 3 + 3) & !3;
    let bytes = stride * height;
    let mut header = vec![0u8; 54];
    header[..2].copy_from_slice(b"BM");
    header[2..6].copy_from_slice(&(54 + bytes).to_le_bytes());
    header[10..14].copy_from_slice(&54u32.to_le_bytes());
    header[14..18].copy_from_slice(&40u32.to_le_bytes());
    header[18..22].copy_from_slice(&width.to_le_bytes());
    header[22..26].copy_from_slice(&height.to_le_bytes());
    header[26..28].copy_from_slice(&1u16.to_le_bytes());
    header[28..30].copy_from_slice(&24u16.to_le_bytes());
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    file.write_all(&header)?;
    let mut row = vec![0u8; stride as usize];
    for y in (0..height).rev() {
        for x in 0..width {
            let c = pixels[(y * width + x) as usize];
            let at = x as usize * 3;
            row[at] = c as u8;
            row[at + 1] = (c >> 8) as u8;
            row[at + 2] = (c >> 16) as u8;
        }
        file.write_all(&row)?;
    }
    file.flush()
}
