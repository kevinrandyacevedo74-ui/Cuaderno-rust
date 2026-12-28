// PDF 1.4, written sequentially. No bitmap of the notebook or seekable destination is required.
use super::*;
use std::io::{self, Write};

pub struct Document {
    pub dir: std::path::PathBuf,
    pub name: String,
    pub pages: Vec<Arc<Page>>,
    pub background: bool,
}
impl Document {
    pub fn new(book: &Book, all: bool, background: bool) -> Self {
        let mut name: String = book
            .name
            .chars()
            .take(32)
            .map(|c| {
                if c.is_alphanumeric() || " _-".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        if name.trim().is_empty() {
            name = "Cuaderno".into();
        }
        let pages = if all {
            book.pages.clone()
        } else {
            name.push_str(&format!(" - p{}", book.index + 1));
            vec![book.pages[book.index].clone()]
        };
        Self {
            dir: Default::default(),
            name,
            pages,
            background,
        }
    }

    pub fn write(&self, dest: impl Write) -> io::Result<()> {
        let mut out = Stream {
            dest,
            bytes: 0,
            offsets: Vec::new(),
        };
        out.write_all(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")?;
        out.object()?;
        writeln!(out, "<< /Type /Catalog /Pages 2 0 R >>\nendobj")?;
        out.object()?;
        write!(out, "<< /Type /Pages /Count {} /Kids [", self.pages.len())?;
        for i in 0..self.pages.len() {
            write!(out, "{} 0 R ", 3 + 3 * i)?;
        }
        writeln!(out, "] >>\nendobj")?;
        for (i, page) in self.pages.iter().enumerate() {
            let dim = page.paper.dims();
            let k = 72.0 / 25.4;
            out.object()?;
            writeln!(
                out,
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.4} {:.4}] /Resources << /ExtGState << /HL << /Type /ExtGState /CA 0.60 /ca 0.60 >> >> >> /Contents {} 0 R >>\nendobj",
                dim.x * k,
                dim.y * k,
                4 + 3 * i
            )?;
            out.object()?;
            writeln!(out, "<< /Length {} 0 R >>\nstream", 5 + 3 * i)?;
            let start = out.bytes;
            writeln!(out, "{k:.8} 0 0 -{k:.8} 0 {:.4} cm", dim.y * k)?;
            if let Some(source) = page.source {
                source.write(&self.dir, &mut out, dim)?;
            }
            if self.background {
                paper(&mut out, page.paper)?;
            }
            for s in page.ordered() {
                stroke(&mut out, s)?;
            }
            let len = out.bytes - start;
            writeln!(out, "endstream\nendobj")?;
            out.object()?;
            writeln!(out, "{len}\nendobj")?;
        }
        let xref = out.bytes;
        let offsets = std::mem::take(&mut out.offsets);
        let count = offsets.len() + 1;
        writeln!(out, "xref\n0 {count}\n0000000000 65535 f ")?;
        for pos in offsets {
            writeln!(out, "{pos:010} 00000 n ")?;
        }
        writeln!(
            out,
            "trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF"
        )?;
        out.flush()
    }
}
struct Stream<W> {
    dest: W,
    bytes: u64,
    offsets: Vec<u64>,
}
impl<W: Write> Write for Stream<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let count = self.dest.write(data)?;
        self.bytes += count as u64;
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.dest.flush()
    }
}
impl<W: Write> Stream<W> {
    fn object(&mut self) -> io::Result<()> {
        self.offsets.push(self.bytes);
        let id = self.offsets.len();
        writeln!(self, "{id} 0 obj")
    }
}
fn paper(out: &mut impl Write, paper: Paper) -> io::Result<()> {
    let area = paper.area();
    if paper.margins != [0; 4] {
        writeln!(
            out,
            "q 0.88 0.65 0.61 RG 0.22 w {} {} {} {} re S Q",
            area.left(),
            area.top(),
            area.width(),
            area.height()
        )?;
    }
    if paper.pattern == 0 {
        return Ok(());
    }
    let step = paper.step();
    writeln!(out, "q 0.808 0.867 0.902 RG 0.624 0.710 0.757 rg 0.22 w")?;
    let cols = (area.left() as usize + step..area.right().ceil() as usize).step_by(step);
    for y in (area.top() as usize + step..area.bottom().ceil() as usize).step_by(step) {
        if paper.pattern == 3 {
            for x in cols.clone() {
                writeln!(
                    out,
                    "{:.2} {:.2} 0.66 0.66 re f",
                    x as f32 - 0.33,
                    y as f32 - 0.33
                )?;
            }
        } else {
            writeln!(out, "{} {y} m {} {y} l S", area.left(), area.right())?;
        }
    }
    if paper.pattern == 2 {
        for x in cols {
            writeln!(out, "{x} {} m {x} {} l S", area.top(), area.bottom())?;
        }
    }
    writeln!(out, "Q")
}
fn stroke(out: &mut impl Write, s: &Ink) -> io::Result<()> {
    let color = ui::ink_color(s.marker, s.color);
    writeln!(
        out,
        "q {:.5} {:.5} {:.5} RG 1 j 1 J",
        color.r() as f32 / 255.,
        color.g() as f32 / 255.,
        color.b() as f32 / 255.
    )?;
    if s.marker {
        writeln!(out, "/HL gs")?;
    }
    let first = &s.points[0];
    if s.points.len() == 1 {
        let width = if s.marker {
            s.width
        } else {
            s.width * first.force
        };
        writeln!(
            out,
            "{width:.4} w {0:.4} {1:.4} m {0:.4} {1:.4} l S",
            first.x, first.y
        )?;
    } else if s.marker || s.points.iter().all(|p| p.force == first.force) {
        let width = if s.marker {
            writeln!(out, "0 J")?;
            s.width
        } else {
            s.width * first.force
        };
        writeln!(out, "{width:.4} w {:.4} {:.4} m", first.x, first.y)?;
        for p in &s.points[1..] {
            writeln!(out, "{:.4} {:.4} l", p.x, p.y)?;
        }
        writeln!(out, "S")?;
    } else {
        for pair in s.points.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            writeln!(
                out,
                "{:.4} w {:.4} {:.4} m {:.4} {:.4} l S",
                s.width * 0.5 * (a.force + b.force),
                a.x,
                a.y,
                b.x,
                b.y
            )?;
        }
    }
    writeln!(out, "Q")
}
