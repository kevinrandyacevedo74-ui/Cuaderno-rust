// The native entry point exists only on Android. Desktop builds exercise the same modules in tests.
#![cfg(any(target_os = "android", test))]

#[cfg(target_os = "android")]
mod android;
mod geometry;
mod input;
mod model;
mod pdf;
mod sheet;
mod store;
mod ui;

use egui::{Pos2, Rect, Vec2};
use input::{Contact, Gesture};
use model::*;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Tool {
    #[default]
    Pen,
    Marker,
    Eraser,
    Lasso,
}
#[derive(Default, Clone, Copy, PartialEq)]
enum Screen {
    #[default]
    Library,
    Editor,
    New,
    Rename,
    Paper,
    Pages,
    Transfer,
    Delete,
    Style,
    Settings,
    Export,
    FolderName,
    MoveBook,
    Colors,
    Erasers,
    Studio,
    Search,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Control {
    Width,
    Channel(usize),
    Margin(usize),
    Spacing,
    Radius,
}
impl Control {
    fn range(self, marker: bool) -> (f32, f32) {
        match self {
            Self::Width if marker => (1., 16.),
            Self::Width => (0.1, 5.),
            Self::Channel(_) => (0., 255.),
            Self::Margin(_) => (0., 40.),
            Self::Spacing => (3., 18.),
            Self::Radius => (3., 32.),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Open(usize),
    Folder(usize),
    NewFolder,
    MoveBook(usize),
    Place,
    Colors,
    Custom,
    Slide(Control),
    Shapes,
    Partial(bool),
    Copy,
    Paste,
    New,
    Quick,
    Close,
    Home,
    Create,
    Rename,
    Key(char),
    Keyboard,
    Backspace,
    Shift,
    Size(usize),
    Pattern(usize),
    Wide(bool),
    Cover(usize),
    Paper,
    Pages,
    Transfer,
    Style,
    Settings,
    Export,
    Pdf(bool),
    Background,
    Smoothing(u8),
    Pressure,
    SendTo(usize),
    Go(usize),
    Add,
    Duplicate,
    Reorder(i32),
    Delete,
    Confirm,
    Tool(Tool),
    Color(usize),
    Width(usize),
    PenOnly,
    Undo,
    Redo,
    Fit,
    Retry,
    Dismiss,
    Voice,
    RemoveVoice,
    Studio,
    Search,
    Star(usize),
    Mark,
    Focus,
    Layer(u8),
    Visibility(u8),
    Grow,
    SavePreset,
    UsePreset(usize),
    ForgetPreset(usize),
    Nib(u8),
    Straight,
    Recolor(usize),
    CopySelection,
    DeleteSelection,
    ClearSelection,
}
#[derive(Default, Clone, Copy)]
struct View {
    zoom: f32,
    pan: Vec2,
}
#[derive(Clone, Copy)]
struct Frame {
    canvas: Rect,
    sheet: Rect,
    scale: f32,
}
impl Frame {
    fn page(&self, p: Pos2) -> Pos2 {
        ((p - self.sheet.min) / self.scale).to_pos2()
    }
    fn screen(&self, p: Pos2) -> Pos2 {
        self.sheet.min + p.to_vec2() * self.scale
    }
}
#[derive(Clone, Copy, PartialEq)]
struct Pen {
    smooth: u8,
    pressure: bool,
}
impl Default for Pen {
    fn default() -> Self {
        Self {
            smooth: 1,
            pressure: true,
        }
    }
}
#[derive(Default)]
struct App {
    pen: Pen,
    dir: std::path::PathBuf,
    previews: std::collections::HashMap<sheet::Source, egui::TextureHandle>,
    source_texture: Option<(sheet::Source, egui::TextureHandle)>,
    notice: Option<String>,
    focus: bool,
    voice: Option<bool>,
    toggle_voice: bool,
    straight: bool,
    nib: u8,
    near: Option<std::time::Instant>,
    no_paper: bool,
    export: Option<pdf::Document>,
    exporting: bool,
    result: Option<Result<String, String>>,
    lib: Library,
    screen: Screen,
    tool: Tool,
    colors: [usize; 2],
    widths: [f32; 2],
    folder: usize,
    destination: usize,
    moving: usize,
    rgb: [u8; 3],
    partial: bool,
    shapes: bool,
    clipboard: Vec<Arc<Ink>>,
    turn: i8,
    paper: Paper,
    title: String,
    cover: usize,
    keyboard: bool,
    uppercase: bool,
    cache: ui::InkCache,
    damaged: bool,
    rev: u64,
    saved: u64,
    failed: bool,
    recovered: bool,
    undo: Vec<Library>,
    redo: Vec<Library>,
    view: View,
    frame: Option<Frame>,
    hits: Vec<(Rect, Act)>,
    gesture: Option<Gesture>,
    contacts: BTreeMap<i32, Contact>,
    selected: Vec<usize>,
    scroll: f32,
    max_scroll: f32,
}
impl App {
    fn with_library(lib: Library) -> Self {
        Self {
            lib,
            colors: [0, 1],
            widths: [0.85, 5.],
            ..Default::default()
        }
    }
    fn change(&mut self) {
        if self.undo.len() >= 60 {
            self.undo.remove(0);
        }
        self.undo.push(self.lib.clone());
        self.redo.clear();
        self.dirty();
    }
    fn dirty(&mut self) {
        self.rev += 1;
    }
    fn reset_view(&mut self) {
        self.view = View::default();
        self.source_texture = None;
        self.cache = ui::InkCache::default();
        self.selected.clear();
    }
    fn show(&mut self, screen: Screen) {
        if screen != Screen::Pages {
            self.previews.clear();
        }
        if screen == Screen::Library {
            self.source_texture = None;
            self.cache = Default::default();
        }
        self.screen = screen;
        self.scroll = 0.;
        self.max_scroll = 0.;
        self.hits.clear();
        self.frame = None;
    }
    fn editor(&mut self) {
        self.show(Screen::Editor)
    }
    fn open(&mut self, i: usize) {
        self.lib.current = i;
        self.lib.recent.retain(|&n| n != i);
        self.lib.recent.insert(0, i);
        self.lib.recent.truncate(6);
        self.focus = false;
        self.folder = self.lib.book().folder;
        self.undo.clear();
        self.redo.clear();
        self.reset_view();
        self.editor();
        self.dirty();
    }
    fn go(&mut self, i: usize) {
        self.lib.edit_book().index = i;
        self.reset_view();
        self.editor();
        self.dirty();
    }
    fn style_index(&self) -> usize {
        usize::from(self.tool == Tool::Marker)
    }
    fn back(&mut self) -> bool {
        self.cancel();
        if self.voice.is_some() {
            self.toggle_voice = true;
            return true;
        }
        match self.screen {
            Screen::Library if self.folder > 0 => {
                self.folder = self.lib.folders[self.folder - 1].parent;
                self.show(Screen::Library);
            }
            Screen::Library => return false,
            Screen::MoveBook | Screen::FolderName | Screen::Search => self.show(Screen::Library),
            Screen::Colors => self.show(Screen::Style),
            Screen::Editor if !self.selected.is_empty() => self.selected.clear(),
            Screen::Editor if self.focus => self.focus = false,
            Screen::Editor => self.apply(Act::Home),
            Screen::New => self.show(Screen::Library),
            Screen::Transfer | Screen::Delete => self.show(Screen::Pages),
            _ => self.editor(),
        }
        true
    }
    fn radius(&self) -> f32 {
        if self.lib.radius == 0 {
            9.
        } else {
            self.lib.radius as f32
        }
    }
    fn preset(&self) -> Preset {
        let k = self.style_index();
        Preset {
            marker: k == 1,
            width: self.widths[k],
            color: self.colors[k],
            nib: self.nib,
            smooth: self.pen.smooth,
            pressure: self.pen.pressure,
        }
    }
    fn apply(&mut self, act: Act) {
        use Act::*;
        if self.voice.is_some()
            && !matches!(
                act,
                Voice
                    | Dismiss
                    | Fit
                    | Tool(_)
                    | Shapes
                    | PenOnly
                    | Focus
                    | ClearSelection
                    | Retry
                    | Recolor(_)
                    | DeleteSelection
                    | Copy
                    | CopySelection
                    | Paste
            )
        {
            self.notice = Some("Detén el audio para continuar".into());
            return;
        }
        if self.voice.is_some() && matches!(act,Tool(t) if t==self.tool) {
            return;
        }
        match act {
            Studio => self.show(Screen::Studio),
            Focus => {
                self.focus = !self.focus;
                self.editor();
            }
            Search => {
                self.title.clear();
                self.keyboard = true;
                self.uppercase = false;
                self.show(Screen::Search);
            }
            Star(i) => {
                self.lib.books[i].starred = !self.lib.books[i].starred;
                self.dirty();
            }
            Mark => {
                self.change();
                let p = self.lib.edit_page();
                p.marked = !p.marked;
            }
            Grow => {
                if self.lib.page().source.is_none() && self.lib.page().paper.size < 7 {
                    self.change();
                    let p = self.lib.edit_page();
                    p.paper.size = if p.paper.size <= 3 {
                        4
                    } else {
                        p.paper.size + 1
                    };
                    self.reset_view();
                }
                self.editor();
            }
            Layer(n) => {
                self.change();
                let page = self.lib.edit_page();
                page.active = n;
                page.hidden &= !(1 << n);
                self.selected.clear();
                self.shapes = false;
                self.tool = self::Tool::Pen;
                self.editor();
            }
            Visibility(n) => {
                self.change();
                let page = self.lib.edit_page();
                page.hidden ^= 1 << n;
                if !page.visible(page.active) {
                    page.active = if n == 0 { 1 } else { 0 };
                    page.hidden &= !(1 << page.active);
                }
                self.selected.clear();
            }
            SavePreset => {
                let preset = self.preset();
                self.lib.presets.retain(|&v| v != preset);
                self.lib.presets.insert(0, preset);
                self.lib.presets.truncate(6);
                self.dirty();
                self.editor();
            }
            ForgetPreset(i) => {
                self.lib.presets.remove(i);
                self.dirty();
            }
            UsePreset(i) => {
                let v = self.lib.presets[i];
                let k = v.marker as usize;
                self.tool = if v.marker {
                    self::Tool::Marker
                } else {
                    self::Tool::Pen
                };
                self.shapes = false;
                self.selected.clear();
                self.colors[k] = v.color;
                self.widths[k] = v.width;
                if !v.marker {
                    self.nib = v.nib;
                    self.pen = Pen {
                        smooth: v.smooth,
                        pressure: v.pressure,
                    };
                }
                if self.lib.page().active == TAPE {
                    self.lib.edit_page().active = 0;
                    self.lib.edit_page().hidden &= !1;
                    self.dirty();
                }
                self.editor();
            }
            Nib(i) => self.nib = i,
            Straight => self.straight = !self.straight,
            Recolor(color) => {
                self.change();
                let page = self.lib.edit_page();
                for &i in &self.selected {
                    Ink::edit(&mut page.strokes[i]).color = color;
                }
            }
            Home => {
                self.folder = self.lib.book().folder;
                self.show(Screen::Library)
            }
            NewFolder => {
                self.keyboard = true;
                self.uppercase = true;
                self.title.clear();
                self.show(Screen::FolderName);
            }
            Folder(i) => {
                if self.screen == Screen::Search {
                    self.folder = i;
                    self.show(Screen::Library);
                } else if self.screen == Screen::MoveBook {
                    self.destination = i;
                } else {
                    self.folder = i;
                }
                self.scroll = 0.;
                self.hits.clear();
            }
            MoveBook(i) => {
                self.moving = i;
                self.destination = self.folder;
                self.show(Screen::MoveBook);
            }
            Place => {
                self.lib.books[self.moving].folder = self.destination;
                self.folder = self.destination;
                self.dirty();
                self.show(Screen::Library);
            }
            Slide(_) => {}
            Shapes => {
                self.shapes = !self.shapes;
                self.tool = self::Tool::Pen;
                self.selected.clear();
            }
            Partial(v) => {
                self.partial = v;
                self.editor();
            }
            Colors => {
                let col = ui::ink_color(
                    self.tool == self::Tool::Marker,
                    self.colors[self.style_index()],
                );
                self.rgb = [col.r(), col.g(), col.b()];
                self.show(Screen::Colors);
            }
            Custom => {
                let [r, g, b] = self.rgb;
                let code = RGB | ((r as usize) << 16) | ((g as usize) << 8) | b as usize;
                self.lib.swatches.retain(|&c| c != code);
                self.lib.swatches.insert(0, code);
                self.lib.swatches.truncate(6);
                self.dirty();
                self.apply(Color(code));
            }
            Copy => {
                self.clipboard = self
                    .selected
                    .iter()
                    .map(|&i| self.lib.page().strokes[i].clone())
                    .collect();
                self.selected.clear();
            }
            Paste => {
                let content = self.clipboard.clone();
                self.insert_copy(&content);
            }
            Close => {
                self.back();
            }
            Voice => {
                self.toggle_voice = true;
                self.editor();
            }
            RemoveVoice => {
                self.change();
                self.lib.edit_page().audio = None;
            }
            Dismiss => self.notice = None,
            Retry => {
                self.recovered = false;
                self.dirty()
            }
            Open(i) => self.open(i),
            New => {
                self.title.clear();
                self.keyboard = false;
                self.uppercase = true;
                self.paper = model::Paper::default();
                self.cover = self.lib.books.len() % 6;
                self.show(Screen::New);
            }
            Quick => {
                if let Some(i) = self
                    .lib
                    .books
                    .iter()
                    .position(|b| b.folder == self.folder && b.name == "Apuntes rápidos")
                {
                    self.open(i);
                    self.lib.edit_book().index = self.lib.book().pages.len() - 1;
                    self.apply(Add);
                } else {
                    self.lib
                        .create("Apuntes rápidos".into(), model::Paper::default(), 1);
                    self.lib.edit_book().folder = self.folder;
                    self.open(self.lib.current);
                }
            }
            Rename => {
                self.keyboard = true;
                self.title = self.lib.book().name.clone();
                self.cover = self.lib.book().cover;
                self.uppercase = false;
                self.show(Screen::Rename);
            }
            Key(c) => {
                if self.title.chars().count() < 32 {
                    self.title.push(c);
                    self.uppercase = false;
                }
            }
            Keyboard => {
                self.keyboard = !self.keyboard;
                self.scroll = 0.;
            }
            Shift => self.uppercase = !self.uppercase,
            Backspace => {
                self.title.pop();
            }
            Cover(i) => self.cover = i,
            Size(i) => self.paper.size = i,
            Pattern(i) => self.paper.pattern = i,
            Wide(v) => self.paper.wide = v,
            Create => {
                let title = self.title.trim().to_string();
                match self.screen {
                    Screen::FolderName => {
                        let name = if title.is_empty() {
                            format!("Carpeta {}", self.lib.folders.len() + 1)
                        } else {
                            title
                        };
                        self.lib.folders.push(model::Folder {
                            name,
                            parent: self.folder,
                        });
                        self.dirty();
                        self.show(Screen::Library);
                    }
                    Screen::New => {
                        let name = if title.is_empty() {
                            format!("Cuaderno {}", self.lib.books.len() + 1)
                        } else {
                            title
                        };
                        self.lib.create(name, self.paper, self.cover);
                        self.lib.edit_book().folder = self.folder;
                        self.open(self.lib.current);
                    }
                    Screen::Rename => {
                        if !title.is_empty() {
                            self.change();
                            self.lib.edit_book().name = title;
                            self.lib.edit_book().cover = self.cover;
                        }
                        self.editor();
                    }
                    Screen::Paper => {
                        let old = self.lib.page().paper;
                        self.change();
                        let page = self.lib.edit_page();
                        page.paper = self.paper;
                        if old.dims() != self.paper.dims() {
                            let (from, to) = (old.dims(), self.paper.dims());
                            let k = (to.x / from.x).min(to.y / from.y);
                            let offset = (to - from * k) * 0.5;
                            for ink in &mut page.strokes {
                                let s = Ink::edit(ink);
                                s.width *= k;
                                for p in &mut s.points {
                                    p.x = p.x * k + offset.x;
                                    p.y = p.y * k + offset.y;
                                }
                            }
                        }
                        self.reset_view();
                        self.editor();
                    }
                    _ => {}
                }
            }
            Paper => {
                self.paper = self.lib.page().paper;
                self.show(Screen::Paper);
            }
            Pages => self.show(Screen::Pages),
            Style => {
                if self.tool != self::Tool::Marker {
                    self.tool = self::Tool::Pen;
                }
                self.selected.clear();
                self.show(Screen::Style)
            }
            Settings => self.show(Screen::Settings),
            Export => self.show(Screen::Export),
            Background => self.no_paper = !self.no_paper,
            Pdf(all) => {
                if !self.exporting {
                    self.result = None;
                    self.export = Some(pdf::Document::new(self.lib.book(), all, !self.no_paper));
                    self.export.as_mut().unwrap().dir.clone_from(&self.dir);
                    self.exporting = true;
                    self.scroll = 0.;
                }
            }
            Smoothing(n) => self.pen.smooth = n,
            Pressure => self.pen.pressure = !self.pen.pressure,
            Go(i) => self.go(i),
            Add | Duplicate => {
                self.change();
                let book = self.lib.edit_book();
                let page = book.pages[book.index].clone();
                book.index += 1;
                book.pages.insert(
                    book.index,
                    if act == Add {
                        Page::new(page.paper)
                    } else {
                        page
                    },
                );
                self.reset_view();
                self.editor();
            }
            Reorder(step) => {
                let b = self.lib.book();
                let target = b.index.saturating_add_signed(step as isize);
                if target != b.index && target < b.pages.len() {
                    self.change();
                    let b = self.lib.edit_book();
                    b.pages.swap(b.index, target);
                    b.index = target;
                }
            }
            Delete => self.show(Screen::Delete),
            Transfer => self.show(Screen::Transfer),
            Confirm | SendTo(_) => {
                self.change();
                let b = self.lib.edit_book();
                let p = b.pages.remove(b.index);
                if b.pages.is_empty() {
                    b.pages.push(Page::new(p.paper));
                }
                b.index = b.index.min(b.pages.len() - 1);
                if let SendTo(to) = act {
                    self.lib.current = to;
                    let destination = self.lib.edit_book();
                    destination.index = destination.pages.len();
                    destination.pages.push(p);
                }
                self.reset_view();
                self.editor();
            }
            Tool(tool) => {
                if tool == self.tool && tool == self::Tool::Eraser {
                    self.show(Screen::Erasers);
                }
                if !self.shapes
                    && tool == self.tool
                    && matches!(tool, self::Tool::Pen | self::Tool::Marker)
                {
                    self.show(Screen::Style);
                }
                self.shapes = false;
                self.tool = tool;
                self.selected.clear();
            }
            Width(i) => {
                let k = self.style_index();
                self.widths[k] = [[0.45, 0.85, 1.55, 2.5], [2.8, 5., 7., 10.]][k][i];
            }
            Color(i) => {
                let k = self.style_index();
                self.colors[k] = i;
                self.editor();
            }
            PenOnly => {
                self.lib.pen_only = !self.lib.pen_only;
                self.dirty();
            }
            Fit => self.reset_view(),
            Undo | Redo => {
                let (from, to) = if act == Undo {
                    (&mut self.undo, &mut self.redo)
                } else {
                    (&mut self.redo, &mut self.undo)
                };
                if let Some(mut last) = from.pop() {
                    last.pen_only = self.lib.pen_only;
                    last.presets.clone_from(&self.lib.presets);
                    last.recent.clone_from(&self.lib.recent);
                    last.radius = self.lib.radius;
                    for (old, now) in last.books.iter_mut().zip(&self.lib.books) {
                        old.starred = now.starred;
                    }
                    last.swatches.clone_from(&self.lib.swatches);
                    to.push(std::mem::replace(&mut self.lib, last));
                    self.reset_view();
                    self.dirty();
                }
            }
            ClearSelection => self.selected.clear(),
            CopySelection => {
                let copy: Vec<_> = self
                    .selected
                    .iter()
                    .map(|&i| self.lib.page().strokes[i].clone())
                    .collect();
                self.insert_copy(&copy);
            }
            DeleteSelection => {
                self.change();
                for &i in self.selected.iter().rev() {
                    self.lib.edit_page().strokes.remove(i);
                }
                self.selected.clear();
            }
        }
    }
    fn insert_copy(&mut self, strokes: &[Arc<Ink>]) {
        if strokes.is_empty() {
            return;
        }
        let mut r = Rect::NOTHING;
        for s in strokes {
            for p in &s.points {
                r.extend_with(p.pos());
            }
        }
        let size = self.lib.page().paper.dims();
        let scale = (size.x / r.width().max(0.01))
            .min(size.y / r.height().max(0.01))
            .min(1.);
        let limit = (size - r.size() * scale).max(Vec2::ZERO);
        let start = (r.min.to_vec2() + Vec2::splat(3.)).clamp(Vec2::ZERO, limit);
        self.change();
        let layer = self.lib.page().active;
        let list = &mut self.lib.edit_page().strokes;
        let index = list.len();
        for s in strokes {
            let mut part = geometry::transform(s, r.min, scale, start - r.min.to_vec2());
            part.layer = layer;
            list.push(Arc::new(part));
        }
        self.selected = (index..list.len()).collect();
    }
    fn slide(&mut self, field: Control, fraction: f32) {
        let k = self.style_index();
        let (min, max) = field.range(k == 1);
        let val = min + fraction.clamp(0., 1.) * (max - min);
        match field {
            Control::Width => self.widths[k] = (val * 100.).round() / 100.,
            Control::Channel(i) => self.rgb[i] = val.round() as u8,
            Control::Margin(i) => self.paper.margins[i] = val.round() as u8,
            Control::Radius => {
                self.lib.radius = val.round() as u8;
                self.dirty();
            }
            Control::Spacing => self.paper.spacing = val.round() as u8,
        }
    }
}
#[cfg(test)]
mod tests;
