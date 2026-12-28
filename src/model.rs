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
        let (w, h) = [(210., 297.), (148., 210.), (215.9, 279.4)][self.size];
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
    pub marker: bool,
    pub color: usize,
    pub width: f32,
    pub points: Vec<Point>,
}
impl Ink {
    pub fn intersects(&self, a: Pos2, b: Pos2, r: f32) -> bool {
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
    pub paper: Paper,
    pub strokes: Vec<Arc<Ink>>,
}
impl Page {
    pub fn new(paper: Paper) -> Arc<Self> {
        Arc::new(Self {
            paper,
            ..Self::default()
        })
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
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
pub const RGB: usize = 1 << 24;
fn valid_color(id: usize) -> bool {
    id < 12 || (RGB..2 * RGB).contains(&id)
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Library {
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
            && self.swatches.len() <= 6
            && self.swatches.iter().all(|&id| valid_color(id))
            && (self.books.is_empty() || self.current < self.books.len())
            && self.books.iter().all(|b| {
                b.folder <= self.folders.len()
                    && b.cover < 6
                    && b.index < b.pages.len()
                    && b.pages.iter().all(|p| {
                        p.paper.margins.iter().all(|&m| m <= 40)
                            && (p.paper.spacing == 0 || (3..=18).contains(&p.paper.spacing))
                            && p.paper.size < 3
                            && p.paper.pattern < 4
                            && p.strokes.iter().all(|s| {
                                valid_color(s.color)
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
