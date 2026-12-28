use egui::{Pos2, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Default, Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub struct Paper {
    pub size: usize,
    pub pattern: usize,
    pub wide: bool,
    // Left, top, right and bottom in mm. Spacing 0 uses the template default.
    pub margins: [u8; 4],
    pub spacing: u8,
}
impl Paper {
    pub fn step(self) -> usize {
        match (self.spacing, self.pattern) {
            (0, 1) => 8,
            (0, _) => 5,
            (n, _) => n as usize,
        }
    }
    pub fn area(self) -> egui::Rect {
        let [l, t, r, b] = self.margins.map(f32::from);
        egui::Rect::from_min_max(pos2(l, t), (self.dims() - vec2(r, b)).to_pos2())
    }
    pub fn dims(self) -> Vec2 {
        let (w, h) = [
            (210., 297.),
            (148., 210.),
            (215.9, 279.4),
            (297., 420.),
            (420., 594.),
            (840., 1188.),
            (1680., 2376.),
            (3360., 4752.),
        ][self.size];
        if self.wide { vec2(h, w) } else { vec2(w, h) }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub force: f32,
}
impl Point {
    pub fn pos(&self) -> Pos2 {
        pos2(self.x, self.y)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Ink {
    #[serde(skip)]
    pub bounds: std::sync::OnceLock<egui::Rect>,
    pub layer: u8,
    pub marker: bool,
    pub color: usize,
    pub width: f32,
    pub points: Vec<Point>,
}
impl Ink {
    // Bounds are cached only for committed ink. Edits reset the copy before mutation.
    pub fn bounds(&self) -> egui::Rect {
        *self.bounds.get_or_init(|| {
            let mut r = egui::Rect::NOTHING;
            let mut peak = 1f32;
            for p in &self.points {
                r.extend_with(p.pos());
                peak = peak.max(p.force);
            }
            r.expand(peak * self.width * 0.5)
        })
    }
    pub fn edit(s: &mut Arc<Self>) -> &mut Self {
        let ink = Arc::make_mut(s);
        ink.bounds.take();
        ink
    }
    pub fn intersects(&self, a: Pos2, b: Pos2, r: f32) -> bool {
        if !self
            .bounds()
            .intersects(egui::Rect::from_two_pos(a, b).expand(r))
        {
            return false;
        }
        let radius = r + self.width * 0.5;
        self.points
            .first()
            .is_some_and(|p| distance(p.pos(), a, b) <= radius)
            || self.points.windows(2).any(|s| {
                let c = s[0].pos();
                let d = s[1].pos();
                if a.x.min(b.x) - radius > c.x.max(d.x)
                    || a.x.max(b.x) + radius < c.x.min(d.x)
                    || a.y.min(b.y) - radius > c.y.max(d.y)
                    || a.y.max(b.y) + radius < c.y.min(d.y)
                {
                    return false;
                }
                let cross = |a: Pos2, b: Pos2, c: Pos2| (b - a).rot90().dot(c - a);
                (cross(a, b, c) * cross(a, b, d) < 0. && cross(c, d, a) * cross(c, d, b) < 0.)
                    || distance(a, c, d) <= radius
                    || distance(b, c, d) <= radius
                    || distance(d, a, b) <= radius
                    || distance(c, a, b) <= radius
            })
    }
}
pub fn distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(1e-9)).clamp(0., 1.);
    p.distance(a + ab * t)
}
pub fn inside(p: Pos2, path: &[Pos2]) -> bool {
    let mut yes = false;
    for (&a, &b) in path.iter().zip(path.iter().cycle().skip(1)) {
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
            yes = !yes
        }
    }
    yes
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
    pub audio: Option<u128>,
    pub source: Option<crate::sheet::Source>,
    pub active: u8,
    pub hidden: u8,
    pub marked: bool,
    pub paper: Paper,
    pub strokes: Vec<Arc<Ink>>,
}
pub const TAPE: u8 = 3;
impl Page {
    pub fn visible(&self, layer: u8) -> bool {
        self.hidden & (1 << layer) == 0
    }
    pub fn ordered(&self) -> impl Iterator<Item = &Arc<Ink>> {
        (0..=TAPE)
            .filter(|&layer| self.visible(layer))
            .flat_map(move |layer| {
                [true, false].into_iter().flat_map(move |marker| {
                    self.strokes
                        .iter()
                        .filter(move |s| s.layer == layer && s.marker == marker)
                })
            })
    }
    pub fn new(paper: Paper) -> Arc<Self> {
        Arc::new(Self {
            paper,
            ..Self::default()
        })
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
    pub starred: bool,
    pub folder: usize,
    pub name: String,
    pub pages: Vec<Arc<Page>>,
    pub index: usize,
    pub cover: usize,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Folder {
    pub name: String,
    pub parent: usize,
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub marker: bool,
    pub color: usize,
    pub width: f32,
    pub nib: u8,
    pub smooth: u8,
    pub pressure: bool,
}
pub const RGB: usize = 1 << 24;
fn valid_color(id: usize) -> bool {
    id < 12 || (RGB..2 * RGB).contains(&id)
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Library {
    pub recent: Vec<usize>,
    pub presets: Vec<Preset>,
    pub radius: u8,
    // Root = 0. Children always have a higher ID than their parent.
    pub folders: Vec<Folder>,
    pub swatches: Vec<usize>,
    pub books: Vec<Book>,
    pub current: usize,
    pub pen_only: bool,
}
impl Library {
    pub fn book(&self) -> &Book {
        &self.books[self.current]
    }
    pub fn edit_book(&mut self) -> &mut Book {
        &mut self.books[self.current]
    }
    pub fn page(&self) -> &Page {
        let b = self.book();
        &b.pages[b.index]
    }
    pub fn edit_page(&mut self) -> &mut Page {
        let b = self.edit_book();
        Arc::make_mut(&mut b.pages[b.index])
    }
    pub fn create(&mut self, name: String, paper: Paper, cover: usize) {
        self.current = self.books.len();
        self.books.push(Book {
            starred: false,
            folder: 0,
            name,
            pages: vec![Page::new(paper)],
            index: 0,
            cover,
        });
    }
    pub fn valid(&self) -> bool {
        self.folders
            .iter()
            .enumerate()
            .all(|(i, f)| f.parent <= i && !f.name.trim().is_empty())
            && self.presets.len() <= 6
            && self.presets.iter().all(|p| {
                p.nib <= 2
                    && p.smooth <= 2
                    && valid_color(p.color)
                    && (0.1..=16.).contains(&p.width)
            })
            && self.recent.len() <= 6
            && self.recent.iter().all(|&i| i < self.books.len())
            && (self.radius == 0 || (3..=32).contains(&self.radius))
            && self.swatches.len() <= 6
            && self.swatches.iter().all(|&id| valid_color(id))
            && (self.books.is_empty() || self.current < self.books.len())
            && self.books.iter().all(|b| {
                b.folder <= self.folders.len()
                    && b.cover < 6
                    && b.index < b.pages.len()
                    && b.pages.iter().all(|p| {
                        p.source.is_none_or(|src| src.valid())
                            && p.active <= TAPE
                            && p.visible(p.active)
                            && p.paper.margins.iter().all(|&m| m <= 40)
                            && (p.paper.spacing == 0 || (3..=18).contains(&p.paper.spacing))
                            && p.paper.size < 8
                            && p.paper.pattern < 4
                            && p.strokes.iter().all(|s| {
                                s.layer <= TAPE
                                    && valid_color(s.color)
                                    && s.width > 0.
                                    && s.width.is_finite()
                                    && !s.points.is_empty()
                                    && s.points.iter().all(|p| {
                                        p.x.is_finite() && p.y.is_finite() && p.force.is_finite()
                                    })
                            })
                    })
            })
    }
}
