// The native entry point exists only on Android. Desktop builds exercise the same modules in tests.
#![cfg(any(target_os = "android", test))]

#[cfg(target_os = "android")]
mod android;
mod input;
mod model;
mod pdf;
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
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Open(usize),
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
    near: Option<std::time::Instant>,
    no_paper: bool,
    export: Option<pdf::Document>,
    exporting: bool,
    result: Option<Result<String, String>>,
    lib: Library,
    screen: Screen,
    tool: Tool,
    colors: [usize; 2],
    widths: [usize; 2],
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
            widths: [1, 1],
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
        self.cache = ui::InkCache::default();
        self.selected.clear();
    }
    fn show(&mut self, screen: Screen) {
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
        match self.screen {
            Screen::Library => return false,
            Screen::Editor if !self.selected.is_empty() => self.selected.clear(),
            Screen::Editor | Screen::New => self.show(Screen::Library),
            Screen::Transfer | Screen::Delete => self.show(Screen::Pages),
            _ => self.editor(),
        }
        true
    }
    fn apply(&mut self, act: Act) {
        use Act::*;
        match act {
            Home => self.show(Screen::Library),
            Close => {
                self.back();
            }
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
                    .position(|b| b.name == "Apuntes rápidos")
                {
                    self.open(i);
                    self.lib.edit_book().index = self.lib.book().pages.len() - 1;
                    self.apply(Add);
                } else {
                    self.lib
                        .create("Apuntes rápidos".into(), model::Paper::default(), 1);
                    self.open(self.lib.current);
                }
            }
            Rename => {
                self.keyboard = true;
                self.title = self.lib.book().name.clone();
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
                    Screen::New => {
                        let name = if title.is_empty() {
                            format!("Cuaderno {}", self.lib.books.len() + 1)
                        } else {
                            title
                        };
                        self.lib.create(name, self.paper, self.cover);
                        self.open(self.lib.current);
                    }
                    Screen::Rename => {
                        if !title.is_empty() {
                            self.change();
                            self.lib.edit_book().name = title;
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
                                let s = Arc::make_mut(ink);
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
                if tool == self.tool && matches!(tool, self::Tool::Pen | self::Tool::Marker) {
                    self.show(Screen::Style);
                }
                self.tool = tool;
                self.selected.clear();
            }
            Width(i) => {
                let k = self.style_index();
                self.widths[k] = i;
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
                    to.push(std::mem::replace(&mut self.lib, last));
                    self.reset_view();
                    self.dirty();
                }
            }
            ClearSelection => self.selected.clear(),
            DeleteSelection | CopySelection => {
                self.change();
                let page = self.lib.edit_page();
                if act == DeleteSelection {
                    for &i in self.selected.iter().rev() {
                        page.strokes.remove(i);
                    }
                } else {
                    for &i in &self.selected {
                        let mut ink = (*page.strokes[i]).clone();
                        let max = page.paper.dims();
                        for p in &mut ink.points {
                            p.x = (p.x + 3.).min(max.x);
                            p.y = (p.y + 3.).min(max.y);
                        }
                        page.strokes.push(Arc::new(ink));
                    }
                }
                self.selected.clear();
            }
        }
    }
}
#[cfg(test)]
mod tests;
