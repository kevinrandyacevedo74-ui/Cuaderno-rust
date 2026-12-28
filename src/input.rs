use super::*;
use egui::vec2;
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub p: Pos2,
    pub stylus: bool,
    pub rubber: bool,
    pub force: f32,
}
pub enum Gesture {
    Tap(i32, Pos2, f32, Option<Act>),
    Draw(i32, Ink),
    Slide(i32, Control, Rect),
    Pan(i32, View, Pos2),
    Partial(i32, Pos2, Vec<Arc<Ink>>, bool),
    Scale(i32, Pos2, f32),
    Erase(i32, Pos2, BTreeSet<usize>),
    Loop(i32, Vec<Pos2>),
    Move(i32, Pos2, Vec2),
    Pinch(View, Pos2, f32),
}
impl Gesture {
    fn owner(&self) -> Option<i32> {
        match self {
            Self::Tap(i, ..)
            | Self::Slide(i, ..)
            | Self::Pan(i, ..)
            | Self::Partial(i, ..)
            | Self::Scale(i, ..)
            | Self::Draw(i, ..)
            | Self::Erase(i, ..)
            | Self::Loop(i, ..)
            | Self::Move(i, ..) => Some(*i),
            Self::Pinch(..) => None,
        }
    }
}
fn pressure(c: Contact, enabled: bool) -> f32 {
    if enabled && c.stylus && c.force > 0. && c.force.is_finite() {
        0.48 + 0.88 * c.force.min(1.).sqrt()
    } else {
        1.
    }
}
impl App {
    pub fn cancel(&mut self) {
        self.contacts.clear();
        self.abort();
    }
    fn abort(&mut self) {
        self.turn = 0;
        if let Some(Gesture::Pinch(view, ..) | Gesture::Pan(_, view, _)) = self.gesture.take() {
            self.view = view;
        }
    }
    fn pair(&self) -> (Pos2, f32) {
        let mut it = self.contacts.values();
        let a = it.next().unwrap().p;
        let b = it.next().unwrap().p;
        (a.lerp(b, 0.5), a.distance(b).max(1.))
    }
    fn action_at(&self, p: Pos2) -> Option<Act> {
        self.hits
            .iter()
            .rev()
            .find(|(rect, _)| rect.contains(p))
            .map(|x| x.1)
    }
    // Proximity is advisory. Some drivers omit HoverExit, so it expires by itself.
    pub fn proximity(&mut self, near: bool) {
        self.near = near.then(std::time::Instant::now);
        if near
            && !self.contacts.values().any(|t| t.stylus)
            && matches!(
                self.gesture,
                Some(
                    Gesture::Draw(..)
                        | Gesture::Partial(..)
                        | Gesture::Pan(..)
                        | Gesture::Scale(..)
                        | Gesture::Loop(..)
                        | Gesture::Move(..)
                        | Gesture::Erase(..)
                        | Gesture::Pinch(..)
                )
            )
        {
            self.abort();
            self.update_frame();
        }
    }
    pub fn down(&mut self, id: i32, c: Contact) {
        if !c.stylus
            && self.frame.is_some_and(|f| f.canvas.contains(c.p))
            && self
                .near
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(220))
        {
            return;
        }

        let active_pen = self.contacts.values().any(|t| t.stylus);
        self.contacts.insert(id, c);
        if active_pen {
            return;
        }
        if c.stylus {
            self.abort();
            self.update_frame();
        } else if self.contacts.len() > 1 {
            if self.contacts.len() == 2
                && self
                    .frame
                    .is_some_and(|f| self.contacts.values().all(|t| f.canvas.contains(t.p)))
            {
                self.turn = 0;
                let (center, d) = self.pair();
                self.gesture = Some(Gesture::Pinch(self.view, center, d));
            } else {
                self.abort();
            }
            return;
        }
        let action = self.action_at(c.p);
        if let Some(Act::Slide(field)) = action
            && let Some(&(r, _)) = self.hits.iter().find(|(_, a)| *a == Act::Slide(field))
        {
            self.gesture = Some(Gesture::Slide(id, field, r));
            self.motion(id, c);
            return;
        }
        let Some(f) = self
            .frame
            .filter(|f| action.is_none() && f.canvas.contains(c.p))
        else {
            self.gesture = Some(Gesture::Tap(id, c.p, self.scroll, action));
            return;
        };
        if !c.stylus && self.lib.pen_only {
            self.turn = 0;
            self.gesture = Some(Gesture::Pan(id, self.view, c.p));
            return;
        }
        if !c.rubber
            && self.tool == Tool::Lasso
            && let Some(r) = self.selection_bounds()
            && f.screen(r.max).distance(c.p) < 16.
            && r.size().length() * f.scale > 7.
        {
            self.gesture = Some(Gesture::Scale(id, f.page(c.p), 1.));
            return;
        }
        if !f.sheet.contains(c.p) {
            return;
        }
        let p = f.page(c.p);
        let tool = if c.rubber { Tool::Eraser } else { self.tool };
        self.gesture = Some(match tool {
            Tool::Pen | Tool::Marker => {
                let k = self.style_index();
                let layer = self.lib.page().active;
                let tape = layer == TAPE;
                let width = if tape {
                    self.widths[1].max(6.)
                } else {
                    self.widths[k]
                };
                Gesture::Draw(
                    id,
                    Ink {
                        layer,
                        bounds: Default::default(),
                        marker: k == 1 && !tape,
                        color: if tape { RGB | 0x489c91 } else { self.colors[k] },
                        width,
                        points: vec![Point {
                            x: p.x,
                            y: p.y,
                            force: if tape || self.nib == 1 {
                                1.
                            } else {
                                pressure(c, self.pen.pressure)
                            },
                        }],
                    },
                )
            }
            Tool::Eraser if self.partial => {
                Gesture::Partial(id, p, self.lib.page().strokes.clone(), false)
            }
            Tool::Eraser => Gesture::Erase(id, p, BTreeSet::new()),
            Tool::Lasso => {
                if self
                    .selection_bounds()
                    .is_some_and(|r| r.expand(10. / f.scale).contains(p))
                {
                    Gesture::Move(id, p, Vec2::ZERO)
                } else {
                    self.selected.clear();
                    Gesture::Loop(id, vec![p])
                }
            }
        });
        if tool == Tool::Eraser {
            self.motion(id, c)
        }
    }
    pub fn motion(&mut self, id: i32, c: Contact) {
        if !self.contacts.contains_key(&id) {
            return;
        }
        self.contacts.insert(id, c);
        if let Some(Gesture::Pinch(start, anchor, dist)) = self.gesture {
            if self.contacts.len() != 2 {
                return;
            }
            let (center, d) = self.pair();
            if let Some(f) = self.frame {
                let max = if self.lib.page().paper.size >= 4 {
                    64.
                } else {
                    8.
                };
                let zoom = (start.zoom * d / dist).clamp(0.4, max);
                self.view = View {
                    zoom,
                    pan: center
                        - f.canvas.center()
                        - (anchor - f.canvas.center() - start.pan) * (zoom / start.zoom),
                };
                self.navigate((zoom / start.zoom - 1.).abs() < 0.08);
            }
            return;
        }
        if self.gesture.as_ref().and_then(Gesture::owner) != Some(id) {
            return;
        }
        if let Some(Gesture::Slide(_, field, r)) = self.gesture {
            self.slide(field, (c.p.x - r.left() - 10.) / (r.width() - 20.).max(1.));
            return;
        }
        if let Some(Gesture::Pan(_, view, anchor)) = self.gesture {
            self.view.pan = view.pan + (c.p - anchor);
            self.navigate(true);
            return;
        }
        if let Some(Gesture::Tap(_, start, origin, ref mut act)) = self.gesture {
            if start.distance(c.p) > 9. {
                *act = None;
                self.scroll = (origin + start.y - c.p.y).clamp(0., self.max_scroll);
            }
            return;
        }
        let Some(f) = self.frame else { return };
        let p = f.page(f.sheet.clamp(c.p));
        let radius = self.radius() / f.scale;
        let layer = self.lib.page().active;
        let bounds = self.selection_bounds();
        match &mut self.gesture {
            Some(Gesture::Draw(_, ink)) => {
                let prev = *ink.points.last().unwrap();
                if prev.pos().distance(p) * f.scale >= 0.22 {
                    let mut next = Point {
                        x: p.x,
                        y: p.y,
                        force: if c.stylus && c.force == 0. {
                            prev.force
                        } else {
                            prev.force * 0.35 + pressure(c, self.pen.pressure) * 0.65
                        },
                    };
                    // Filter just the previous sample. Keep the live tip and both endpoints exact.
                    let n = ink.points.len();
                    if ink.layer == TAPE || (ink.marker && self.straight) {
                        next.force = 1.;
                        ink.points.truncate(1);
                        ink.points.push(next);
                        return;
                    }
                    if !ink.marker {
                        match self.nib {
                            1 => next.force = 1.,
                            2 => {
                                let direction = (p - prev.pos()).normalized();
                                let broad = 0.22 + 0.78 * direction.dot(vec2(0.707, -0.707)).abs();
                                next.force = broad * pressure(c, self.pen.pressure);
                                if n == 1 {
                                    ink.points[0].force = next.force;
                                }
                            }
                            _ => {}
                        }
                    }
                    if self.pen.smooth > 0 && n >= 2 && !ink.marker {
                        let a = ink.points[n - 2].pos();
                        let b = prev.pos();
                        let ab = b - a;
                        let bc = p - b;
                        if ab.dot(bc) > 0. {
                            let t = ab.length() / (ab.length() + bc.length());
                            let delta = a.lerp(p, t) - b;
                            let max = if self.pen.smooth == 1 { 0.12 } else { 0.32 };
                            let gain: f32 = if self.pen.smooth == 1 { 0.32 } else { 0.68 };
                            let pos = b + delta * gain.min(max / delta.length().max(0.0001));
                            ink.points[n - 1].x = pos.x;
                            ink.points[n - 1].y = pos.y;
                        }
                    }
                    ink.points.push(next);
                }
            }
            Some(Gesture::Partial(_, last, strokes, changed)) => {
                *changed |= geometry::erase_layer(strokes, *last, p, radius, layer);
                *last = p;
            }
            Some(Gesture::Scale(_, start, scale)) => {
                if let Some(r) = bounds {
                    let size = r.size();
                    let limit = self.lib.page().paper.dims() - r.min.to_vec2();
                    let max = (limit.x / size.x.max(0.001))
                        .min(limit.y / size.y.max(0.001))
                        .max(1.);
                    *scale =
                        (1. + (p - *start).dot(size) / size.length_sq().max(0.001)).clamp(0.1, max);
                }
            }
            Some(Gesture::Erase(_, last, hidden)) => {
                for (i, s) in self.lib.page().strokes.iter().enumerate() {
                    if s.layer == layer && !hidden.contains(&i) && s.intersects(*last, p, radius) {
                        hidden.insert(i);
                    }
                }
                *last = p;
            }
            Some(Gesture::Loop(_, path)) => {
                if path.last().unwrap().distance(p) * f.scale > 1. {
                    path.push(p);
                }
            }
            Some(Gesture::Move(_, start, offset)) => {
                if let Some(r) = bounds {
                    let max = self.lib.page().paper.dims() - r.max.to_vec2();
                    *offset = (p - *start).clamp(-r.min.to_vec2(), max.max(Vec2::ZERO));
                }
            }
            _ => {}
        }
    }
    fn navigate(&mut self, allow: bool) {
        let target = self.view.pan;
        self.update_frame();
        let overflow = target.y - self.view.pan.y;
        self.turn = if !allow {
            0
        } else if overflow < -52. {
            1
        } else if overflow > 52. {
            -1
        } else {
            0
        };
    }
    fn finish_pan(&mut self) {
        if self.voice.is_some() {
            self.turn = 0;
            return;
        }
        let i = self.lib.book().index;
        match std::mem::take(&mut self.turn) {
            1 if i + 1 < self.lib.book().pages.len() => self.go(i + 1),
            1 if !self.lib.page().strokes.is_empty() => self.apply(Act::Add),
            -1 if i > 0 => self.go(i - 1),
            _ => {}
        }
    }
    pub fn selection_bounds(&self) -> Option<Rect> {
        let mut bounds = Rect::NOTHING;
        for &i in &self.selected {
            for p in &self.lib.page().strokes[i].points {
                bounds.extend_with(p.pos())
            }
        }
        bounds
            .is_positive()
            .then_some(bounds)
            .or_else(|| (!self.selected.is_empty()).then_some(bounds))
    }
    pub fn up(&mut self, id: i32, c: Contact, canceled: bool) {
        if !canceled {
            self.motion(id, c);
        }
        self.contacts.remove(&id);
        if let Some(Gesture::Pinch(..)) = self.gesture {
            if canceled {
                self.abort();
            } else {
                self.gesture = None;
                self.finish_pan();
            }
            return;
        }
        if self.gesture.as_ref().and_then(Gesture::owner) != Some(id) {
            return;
        }
        if canceled {
            self.abort();
            return;
        }
        match self.gesture.take().unwrap() {
            Gesture::Tap(_, _, _, Some(a)) if self.action_at(c.p) == Some(a) => self.apply(a),
            Gesture::Pan(..) => self.finish_pan(),
            Gesture::Draw(_, mut ink) => {
                let paper = self.lib.page().paper;
                if self.shapes && ink.layer != TAPE {
                    geometry::recognize(&mut ink, paper.dims());
                }
                let last = self.lib.book().index + 1 == self.lib.book().pages.len();
                let at_end = last
                    && paper.size < 4
                    && ink.layer != TAPE
                    && ink.points.iter().any(|p| p.y >= paper.area().bottom() - 5.);
                self.change();
                self.lib.edit_page().strokes.push(Arc::new(ink));
                if at_end {
                    self.lib.edit_book().pages.push(Page::new(paper));
                }
            }
            Gesture::Partial(_, _, strokes, true) => {
                self.selected.clear();
                self.change();
                self.lib.edit_page().strokes = strokes;
            }
            Gesture::Scale(_, _, scale) if scale != 1. => {
                if let Some(bounds) = self.selection_bounds() {
                    self.change();
                    let page = self.lib.edit_page();
                    for &i in &self.selected {
                        page.strokes[i] = Arc::new(geometry::transform(
                            &page.strokes[i],
                            bounds.min,
                            scale,
                            Vec2::ZERO,
                        ));
                    }
                }
            }
            Gesture::Erase(_, _, hidden) if !hidden.is_empty() => {
                self.selected.clear();
                self.change();
                let page = self.lib.edit_page();
                for i in hidden.into_iter().rev() {
                    page.strokes.remove(i);
                }
            }
            Gesture::Loop(_, ref path) if path.len() < 3 => {
                let p = path[0];
                let radius = 8. / self.frame.unwrap().scale;
                self.selected = self
                    .lib
                    .page()
                    .strokes
                    .iter()
                    .rposition(|s| s.layer == self.lib.page().active && s.intersects(p, p, radius))
                    .into_iter()
                    .collect();
            }
            Gesture::Loop(_, path) => {
                self.selected = self
                    .lib
                    .page()
                    .strokes
                    .iter()
                    .enumerate()
                    .filter_map(|(i, s)| {
                        if s.layer != self.lib.page().active {
                            return None;
                        }
                        let n = s.points.iter().filter(|p| inside(p.pos(), &path)).count();
                        (n * 2 >= s.points.len()).then_some(i)
                    })
                    .collect();
            }
            Gesture::Move(_, _, delta) if delta != Vec2::ZERO => {
                self.change();
                let page = self.lib.edit_page();
                for &i in &self.selected {
                    for p in &mut Ink::edit(&mut page.strokes[i]).points {
                        p.x += delta.x;
                        p.y += delta.y;
                    }
                }
            }
            _ => {}
        }
    }
    pub fn update_frame(&mut self) {
        let Some(f) = self.frame else { return };
        let size = self.lib.page().paper.dims();
        let canvas = f.canvas;
        let fit = ((canvas.width() - 24.) / size.x)
            .min((canvas.height() - 24.) / size.y)
            .max(0.1);
        if self.view.zoom == 0. {
            self.view.zoom = 1.;
        }
        let scale = fit * self.view.zoom;
        let extent = size * scale;
        let limit =
            ((extent - canvas.size()) * 0.5 + vec2(14., 14.)).max(extent.min(canvas.size()) * 0.18);
        self.view.pan = self.view.pan.clamp(-limit, limit);
        self.frame = Some(Frame {
            canvas,
            sheet: Rect::from_center_size(canvas.center() + self.view.pan, extent),
            scale,
        });
    }
}
