// Immutable imported pages live beside the library. Editing a stroke only
// rewrites a small reference, never the compressed background.
use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    os::raw::c_ulong,
    path::{Path, PathBuf},
};

#[link(name = "z")]
unsafe extern "C" {
    fn compressBound(len: c_ulong) -> c_ulong;
    fn compress2(out: *mut u8, n: *mut c_ulong, input: *const u8, len: c_ulong, level: i32) -> i32;
    fn uncompress(out: *mut u8, n: *mut c_ulong, input: *const u8, len: c_ulong) -> i32;
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Source {
    pub id: u128,
    pub page: u32,
    pub width: u32,
    pub height: u32,
}
impl Source {
    pub fn valid(self) -> bool {
        (1..=1600).contains(&self.width) && (1..=1600).contains(&self.height)
    }
    pub fn path(self, root: &Path) -> PathBuf {
        root.join(format!("pdf-{}-{}.z", self.id, self.page))
    }
    fn size(self) -> usize {
        self.width as usize * self.height as usize * 3
    }
    pub fn save(self, root: &Path, rgb: &[u8]) -> io::Result<()> {
        if !self.valid() || rgb.len() != self.size() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // All lengths fit uLong even on ARM32. zlib borrows both slices only during this call.
        let mut n = unsafe { compressBound(rgb.len() as _) };
        let mut bytes = vec![0; n as usize];
        if unsafe { compress2(bytes.as_mut_ptr(), &mut n, rgb.as_ptr(), rgb.len() as _, 2) } != 0 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut f = fs::File::create_new(self.path(root))?;
        f.write_all(&bytes[..n as usize])?;
        f.sync_all()?;
        let mut thumb = Vec::with_capacity(96 * 96 * 3);
        let [width, height] = self.small();
        for row in 0..height {
            for col in 0..width {
                let idx = (row * self.height as usize / height * self.width as usize
                    + col * self.width as usize / width)
                    * 3;
                thumb.extend_from_slice(&rgb[idx..idx + 3]);
            }
        }
        let _ = fs::write(self.path(root).with_extension("thumb"), thumb);
        Ok(())
    }
    fn small(self) -> [usize; 2] {
        let max = self.width.max(self.height) as usize;
        [self.width, self.height].map(|n| (96 * n as usize / max).max(1))
    }
    pub fn thumbnail(self, root: &Path, ctx: &Context) -> Option<TextureHandle> {
        let bytes = fs::read(self.path(root).with_extension("thumb")).ok()?;
        let size = self.small();
        if bytes.len() != size[0] * size[1] * 3 {
            return None;
        }
        Some(ctx.load_texture(
            "miniatura",
            ColorImage::from_rgb(size, &bytes),
            Default::default(),
        ))
    }
    fn read(self, root: &Path) -> io::Result<Vec<u8>> {
        if !self.valid() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let bytes = fs::read(self.path(root))?;
        let mut n = self.size() as c_ulong;
        let mut out = vec![0; self.size()];
        // Output capacity is exactly the validated image size. Reject truncated data.
        if unsafe { uncompress(out.as_mut_ptr(), &mut n, bytes.as_ptr(), bytes.len() as _) } != 0
            || n as usize != out.len()
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(out)
    }
    pub fn texture(self, root: &Path, ctx: &Context) -> Option<TextureHandle> {
        let rgb = self.read(root).ok()?;
        Some(ctx.load_texture(
            "pdf",
            ColorImage::from_rgb([self.width as usize, self.height as usize], &rgb),
            Default::default(),
        ))
    }
    fn fit(self, sheet: Rect) -> Rect {
        let v = vec2(self.width as f32, self.height as f32);
        Rect::from_center_size(
            sheet.center(),
            v * (sheet.width() / v.x).min(sheet.height() / v.y),
        )
    }
    pub fn paint(self, p: &Painter, tex: &TextureHandle, sheet: Rect) {
        p.image(
            tex.id(),
            self.fit(sheet),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
    }
    pub fn write(self, root: &Path, out: &mut impl Write, dim: Vec2) -> io::Result<()> {
        // Validate before exporting. ASCIIHex prevents embedded data from ending an inline image.
        self.read(root)?;
        let bytes = fs::read(self.path(root))?;
        let r = self.fit(Rect::from_min_size(pos2(0., 0.), dim));
        writeln!(
            out,
            "q {} 0 0 -{} {} {} cm\nBI /W {} /H {} /BPC 8 /CS /RGB /F [/AHx /Fl] ID",
            r.width(),
            r.height(),
            r.left(),
            r.bottom(),
            self.width,
            self.height
        )?;
        const HEX: &[u8] = b"0123456789ABCDEF";
        let mut line = [0u8; 128];
        for part in bytes.chunks(64) {
            for (i, &b) in part.iter().enumerate() {
                line[2 * i] = HEX[(b >> 4) as usize];
                line[2 * i + 1] = HEX[(b & 15) as usize];
            }
            out.write_all(&line[..part.len() * 2])?;
            out.write_all(b"\n")?;
        }
        writeln!(out, ">\nEI\nQ")
    }
}
