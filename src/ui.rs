mod controls;
mod simplify;
mod studio;
use super::*;
use egui::{Align2, Color32 as C, Context, FontId, Painter, Shape, Stroke, StrokeKind, pos2, vec2};
use egui_phosphor::regular as icon;
const BG: C = C::from_rgb(246, 247, 243);
const TEXT: C = C::from_rgb(32, 51, 48);
const SUB: C = C::from_rgb(87, 107, 102);
const GREEN: C = C::from_rgb(17, 104, 86);
const MINT: C = C::from_rgb(216, 239, 229);
const EDGE: C = C::from_rgb(221, 228, 222);
const WHITE: C = C::WHITE;
const RED: C = C::from_rgb(178, 58, 50);
const COVERS: [C; 6] = [
    GREEN,
    C::from_rgb(191, 94, 57),
    C::from_rgb(63, 94, 154),
    C::from_rgb(133, 84, 134),
    C::from_rgb(166, 122, 46),
    C::from_rgb(53, 68, 85),
];
pub(super) const PENS: [C; 6] = [
    C::from_rgb(31, 42, 54),
    C::from_rgb(41, 93, 205),
    C::from_rgb(207, 49, 62),
    GREEN,
    C::from_rgb(133, 65, 195),
    C::from_rgb(223, 110, 30),
];
pub(super) const MARKERS: [C; 6] = [
    C::from_rgb(119, 226, 175),
    C::from_rgb(255, 225, 70),
    C::from_rgb(255, 145, 187),
    C::from_rgb(95, 192, 247),
    C::from_rgb(186, 149, 247),
    C::from_rgb(255, 172, 90),
];
pub(super) fn ink_color(marker: bool, id: usize) -> C {
    if id >= RGB {
        return C::from_rgb((id >> 16) as u8, (id >> 8) as u8, id as u8);
    }
    if id < 6 {
        return if marker { MARKERS[id] } else { PENS[id] };
    }
    let extra = if marker {
        [
            [240, 115, 126],
            [205, 234, 88],
            [117, 224, 226],
            [248, 197, 152],
            [217, 205, 255],
            [162, 235, 117],
        ]
    } else {
        [
            [0, 0, 0],
            [96, 112, 128],
            [0, 144, 166],
            [205, 44, 137],
            [139, 84, 55],
            [194, 145, 12],
        ]
    };
    let [r, g, b] = extra[id - 6];
    C::from_rgb(r, g, b)
}
const SIZES: [&str; 8] = [
    "A4",
    "A5",
    "Carta",
    "A3",
    "Lienzo",
    "Lienzo ×2",
    "Lienzo ×4",
    "Lienzo ×8",
];
const PATTERNS: [&str; 4] = ["Blanco", "Rayado", "Cuadros", "Puntos"];
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn fill(p: &Painter, r: Rect, radius: u8, c: C) {
    p.rect_filled(r, radius, c);
}
fn line(p: &Painter, a: Pos2, b: Pos2, width: f32, c: C) {
    p.line_segment([a, b], Stroke::new(width, c));
}
fn label(p: &Painter, at: Pos2, s: &str, size: f32, col: C) {
    p.text(at, Align2::LEFT_CENTER, s, FontId::proportional(size), col);
}
fn center(p: &Painter, at: Pos2, s: &str, size: f32, col: C) {
    p.text(
        at,
        Align2::CENTER_CENTER,
        s,
        FontId::proportional(size),
        col,
    );
}
fn fit(p: &Painter, at: Pos2, width: f32, s: &str, size: f32, col: C) {
    let mut text = s.to_string();
    while text.chars().count() > 1
        && p.layout_no_wrap(text.clone(), FontId::proportional(size), col)
            .size()
            .x
            > width
    {
        if text.ends_with('…') {
            text.pop();
        }
        text.pop();
        text.push('…');
    }
    label(p, at, &text, size, col);
}
struct Panel {
    p: Painter,
    hits: Vec<(Rect, Act)>,
    pressed: Option<Act>,
    w: f32,
    h: f32,
}
impl Panel {
    fn hit(&mut self, r: Rect, a: Act) {
        let r = r.intersect(self.p.clip_rect());
        if r.is_positive() {
            self.hits.push((r, a));
        }
    }
    fn button(&mut self, r: Rect, a: Act, text: &str, primary: bool) {
        let c = if primary { GREEN } else { WHITE };
        fill(
            &self.p,
            r.shrink(2.),
            11,
            if self.pressed == Some(a) { SUB } else { c },
        );
        if !primary {
            self.p
                .rect_stroke(r.shrink(2.), 11, (1., EDGE), StrokeKind::Inside);
        }
        center(
            &self.p,
            r.center(),
            text,
            if r.width() < 92. { 13. } else { 15. },
            if primary || self.pressed == Some(a) {
                WHITE
            } else {
                TEXT
            },
        );
        self.hit(r, a);
    }
    fn switch(&mut self, r: Rect, a: Act, text: &str, on: bool) {
        let p = &self.p;
        fill(
            p,
            r.shrink(2.),
            11,
            if self.pressed == Some(a) { MINT } else { WHITE },
        );
        p.rect_stroke(r.shrink(2.), 11, (1., EDGE), StrokeKind::Inside);
        label(p, pos2(r.left() + 16., r.center().y), text, 15., TEXT);
        let rail = Rect::from_center_size(r.right_center() - vec2(37., 0.), vec2(42., 24.));
        fill(p, rail, 12, if on { GREEN } else { C::from_gray(155) });
        p.circle_filled(
            rail.center() + vec2(if on { 9. } else { -9. }, 0.),
            9.,
            WHITE,
        );
        self.hit(r, a);
    }
    fn icon(&mut self, r: Rect, a: Act, glyph: &str, active: bool) {
        if active || self.pressed == Some(a) {
            fill(&self.p, r.shrink(4.), 11, MINT)
        }
        center(
            &self.p,
            r.center(),
            glyph,
            23.,
            if active { GREEN } else { TEXT },
        );
        self.hit(r, a);
    }
    fn head(&mut self, s: &str, ok: Option<(Act, &str)>) {
        fill(&self.p, rect(0., 0., self.w, 56.), 0, WHITE);
        self.icon(rect(2., 4., 48., 48.), Act::Close, icon::X, false);
        fit(&self.p, pos2(55., 28.), self.w - 160., s, 19., TEXT);
        if let Some((a, t)) = ok {
            self.button(rect(self.w - 100., 5., 92., 46.), a, t, true);
        }
    }
    fn clip(&mut self, top: f32, bottom: f32) {
        self.p = self
            .p
            .with_clip_rect(rect(0., top, self.w, (self.h - top - bottom).max(0.)));
    }
    fn palette(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        colors: [C; 6],
        current: usize,
        action: fn(usize) -> Act,
    ) {
        let step = w / 6.;
        for (i, c) in colors.iter().enumerate() {
            let r = rect(x + i as f32 * step, y, step, 48.);
            self.p.circle_filled(r.center(), 13., *c);
            if current == i {
                self.p.circle_stroke(r.center(), 17., (2., TEXT));
            }
            self.hit(r, action(i));
        }
    }
}
pub fn context() -> Context {
    let ctx = Context::default();
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);
    ctx
}
impl App {
    pub fn paint(&mut self, ctx: &Context, w: f32, h: f32) {
        let mut u = Panel {
            p: ctx.layer_painter(egui::LayerId::background()),
            hits: vec![],
            pressed: match self.gesture {
                Some(Gesture::Tap(_, _, _, a)) => a,
                _ => None,
            },
            w,
            h,
        };
        fill(&u.p, rect(0., 0., w, h), 0, BG);
        self.frame = None;
        if self.damaged {
            center(
                &u.p,
                pos2(w / 2., h / 2. - 25.),
                "No se pudo leer la biblioteca",
                18.,
                RED,
            );
            center(
                &u.p,
                pos2(w / 2., h / 2. + 5.),
                "Los archivos se conservaron intactos.",
                14.,
                SUB,
            );
            center(
                &u.p,
                pos2(w / 2., h / 2. + 30.),
                "Reinicia la aplicación para reintentar.",
                14.,
                SUB,
            );
            return;
        }
        let status = u.p.clone();
        self.max_scroll = 0.;
        match self.screen {
            Screen::Library => self.library_ui(&mut u),
            Screen::Studio => self.studio(&mut u),
            Screen::Search => self.form(&mut u),
            Screen::Editor => self.editor_ui(&mut u),
            Screen::Colors => self.picker(&mut u),
            Screen::MoveBook => self.move_book_ui(&mut u),
            Screen::New | Screen::FolderName | Screen::Paper | Screen::Rename => self.form(&mut u),
            Screen::Pages => self.pages(&mut u),
            Screen::Transfer => self.transfer(&mut u),
            _ => self.options(&mut u),
        }
        self.scroll = self.scroll.min(self.max_scroll);
        if let Some(recording) = self.voice {
            let r = rect(
                w * 0.5 - 97.,
                if self.focus { 8. } else { h - 48. },
                194.,
                46.,
            );
            fill(&status, r, 11, if recording { RED } else { GREEN });
            center(
                &status,
                r.center(),
                if recording {
                    "Grabando · Detener"
                } else {
                    "Audio · Detener"
                },
                15.,
                WHITE,
            );
            u.hits.push((r, Act::Voice));
        }
        if self.failed || self.recovered {
            let r = rect(5., h - 50., w - 10., 46.);
            fill(&status, r, 10, if self.failed { RED } else { GREEN });
            center(
                &status,
                r.center(),
                if self.failed {
                    "Sin guardar · Reintentar"
                } else {
                    "Copia recuperada · Aceptar"
                },
                15.,
                WHITE,
            );
            u.hits.push((r, Act::Retry));
        }
        if let Some(t) = &self.notice {
            let r = rect(6., h - 59., w - 12., 52.);
            fill(&status, r, 10, GREEN);
            fit(
                &status,
                r.left_center() + vec2(12., 0.),
                w - 70.,
                t,
                15.,
                WHITE,
            );
            center(
                &status,
                r.right_center() - vec2(25., 0.),
                icon::X,
                18.,
                WHITE,
            );
            u.hits.push((r, Act::Dismiss));
        }
        self.hits = u.hits;
    }
    fn library_ui(&mut self, u: &mut Panel) {
        let (w, h) = (u.w, u.h);
        let width = (w - 36.).min(1010.);
        let x = (w - width) / 2.;
        let folders: Vec<_> = self
            .lib
            .folders
            .iter()
            .enumerate()
            .filter(|(_, f)| f.parent == self.folder)
            .collect();
        let mut books: Vec<_> = self
            .lib
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| b.folder == self.folder)
            .collect();
        books.sort_by_key(|(_, b)| !b.starred);
        let empty = books.is_empty() && folders.is_empty();
        let wide = width >= 665.;
        let y = if wide { 88. } else { 84. };
        let cols = ((width + 16.) / 168.).floor().max(2.) as usize;
        let step = (width + 16.) / cols as f32;
        let ch = (step * 1.28).min(236.);
        let start = if wide { 120. } else { 156. };
        let rows = books.len().div_ceil(cols) as f32;
        let top = if folders.is_empty() {
            start
        } else {
            start + folders.len().div_ceil(cols) as f32 * 56. + 16.
        };
        self.max_scroll = if empty {
            0.
        } else {
            (top + rows * (ch + 76.) - h + 10.).max(0.)
        };
        let p = u.p.clone();
        fill(&p, rect(x, 20., 37., 37.), 10, GREEN);
        let name = if self.folder == 0 {
            "Mis cuadernos"
        } else {
            &self.lib.folders[self.folder - 1].name
        };
        center(
            &p,
            pos2(x + 18.5, 38.5),
            if self.folder == 0 {
                icon::NOTEBOOK
            } else {
                icon::ARROW_LEFT
            },
            24.,
            WHITE,
        );
        if self.folder > 0 {
            u.hit(
                rect(x - 3., 16., 45., 45.),
                Act::Folder(self.lib.folders[self.folder - 1].parent),
            );
        }
        let fx = x + width - if wide { 376. } else { 46. };
        fit(
            &p,
            pos2(x + 48., 38.),
            fx - x - 97.,
            name,
            if w < 350. {
                18.
            } else if w < 395. {
                21.
            } else {
                25.
            },
            TEXT,
        );
        u.icon(
            rect(fx - 45., 14., 45., 48.),
            Act::Search,
            icon::MAGNIFYING_GLASS,
            false,
        );
        u.icon(
            rect(fx, 14., 46., 48.),
            Act::NewFolder,
            icon::FOLDER_PLUS,
            false,
        );
        let (bx, by, bw) = if wide {
            (x + width - 320., 14., 320.)
        } else {
            (x, y - 6., width)
        };
        u.button(
            rect(bx, by, bw * 0.47, 50.),
            Act::Quick,
            &format!("{}  Rápido", icon::NOTE_PENCIL),
            false,
        );
        u.button(
            rect(bx + bw * 0.47, by, bw * 0.53, 50.),
            Act::New,
            &format!("{}  Nuevo", icon::PLUS),
            true,
        );
        u.clip(start - 12., 0.);
        let p = u.p.clone();
        if empty {
            let mid = pos2(w / 2., start + (h - start) * 0.46);
            let k = ((h - start - 100.) / 180.).clamp(0.15, 1.25);
            let base = mid.y + 48. * k;
            if h - start > 145. {
                for (i, (dx, dy, col)) in [(-80., -92., 2), (0., -115., 0), (43., -82., 1)]
                    .into_iter()
                    .enumerate()
                {
                    let size = if i == 1 { 94. } else { 74. };
                    cover(
                        &p,
                        rect(
                            mid.x + (dx - size * 0.5) * k,
                            base + dy * k,
                            size * k,
                            -dy * k,
                        ),
                        COVERS[col],
                        i,
                    );
                }
            }
            let t = if h - start > 145. {
                base + 37.
            } else {
                mid.y - 12.
            };
            center(&p, pos2(mid.x, t), "Tu primera página", 23., TEXT);
            center(
                &p,
                pos2(mid.x, t + 31.),
                "Elige Nuevo para preparar tu cuaderno",
                14.,
                SUB,
            );
            center(
                &p,
                pos2(mid.x, t + 52.),
                "o Rápido para escribir al instante.",
                14.,
                SUB,
            );
            return;
        }
        for (n, (i, f)) in folders.into_iter().enumerate() {
            let r = rect(
                x + (n % cols) as f32 * step,
                start + (n / cols) as f32 * 56. - self.scroll,
                step - 16.,
                54.,
            );
            if p.clip_rect().intersects(r) {
                u.folder_row(r, i + 1, &f.name);
            }
        }
        for (n, (i, b)) in books.into_iter().enumerate() {
            let r = rect(
                x + (n % cols) as f32 * step,
                top + (n / cols) as f32 * (ch + 76.) - self.scroll,
                step - 16.,
                ch,
            );
            if !p.clip_rect().intersects(r.expand(64.)) {
                continue;
            }
            cover(&p, r, COVERS[b.cover], b.cover);
            fit(
                &p,
                r.left_bottom() + vec2(0., 21.),
                r.width(),
                &b.name,
                17.,
                TEXT,
            );
            let count = b.pages.len();
            label(
                &p,
                r.left_bottom() + vec2(0., 43.),
                &format!("{count} página{}", if count == 1 { "" } else { "s" }),
                13.,
                SUB,
            );
            u.hit(rect(r.left(), r.top(), r.width(), ch + 56.), Act::Open(i));
            let pin = rect(r.left() + 2., r.top() + 2., 40., 40.);
            fill(
                &p,
                pin.shrink(4.),
                9,
                if b.starred {
                    C::from_rgb(255, 222, 145)
                } else {
                    C::from_white_alpha(225)
                },
            );
            u.icon(
                pin,
                Act::Star(i),
                if b.starred {
                    icon::PUSH_PIN_SLASH
                } else {
                    icon::PUSH_PIN
                },
                false,
            );
            let badge = rect(r.right() - 42., r.top() + 2., 40., 40.);
            fill(&p, badge.shrink(4.), 9, C::from_white_alpha(225));
            u.icon(badge, Act::MoveBook(i), icon::FOLDER_OPEN, false);
        }
    }
}
fn cover(p: &Painter, r: Rect, color: C, variant: usize) {
    let w = r.width();
    let h = r.height();
    fill(p, r.translate(vec2(1., 4.)), 9, EDGE);
    fill(p, r, 9, color);
    let p = &p.with_clip_rect(r.shrink(1.));
    let pt = |x: f32, y: f32| r.min + vec2(w * x, h * y);
    let cream = C::from_rgb(254, 237, 198);
    p.circle_filled(pt(0.64, 0.36), w * 0.17, cream);
    for (i, phase) in [0.3, 1.8, 3.3].into_iter().enumerate() {
        let color = C::from_white_alpha(38 + i as u8 * 13);
        for k in 0..9 {
            let path = (0..=35)
                .map(|j| {
                    let x = j as f32 / 35.;
                    pt(
                        x,
                        0.54 + 0.104 * i as f32
                            + 0.014 * k as f32
                            + 0.095 * (x * 4.8 + phase + variant as f32).sin(),
                    )
                })
                .collect();
            p.add(Shape::line(path, (w / 132., color)));
        }
    }
    fill(
        p,
        rect(r.left() + w * 0.09, r.top(), w * 0.025, h),
        0,
        C::from_black_alpha(44),
    );
    fill(
        p,
        rect(r.right() - w * 0.18, r.top(), w * 0.035, h),
        0,
        C::from_black_alpha(57),
    );
}
impl App {
    fn form(&mut self, u: &mut Panel) {
        use Act::*;
        let new = self.screen == Screen::New;
        let rename = self.screen == Screen::Rename;
        let folder = self.screen == Screen::FolderName;
        let search = self.screen == Screen::Search;
        let title = if search {
            "Buscar"
        } else if folder {
            "Nueva carpeta"
        } else if new {
            "Nuevo cuaderno"
        } else if rename {
            "Cambiar título"
        } else {
            "Papel"
        };
        u.head(
            title,
            if search {
                Some((Keyboard, if self.keyboard { "Ver" } else { "Teclado" }))
            } else {
                Some((Create, if new || folder { "Crear" } else { "Aplicar" }))
            },
        );
        u.clip(56., 0.);
        let w = (u.w - 24.).min(550.);
        let x = (u.w - w) / 2.;
        let p = u.p.clone();
        let mut y = 66. - self.scroll;
        if new || rename || folder || search {
            let field = rect(x, y, w, 44.);
            fill(&p, field, 9, WHITE);
            p.rect_stroke(field, 9, (1., GREEN), StrokeKind::Inside);
            let hint = if search {
                "Cuaderno o carpeta".into()
            } else if folder {
                format!("Carpeta {}", self.lib.folders.len() + 1)
            } else if new {
                format!("Cuaderno {}", self.lib.books.len() + 1)
            } else {
                "Título".into()
            };
            let display = if self.title.is_empty() {
                hint
            } else if self.keyboard {
                format!("{}│", self.title)
            } else {
                self.title.clone()
            };
            let text = p.layout_no_wrap(
                display,
                FontId::proportional(17.),
                if self.title.is_empty() { SUB } else { TEXT },
            );
            if new || search || rename {
                u.hit(field, Keyboard);
                center(
                    &p,
                    field.right_center() - vec2(22., 0.),
                    if self.keyboard {
                        icon::CARET_UP
                    } else {
                        icon::KEYBOARD
                    },
                    21.,
                    GREEN,
                );
            }
            let mut inner = field.shrink(8.);
            if new || search || rename {
                inner.max.x -= 34.;
            }
            p.with_clip_rect(inner).galley(
                pos2((x + 12.).min(inner.right() - text.size().x), y + 11.),
                text,
                TEXT,
            );
            y += 50.;
            if self.keyboard {
                let kh = if u.h < 670. { 35. } else { 42. };
                for row in [
                    "1234567890",
                    "qwertyuiop",
                    "asdfghjklñ",
                    "zxcvbnm.-",
                    "áéíóúü",
                ] {
                    let step = w / 10.;
                    let start = x + (w - step * row.chars().count() as f32) * 0.5;
                    for (i, key) in row.chars().enumerate() {
                        let c = if self.uppercase {
                            key.to_uppercase().next().unwrap()
                        } else {
                            key
                        };
                        let r = rect(start + step * i as f32, y, step, kh);
                        fill(
                            &p,
                            r.shrink(1.5),
                            6,
                            if u.pressed == Some(Key(c)) {
                                MINT
                            } else {
                                WHITE
                            },
                        );
                        center(&p, r.center(), &c.to_string(), 16., TEXT);
                        u.hit(r, Key(c));
                    }
                    if row.starts_with('á') {
                        u.icon(
                            rect(x, y, step * 2., kh),
                            Shift,
                            icon::ARROW_FAT_UP,
                            self.uppercase,
                        );
                        u.icon(
                            rect(x + w - step * 2., y, step * 2., kh),
                            Backspace,
                            icon::BACKSPACE,
                            false,
                        );
                    }
                    y += kh;
                }
                u.button(rect(x, y, w, kh + 3.), Key(' '), "Espacio", false);
                y += kh + 12.;
            } else {
                y += 14.;
            }
        }
        if search {
            self.search_results(u, x, y, w);
            return;
        }
        if new || rename {
            label(&p, pos2(x + 3., y + 9.), "Portada", 14., SUB);
            y += 20.;
            u.palette(x, y, w, COVERS, self.cover, Cover);
            y += 56.;
        }
        if !rename && !folder {
            if new || self.lib.page().source.is_none() {
                label(&p, pos2(x + 3., y + 9.), "Tamaño", 14., SUB);
                y += 23.;
                for (i, s) in SIZES.iter().take(5).enumerate() {
                    u.button(
                        rect(x + w * i as f32 / 5., y, w / 5., 46.),
                        Size(i),
                        s,
                        self.paper.size.min(4) == i,
                    );
                }
                y += 50.;
                for (i, s) in ["Vertical", "Horizontal"].iter().enumerate() {
                    u.button(
                        rect(x + w * i as f32 / 2., y, w / 2., 46.),
                        Wide(i == 1),
                        s,
                        self.paper.wide == (i == 1),
                    );
                }
                y += 65.;
            } else {
                label(
                    &p,
                    pos2(x + 3., y + 12.),
                    "Tamaño fijo para alinear el PDF",
                    15.,
                    SUB,
                );
                y += 53.;
            }
            label(&p, pos2(x + 3., y), "Plantilla", 14., SUB);
            y += 15.;
            for (i, s) in PATTERNS.iter().enumerate() {
                let r = rect(x + i as f32 * w / 4., y, w / 4., 88.);
                fill(&p, r.shrink(3.), 9, WHITE);
                let preview = r.shrink(9.);
                paper(
                    &p.with_clip_rect(preview),
                    rect(preview.min.x, preview.min.y, preview.width(), 42.),
                    model::Paper {
                        pattern: i,
                        spacing: self.paper.spacing,
                        ..Default::default()
                    },
                    1.5,
                    true,
                );
                p.rect_stroke(
                    r.shrink(3.),
                    9,
                    if self.paper.pattern == i {
                        (2., GREEN)
                    } else {
                        (1., EDGE)
                    },
                    StrokeKind::Inside,
                );
                center(&p, pos2(r.center().x, r.bottom() - 19.), s, 12., TEXT);
                u.hit(r, Pattern(i));
            }
            y += 96.;
            u.field(
                rect(x, y, w, 45.),
                Control::Spacing,
                if self.paper.pattern == 1 {
                    "Interlineado"
                } else {
                    "Separación"
                },
                self.paper.step(),
                GREEN,
            );
            y += 63.;
            label(&p, pos2(x + 4., y), "Márgenes de la hoja", 15., SUB);
            y += 14.;
            for (i, t) in ["Izquierdo", "Superior", "Derecho", "Inferior"]
                .iter()
                .enumerate()
            {
                u.field(
                    rect(x, y, w, 45.),
                    Control::Margin(i),
                    t,
                    self.paper.margins[i] as usize,
                    GREEN,
                );
                y += 46.;
            }
            y += 10.;
            if !new {
                center(
                    &p,
                    pos2(u.w / 2., y + 10.),
                    "La tinta se ajustará sin recortarse.",
                    13.,
                    SUB,
                );
                y += 30.;
            }
        }
        u.button(
            rect(x, y, w, 52.),
            Create,
            if folder {
                "Crear carpeta"
            } else if new {
                "Crear cuaderno"
            } else {
                "Aplicar cambios"
            },
            true,
        );
        self.max_scroll = (y + self.scroll + 70. - u.h).max(0.);
    }
    fn options(&mut self, u: &mut Panel) {
        use Act::*;
        let style = self.screen == Screen::Style;
        let marker = self.tool == self::Tool::Marker;
        u.head(
            match self.screen {
                Screen::Erasers => "Borrador",
                Screen::Delete => "Eliminar página",
                Screen::Export => "Exportar PDF",
                Screen::Style if marker => "Resaltador",
                Screen::Style => "Pluma",
                _ => "Opciones",
            },
            None,
        );
        let w = (u.w - 24.).min(500.);
        let x = (u.w - w) / 2.;
        u.clip(56., 0.);
        let p = u.p.clone();
        let y = 75. - self.scroll;
        if self.screen == Screen::Erasers {
            for (i, (name, help)) in [
                ("Por trazo", "Elimina cada trazo que toques."),
                ("Por píxeles", "Borra solo la zona por donde pases."),
            ]
            .iter()
            .enumerate()
            {
                let r = rect(x, y + 100. * i as f32, w, 52.);
                u.button(r, Partial(i == 1), name, self.partial == (i == 1));
                center(&p, r.center() + vec2(0., 45.), help, 14., SUB);
            }
            let r = rect(x, y + 202., w, 48.);
            label(&p, r.left_center() + vec2(4., 0.), "Radio", 15., SUB);
            u.slider(
                rect(x + 64., r.top(), w - 136., 48.),
                Control::Radius,
                self.radius(),
                false,
                GREEN,
            );
            p.circle_stroke(
                pos2(r.right() - 37., r.center().y),
                self.radius(),
                (1., GREEN),
            );
            center(
                &p,
                pos2(r.right() - 37., r.center().y),
                &format!("{}", self.radius()),
                13.,
                TEXT,
            );
            self.max_scroll = (360. - u.h).max(0.);
            return;
        } else if self.screen == Screen::Export {
            let book = self.lib.book();
            let page = self.lib.page();
            let area = rect(x + 2., y, w - 4., 112.);
            fill(&p, area, 14, MINT);
            let scale = 84. / page.paper.dims().max_elem();
            let sheet = Rect::from_center_size(pos2(x + 58., y + 56.), page.paper.dims() * scale);
            fill(
                &p,
                sheet.translate(vec2(1., 2.)),
                2,
                C::from_black_alpha(23),
            );
            fill(&p, sheet, 2, WHITE);
            if let Some((src, tex)) = &self.source_texture
                && Some(*src) == page.source
            {
                src.paint(&p, tex, sheet);
            }
            if !self.no_paper {
                paper(&p, sheet, page.paper, scale, true);
            }
            let frame = Frame {
                canvas: area,
                sheet,
                scale,
            };
            let preview = p.with_clip_rect(sheet);
            for s in page.ordered() {
                stroke(&preview, &frame, s, Vec2::ZERO);
            }
            fit(&p, pos2(x + 114., y + 32.), w - 128., &book.name, 18., TEXT);
            label(
                &p,
                pos2(x + 114., y + 57.),
                &format!(
                    "{}  ·  Página {} de {}",
                    SIZES[page.paper.size],
                    book.index + 1,
                    book.pages.len()
                ),
                13.,
                SUB,
            );
            label(&p, pos2(x + 114., y + 81.), "PDF  /  Descargas", 13., GREEN);
            let y = y + 63.;
            if self.exporting {
                center(&p, pos2(u.w / 2., y + 100.), "Creando PDF…", 17., GREEN);
            } else {
                u.switch(
                    rect(x, y + 63., w, 52.),
                    Background,
                    "Incluir plantilla",
                    !self.no_paper,
                );
                u.button(
                    rect(x, y + 127., w, 52.),
                    Pdf(false),
                    &format!("Página actual   ·   {}", book.index + 1),
                    false,
                );
                u.button(
                    rect(x, y + 182., w, 52.),
                    Pdf(true),
                    &format!("Cuaderno completo   ·   {}", book.pages.len()),
                    true,
                );
                if let Some(result) = &self.result {
                    match result {
                        Ok(name) => {
                            fill(&p, rect(x + 2., y + 252., w - 4., 72.), 12, MINT);
                            label(
                                &p,
                                pos2(x + 16., y + 274.),
                                "PDF guardado en Descargas",
                                15.,
                                GREEN,
                            );
                            fit(&p, pos2(x + 16., y + 299.), w - 32., name, 13., SUB);
                        }
                        Err(message) => fit(&p, pos2(x + 6., y + 270.), w - 12., message, 14., RED),
                    }
                } else {
                    center(
                        &p,
                        pos2(u.w / 2., y + 264.),
                        "El PDF conserva la tinta y el tamaño.",
                        14.,
                        SUB,
                    );
                    center(
                        &p,
                        pos2(u.w / 2., y + 286.),
                        "Los originales se editan en la aplicación.",
                        13.,
                        SUB,
                    );
                }
            }
        } else if style {
            let k = self.style_index();
            label(&p, pos2(x + 4., y + 10.), "Grosor", 15., SUB);
            p.text(
                pos2(x + w - 5., y + 10.),
                Align2::RIGHT_CENTER,
                format!("{:.2} mm", self.widths[k]).replace('.', ","),
                FontId::proportional(16.),
                GREEN,
            );
            let presets = [[0.45, 0.85, 1.55, 2.5], [2.8, 5., 7., 10.]][k];
            for (i, &width) in presets.iter().enumerate() {
                let r = rect(x + i as f32 * w / 4., y + 28., w / 4., 58.);
                fill(
                    &p,
                    r.shrink(3.),
                    10,
                    if self.widths[k] == width { MINT } else { WHITE },
                );
                line(
                    &p,
                    r.left_center() + vec2(15., 0.),
                    r.right_center() - vec2(15., 0.),
                    [1., 2., 4., 7.][i] * (k + 1) as f32,
                    TEXT,
                );
                u.hit(r, Width(i));
            }
            u.slider(
                rect(x, y + 86., w, 40.),
                Control::Width,
                self.widths[k],
                marker,
                GREEN,
            );
            let y = y + 31.;
            label(&p, pos2(x + 4., y + 110.), "Color", 15., SUB);
            u.palette(
                x,
                y + 130.,
                w,
                if marker { MARKERS } else { PENS },
                self.colors[k],
                Color,
            );
            u.button(
                rect(x, y + 182., w, 46.),
                Colors,
                "Paleta y color personalizado",
                false,
            );
            let y = y + 44.;
            let mut done = 201.;
            if !marker {
                label(&p, pos2(x + 4., y + 209.), "Suavizado del trazo", 15., SUB);
                for (i, text) in ["Directo", "Suave", "Intenso"].iter().enumerate() {
                    u.button(
                        rect(x + i as f32 * w / 3., y + 228., w / 3., 48.),
                        Smoothing(i as u8),
                        text,
                        self.pen.smooth == i as u8,
                    );
                }
                u.switch(
                    rect(x, y + 284., w, 50.),
                    Pressure,
                    "Presión del lápiz",
                    self.pen.pressure,
                );
                done = 348.;
            }
            if marker {
                u.switch(
                    rect(x, y + done, w, 50.),
                    Straight,
                    "Resaltado recto",
                    self.straight,
                );
            } else {
                for (i, t) in ["Pluma", "Bolígrafo", "Caligrafía"].iter().enumerate() {
                    u.button(
                        rect(x + i as f32 * w / 3., y + done, w / 3., 48.),
                        Nib(i as u8),
                        t,
                        self.nib == i as u8,
                    );
                }
            }
            done += 58.;
            u.button(
                rect(x, y + done, w * 0.62, 50.),
                SavePreset,
                "Guardar en estuche",
                false,
            );
            u.button(
                rect(x + w * 0.62, y + done, w * 0.38, 50.),
                Close,
                "Listo",
                true,
            );
            self.max_scroll = (y + self.scroll + done + 68. - u.h).max(0.);
            return;
        } else if self.screen == Screen::Delete {
            center(
                &p,
                pos2(u.w / 2., y + 14.),
                &format!("¿Eliminar la página {}?", self.lib.book().index + 1),
                17.,
                TEXT,
            );
            center(
                &p,
                pos2(u.w / 2., y + 50.),
                "Puedes deshacerlo desde el editor.",
                14.,
                SUB,
            );
            u.button(rect(x, y + 82., w / 2., 52.), Close, "Cancelar", false);
            u.button(
                rect(x + w / 2., y + 82., w / 2., 52.),
                Confirm,
                "Eliminar",
                true,
            );
        } else {
            for (i, (a, t)) in [
                (Export, "Exportar PDF"),
                (Rename, "Cambiar título"),
                (Paper, "Tamaño y plantilla"),
                (Pages, "Organizar páginas"),
            ]
            .iter()
            .enumerate()
            {
                u.button(rect(x, y + i as f32 * 55., w, 51.), *a, t, *a == Export);
            }
            u.switch(
                rect(x, y + 220., w, 51.),
                PenOnly,
                "Solo lápiz",
                self.lib.pen_only,
            );
            for (i, t) in [
                "En Solo lápiz, mueve la hoja con un dedo.",
                "Si escribes con el dedo, mueve con dos.",
                "Pellizca con dos dedos para ampliar.",
                "Toca la herramienta activa para ajustarla.",
            ]
            .iter()
            .enumerate()
            {
                center(&p, pos2(u.w / 2., y + 297. + i as f32 * 24.), t, 13., SUB);
            }
        }
        self.max_scroll = (y + self.scroll + 407. - u.h).max(0.);
    }
    fn transfer(&mut self, u: &mut Panel) {
        u.head("Mover página", None);
        u.clip(56., 0.);
        let w = (u.w - 32.).min(510.);
        let x = (u.w - w) / 2.;
        let mut y = 84. - self.scroll;
        label(&u.p, pos2(x, y), "Elige el cuaderno de destino", 16., SUB);
        y += 25.;
        for (i, b) in self.lib.books.iter().enumerate() {
            if i == self.lib.current {
                continue;
            }
            let r = rect(x, y, w, 60.);
            fill(&u.p, r, 10, WHITE);
            fill(&u.p, rect(x + 12., y + 11., 29., 38.), 4, COVERS[b.cover]);
            fit(&u.p, pos2(x + 55., y + 30.), w - 93., &b.name, 17., TEXT);
            center(
                &u.p,
                r.right_center() - vec2(20., 0.),
                icon::CARET_RIGHT,
                20.,
                SUB,
            );
            u.hit(r, Act::SendTo(i));
            y += 68.;
        }
        self.max_scroll = (y + self.scroll + 15. - u.h).max(0.);
    }
    fn pages(&mut self, u: &mut Panel) {
        use Act::*;
        u.head("Páginas", Some((Add, "+ Añadir")));
        let w = (u.w - 20.).min(750.);
        let x = (u.w - w) / 2.;
        let b = self.lib.book();
        let cols = (w / 135.).floor().max(2.) as usize;
        let step = w / cols as f32;
        let top = if self.lib.books.len() > 1 {
            u.button(
                rect(x, 128., w, 44.),
                Transfer,
                "Mover a otro cuaderno",
                false,
            );
            176.
        } else {
            129.
        };
        let p = u.p.clone();
        center(
            &p,
            pos2(u.w / 2., 70.),
            &format!("Página {} de {}", b.index + 1, b.pages.len()),
            14.,
            SUB,
        );
        for (i, (act, text)) in [
            (Reorder(-1), "← Antes"),
            (Reorder(1), "Después →"),
            (Duplicate, "Duplicar"),
            (Delete, "Eliminar"),
        ]
        .iter()
        .enumerate()
        {
            u.button(
                rect(x + i as f32 * w / 4., 81., w / 4., 45.),
                *act,
                text,
                false,
            );
        }
        u.clip(top, 0.);
        let p = u.p.clone();
        let mut visible = std::collections::HashSet::new();
        for (i, page) in b.pages.iter().enumerate() {
            let r = rect(
                x + (i % cols) as f32 * step,
                top + step * (i / cols) as f32 - self.scroll,
                step,
                step,
            );
            if !p.clip_rect().intersects(r) {
                continue;
            }
            if i == b.index {
                fill(&p, r.shrink(4.), 10, MINT);
            }
            let scale = (step - 47.) / page.paper.dims().max_elem();
            let sheet =
                Rect::from_center_size(r.center() - vec2(0., 11.), page.paper.dims() * scale);
            fill(&p, sheet, 1, WHITE);
            let frame = Frame {
                canvas: r,
                sheet,
                scale,
            };
            if let Some(src) = page.source {
                visible.insert(src);
                if let std::collections::hash_map::Entry::Vacant(e) = self.previews.entry(src)
                    && let Some(tex) = src.thumbnail(&self.dir, p.ctx())
                {
                    e.insert(tex);
                }
                if let Some(tex) = self.previews.get(&src) {
                    src.paint(&p, tex, sheet);
                }
            }
            paper(&p.with_clip_rect(sheet), sheet, page.paper, scale, true);
            if page.marked {
                center(
                    &p,
                    r.right_top() + vec2(-21., 22.),
                    icon::BOOKMARK,
                    19.,
                    GREEN,
                );
            }
            for s in page.ordered() {
                stroke(&p.with_clip_rect(sheet), &frame, s, Vec2::ZERO);
            }
            p.rect_stroke(
                sheet,
                1,
                (1., if i == b.index { GREEN } else { EDGE }),
                StrokeKind::Inside,
            );
            center(
                &p,
                pos2(r.center().x, r.bottom() - 18.),
                &format!("{}", i + 1),
                14.,
                TEXT,
            );
            u.hit(r, Go(i));
        }
        self.previews.retain(|k, _| visible.contains(k));
        self.max_scroll = (top + b.pages.len().div_ceil(cols) as f32 * step - u.h).max(0.);
    }
}
impl App {
    fn editor_ui(&mut self, u: &mut Panel) {
        let (w, h) = (u.w, u.h);
        let compact = w >= 550. && h < 500.;
        let top = if self.focus {
            0.
        } else if compact {
            52.
        } else {
            104.
        };
        let p = u.p.clone();
        let bottom = if self.focus { h } else { h - 48. };
        let canvas = rect(0., top, w, (bottom - top).max(1.));
        fill(&p, canvas, 0, C::from_rgb(224, 230, 226));
        self.frame = Some(Frame {
            sheet: canvas,
            canvas,
            scale: 1.,
        });
        self.update_frame();
        let f = self.frame.unwrap();
        if let Some(src) = self.lib.page().source
            && self.source_texture.as_ref().map(|t| t.0) != Some(src)
        {
            self.source_texture = src.texture(&self.dir, p.ctx()).map(|tex| (src, tex));
            if self.source_texture.is_none() {
                self.notice = Some("Falta el fondo del PDF".into());
            }
        }
        let book = self.lib.book();
        let index = book.index;
        let page = self.lib.page();
        let q = p.with_clip_rect(canvas);
        fill(
            &q,
            f.sheet.translate(vec2(0., 2.)),
            3,
            C::from_black_alpha(23),
        );
        fill(&q, f.sheet, 2, WHITE);
        let q = q.with_clip_rect(f.sheet);
        if let Some((src, tex)) = &self.source_texture
            && Some(*src) == page.source
        {
            src.paint(&q, tex, f.sheet);
        }
        paper(&q, f.sheet, page.paper, f.scale, false);
        let ppp = p.ctx().pixels_per_point();
        if self.cache.sheet != Some((f.sheet, ppp)) {
            self.cache = InkCache {
                sheet: Some((f.sheet, ppp)),
                ..Default::default()
            };
        }
        let strokes = match &self.gesture {
            Some(Gesture::Partial(_, _, list, _)) => list,
            _ => &page.strokes,
        };
        let resize = if let Some(Gesture::Scale(_, _, factor)) = self.gesture {
            self.selection_bounds().map(|r| (r.min, factor))
        } else {
            None
        };
        self.cache.items.truncate(strokes.len());
        self.cache.items.resize_with(strokes.len(), || None);
        let visible = Rect::from_two_pos(f.page(q.clip_rect().min), f.page(q.clip_rect().max))
            .expand(2. / f.scale);
        let populated = strokes
            .iter()
            .fold(1u8 << page.active, |mask, s| mask | (1 << s.layer));
        for layer in 0..=TAPE {
            if !page.visible(layer) || populated & (1 << layer) == 0 {
                continue;
            }
            for marker in [true, false] {
                for (i, s) in strokes.iter().enumerate() {
                    if s.layer != layer
                        || s.marker != marker
                        || matches!(&self.gesture,Some(Gesture::Erase(_,_,set)) if set.contains(&i))
                    {
                        continue;
                    }
                    if let Some((origin, scale)) = resize
                        && self.selected.contains(&i)
                    {
                        let transformed = geometry::transform(s, origin, scale, Vec2::ZERO);
                        stroke(&q, &f, &transformed, Vec2::ZERO);
                        continue;
                    }
                    let offset = match &self.gesture {
                        Some(Gesture::Move(_, _, v)) if self.selected.contains(&i) => *v,
                        _ => Vec2::ZERO,
                    };
                    if !s.bounds().translate(offset).intersects(visible) {
                        self.cache.items[i] = None;
                        continue;
                    }
                    if offset != Vec2::ZERO || matches!(self.gesture, Some(Gesture::Pinch(..))) {
                        stroke(&q, &f, s, offset);
                    } else {
                        let entry = &mut self.cache.items[i];
                        if entry
                            .as_ref()
                            .is_none_or(|item| !Arc::ptr_eq(&item.source, s))
                        {
                            let shapes = geometry(&f, s, Vec2::ZERO, ppp);
                            let bounds = shapes.iter().fold(Rect::NOTHING, |r, shape| {
                                r.union(shape.visual_bounding_rect())
                            });
                            *entry = Some(CachedInk {
                                source: s.clone(),
                                shapes,
                                bounds,
                            });
                        }
                        if let Some(item) = entry
                            && item.bounds.intersects(q.clip_rect())
                        {
                            for shape in &item.shapes {
                                q.add(shape.clone());
                            }
                        }
                    }
                }
                if let Some(Gesture::Draw(_, ink)) = &self.gesture
                    && ink.layer == layer
                    && ink.marker == marker
                {
                    stroke(&q, &f, ink, Vec2::ZERO)
                }
            }
        }
        if let Some(Gesture::Loop(_, points)) = &self.gesture {
            q.add(Shape::line(
                points.iter().map(|&p| f.screen(p)).collect(),
                (1.7, GREEN),
            ));
        }
        if let Some(Gesture::Erase(_, at, _) | Gesture::Partial(_, at, _, _)) = self.gesture {
            q.circle_stroke(f.screen(at), self.radius(), (1., SUB));
        }
        if let Some(r) = self.selection_bounds() {
            let off = if let Some(Gesture::Move(_, _, v)) = self.gesture {
                v
            } else {
                Vec2::ZERO
            };
            let corner = f.screen(r.min + r.size() * resize.map_or(1., |(_, scale)| scale) + off);
            let r = Rect::from_min_max(f.screen(r.min + off), corner).expand(5.);
            fill(&q, r, 4, C::from_rgba_unmultiplied(40, 145, 120, 28));
            q.rect_stroke(r, 4, (1.5, GREEN), StrokeKind::Outside);
            if r.size().length() > 21. {
                fill(
                    &p.with_clip_rect(canvas),
                    Rect::from_center_size(corner, Vec2::splat(22.)),
                    11,
                    GREEN,
                );
                center(
                    &p.with_clip_rect(canvas),
                    corner,
                    icon::ARROWS_OUT_SIMPLE,
                    16.,
                    WHITE,
                );
            }
        }
        if self.focus {
            let r = rect(w - 52., 6., 46., 46.);
            fill(&p, r, 12, C::from_white_alpha(222));
            u.icon(r, Act::Focus, icon::CORNERS_IN, false);
            return;
        }
        fill(&p, rect(0., 0., w, top), 0, WHITE);
        u.icon(rect(1., 2., 46., 48.), Act::Home, icon::CARET_LEFT, false);
        let save = if self.failed {
            "Sin guardar"
        } else if self.rev == self.saved {
            "Guardado"
        } else {
            "Guardando…"
        };
        let tw = if compact {
            (w - 450.).min(230.)
        } else {
            (w - 188.).min(264.)
        };
        fit(&p, pos2(49., 16.), tw, &book.name, 17., TEXT);
        label(
            &p,
            pos2(49., 36.),
            &format!(
                "{} · {}",
                if page.active == TAPE {
                    "Cinta"
                } else if page.source.is_some() {
                    "PDF"
                } else {
                    SIZES[page.paper.size]
                },
                save
            ),
            12.,
            SUB,
        );
        u.hit(rect(48., 0., tw, 50.), Act::Rename);
        u.icon(
            rect(w - 49., 2., 48., 48.),
            Act::Settings,
            icon::GEAR_SIX,
            false,
        );
        if !compact {
            u.icon(
                rect(w - 96., 2., 46., 48.),
                Act::Studio,
                icon::STACK,
                page.active != 0,
            );
            u.icon(
                rect(w - 141., 2., 45., 48.),
                Act::Focus,
                icon::CORNERS_OUT,
                false,
            );
            self.shortcuts(u, tw + 52., w - 144.);
        }
        let y = if compact { 2. } else { 53. };
        let avail = if compact { w - 110. - tw } else { w };
        let step = (avail / 8.).min(55.);
        let left = if compact {
            w - 54. - 8. * step
        } else {
            (w - 8. * step) / 2.
        };
        for (i, (tool, glyph)) in [
            (Tool::Pen, icon::PEN_NIB),
            (Tool::Marker, icon::HIGHLIGHTER),
            (Tool::Eraser, icon::ERASER),
            (Tool::Lasso, icon::LASSO),
        ]
        .into_iter()
        .enumerate()
        {
            u.icon(
                rect(left + i as f32 * step, y, step, 48.),
                Act::Tool(tool),
                glyph,
                self.tool == tool && !(tool == Tool::Pen && self.shapes),
            );
        }
        let er = pos2(left + 2.5 * step, y + 42.);
        if self.partial {
            p.circle_filled(er, 2.5, GREEN);
        }
        u.icon(
            rect(left + 4. * step, y, step, 48.),
            Act::Shapes,
            icon::SHAPES,
            self.tool == Tool::Pen && self.shapes,
        );
        let swatch = rect(left + step * 5., y, step, 48.);
        let color = if self.tool == Tool::Marker {
            ink_color(true, self.colors[1])
        } else {
            ink_color(false, self.colors[0])
        };
        p.circle_filled(swatch.center(), 10., color);
        p.circle_stroke(swatch.center(), 13., (1., EDGE));
        u.hit(swatch, Act::Style);
        for (i, a, glyph, on) in [
            (6., Act::Undo, icon::ARROW_U_UP_LEFT, !self.undo.is_empty()),
            (7., Act::Redo, icon::ARROW_U_UP_RIGHT, !self.redo.is_empty()),
        ] {
            let r = rect(left + i * step, y, step, 48.);
            if on {
                u.icon(r, a, glyph, false)
            } else {
                center(&p, r.center(), glyph, 22., C::from_gray(189))
            }
        }
        fill(&p, rect(0., bottom, w, 48.), 0, WHITE);
        if self.selected.is_empty() {
            let cw = (w / 7.).min(49.);
            u.icon(
                rect(2., bottom, cw, 48.),
                Act::PenOnly,
                if self.lib.pen_only {
                    icon::HAND_PALM
                } else {
                    icon::HAND_TAP
                },
                self.lib.pen_only,
            );
            let zoom = rect(cw + 2., bottom, cw + 4., 48.);
            center(
                &p,
                zoom.center(),
                &format!("{:.0}%", self.view.zoom * 100.),
                13.,
                SUB,
            );
            u.hit(zoom, Act::Fit);
            let mid = w / 2.;
            if index > 0 {
                u.icon(
                    rect(mid - 1.35 * cw, bottom, cw, 48.),
                    Act::Go(index - 1),
                    icon::CARET_LEFT,
                    false,
                );
            }
            let pag = rect(mid - 0.35 * cw, bottom, 1.4 * cw, 48.);
            center(
                &p,
                pag.center(),
                &format!("{} / {}", index + 1, book.pages.len()),
                14.,
                TEXT,
            );
            u.hit(pag, Act::Pages);
            if index + 1 < book.pages.len() {
                u.icon(
                    rect(mid + 1.05 * cw, bottom, cw, 48.),
                    Act::Go(index + 1),
                    icon::CARET_RIGHT,
                    false,
                );
            }
            u.icon(
                rect(w - cw * 1.1, bottom, cw, 48.),
                Act::Add,
                icon::FILE_PLUS,
                true,
            );
            if self.tool == Tool::Lasso && !self.clipboard.is_empty() {
                let paste = rect(w - 90., bottom - 54., 84., 48.);
                u.button(paste, Act::Paste, "Pegar", true);
            }
            if w > 410. {
                u.icon(
                    rect(w - cw * 2.2, bottom, cw, 48.),
                    if compact { Act::Studio } else { Act::Pages },
                    if compact {
                        icon::STACK
                    } else {
                        icon::GRID_FOUR
                    },
                    false,
                );
            }
        } else {
            for (i, c) in PENS.iter().enumerate() {
                let r = rect(w * 0.5 + (i as f32 - 3.) * 40., bottom - 45., 40., 40.);
                fill(&p, r, 7, WHITE);
                p.circle_filled(r.center(), 10., *c);
                u.hit(r, Act::Recolor(i));
            }
            let mut actions = vec![
                (Act::Copy, "Copiar"),
                (Act::CopySelection, "Duplicar"),
                (Act::DeleteSelection, "Borrar"),
            ];
            if !self.clipboard.is_empty() {
                actions.push((Act::Paste, "Pegar"));
            }
            actions.push((Act::ClearSelection, "Listo"));
            let step = w / actions.len() as f32;
            for (i, (a, s)) in actions.into_iter().enumerate() {
                u.button(
                    rect(i as f32 * step, bottom, step, 48.),
                    a,
                    s,
                    a == Act::ClearSelection,
                );
            }
        }
    }
}
fn paper(p: &Painter, r: Rect, paper: Paper, scale: f32, preview: bool) {
    let pattern = paper.pattern;
    let [l, t, right, b] = paper.margins.map(f32::from);
    let r = Rect::from_min_max(r.min + vec2(l, t) * scale, r.max - vec2(right, b) * scale);
    if paper.margins != [0; 4] {
        p.rect_stroke(r, 0, (0.9, C::from_rgb(225, 167, 156)), StrokeKind::Inside);
    }
    if pattern == 0 {
        return;
    }
    let p = &p.with_clip_rect(r);
    let mut step = paper.step() as f32 * scale;
    while step < if preview { 4. } else { 2.5 } {
        step *= 2.;
    }
    let clip = p.clip_rect();
    let col = if preview {
        C::from_rgb(174, 192, 205)
    } else {
        C::from_rgb(206, 221, 230)
    };
    let range = |lo: f32, hi: f32, origin: f32| {
        ((lo - origin) / step).floor().max(1.) as i32..=((hi - origin) / step).ceil() as i32
    };
    let xs = range(clip.left(), clip.right(), r.left());
    let ys = range(clip.top(), clip.bottom(), r.top());
    if pattern == 3 {
        for iy in ys {
            for ix in xs.clone() {
                let at = r.min + vec2(ix as f32, iy as f32) * step;
                fill(
                    p,
                    Rect::from_center_size(at, Vec2::splat((scale * 0.75).clamp(1.3, 3.))),
                    0,
                    C::from_rgb(159, 181, 193),
                );
            }
        }
    } else {
        for iy in ys {
            let y = r.top() + iy as f32 * step;
            line(p, pos2(r.left(), y), pos2(r.right(), y), 0.8, col);
        }
        if pattern == 2 {
            for ix in xs {
                let x = r.left() + ix as f32 * step;
                line(p, pos2(x, r.top()), pos2(x, r.bottom()), 0.8, col);
            }
        }
    }
}
// The current page reuses its meshes while drawing. Editing a stroke
// replaces its Arc, invalidating only that entry. No GPU data is serialized.
#[derive(Default)]
pub(super) struct InkCache {
    sheet: Option<(Rect, f32)>,
    items: Vec<Option<CachedInk>>,
}
struct CachedInk {
    source: Arc<Ink>,
    shapes: Vec<Shape>,
    bounds: Rect,
}
fn stroke(p: &Painter, f: &Frame, s: &Ink, offset: Vec2) {
    for shape in geometry(f, s, offset, p.ctx().pixels_per_point()) {
        p.add(shape);
    }
}
// One triangle strip per stroke. Width follows the pressure samples.
fn geometry(f: &Frame, s: &Ink, offset: Vec2, ppp: f32) -> Vec<Shape> {
    let color = if s.marker {
        ink_color(true, s.color).gamma_multiply(0.60)
    } else {
        ink_color(false, s.color)
    };
    let pos = |pt: &Point| f.screen(pt.pos() + offset);
    let radius =
        |pt: &Point| (s.width * f.scale * 0.5 * if s.marker { 1. } else { pt.force }).max(0.46);
    let first = &s.points[0];
    if s.points.len() == 1 {
        return vec![Shape::circle_filled(pos(first), radius(first), color)];
    }
    let reduced = simplify::samples(s, f.scale * ppp);
    let pts = &*reduced;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve_exact(pts.len() * 4);
    mesh.indices.reserve_exact((pts.len() - 1) * 18);
    let mut prev = Vec2::Y;
    for (i, pt) in pts.iter().enumerate() {
        let at = pos(pt);
        let before = pos(&pts[i.saturating_sub(1)]);
        let after = pos(&pts[(i + 1).min(pts.len() - 1)]);
        let tangent = after - before;
        let normal = if tangent.length_sq() > 1e-6 {
            tangent.normalized().rot90()
        } else {
            prev
        };
        prev = normal;
        let r = radius(pt);
        let aa = 0.5 / ppp;
        for (d, c) in [
            (-r - aa, C::TRANSPARENT),
            (-(r - aa).max(0.), color),
            ((r - aa).max(0.), color),
            (r + aa, C::TRANSPARENT),
        ] {
            mesh.colored_vertex(at + normal * d, c);
        }
        if i > 0 {
            let j = (i as u32 - 1) * 4;
            for k in j..j + 3 {
                mesh.add_triangle(k, k + 1, k + 4);
                mesh.add_triangle(k + 1, k + 5, k + 4);
            }
        }
    }
    let mut shapes = vec![Shape::mesh(mesh)];
    if !s.marker {
        for pt in [first, s.points.last().unwrap()] {
            shapes.push(Shape::circle_filled(pos(pt), radius(pt), color));
        }
    }
    shapes
}
