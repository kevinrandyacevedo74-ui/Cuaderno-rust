use super::*;

impl Panel {
    pub(super) fn slider(&mut self, r: Rect, field: Control, value: f32, marker: bool, tint: C) {
        let (min, max) = field.range(marker);
        let y = r.center().y;
        let start = pos2(r.left() + 10., y);
        let end = pos2(r.right() - 10., y);
        let knob = start.lerp(end, ((value - min) / (max - min)).clamp(0., 1.));
        line(&self.p, start, end, 5., EDGE);
        line(&self.p, start, knob, 5., tint);
        self.p.circle_filled(knob, 10., WHITE);
        self.p.circle_stroke(knob, 9., (2.5, tint));
        self.hit(r, Act::Slide(field));
    }
    pub(super) fn field(&mut self, r: Rect, field: Control, title: &str, val: usize, tint: C) {
        let p = &self.p;
        label(p, r.left_center() + vec2(5., 0.), title, 14., TEXT);
        let unit = if matches!(field, Control::Channel(_)) {
            ""
        } else {
            " mm"
        };
        p.text(
            r.right_center() - vec2(5., 0.),
            Align2::RIGHT_CENTER,
            format!("{val}{unit}"),
            FontId::proportional(14.),
            SUB,
        );
        self.slider(
            rect(r.left() + 90., r.top(), r.width() - 156., r.height()),
            field,
            val as f32,
            false,
            tint,
        );
    }
    pub(super) fn folder_row(&mut self, r: Rect, id: usize, name: &str) {
        fill(
            &self.p,
            r.shrink(3.),
            10,
            if self.pressed == Some(Act::Folder(id)) {
                MINT
            } else {
                WHITE
            },
        );
        center(
            &self.p,
            r.left_center() + vec2(26., 0.),
            icon::FOLDER,
            22.,
            GREEN,
        );
        fit(
            &self.p,
            r.left_center() + vec2(47., 0.),
            r.width() - 57.,
            name,
            15.,
            TEXT,
        );
        self.hit(r, Act::Folder(id));
    }
}

impl App {
    pub(super) fn move_book_ui(&mut self, u: &mut Panel) {
        u.head("Mover cuaderno", None);
        let w = (u.w - 24.).min(520.);
        let x = (u.w - w) * 0.5;
        let dest = self.destination;
        let name = if dest == 0 {
            "Mis cuadernos"
        } else {
            &self.lib.folders[dest - 1].name
        };
        let p = &u.p.clone();
        if dest != 0 {
            u.icon(
                rect(x, 62., 46., 48.),
                Act::Folder(self.lib.folders[dest - 1].parent),
                icon::ARROW_UP,
                false,
            );
        } else {
            center(p, pos2(x + 23., 86.), icon::NOTEBOOK, 22., GREEN);
        }
        fit(p, pos2(x + 51., 86.), w - 58., name, 17., TEXT);
        u.button(rect(x, u.h - 58., w, 50.), Act::Place, "Mover aquí", true);
        u.clip(116., 62.);
        let mut y = 116. - self.scroll;
        for (i, f) in self
            .lib
            .folders
            .iter()
            .enumerate()
            .filter(|(_, f)| f.parent == dest)
        {
            u.folder_row(rect(x, y, w, 54.), i + 1, &f.name);
            y += 54.;
        }
        if y + self.scroll <= 116. {
            center(&u.p, pos2(u.w / 2., y + 18.), "Sin subcarpetas", 14., SUB);
        }
        self.max_scroll = (y + self.scroll + 72. - u.h).max(0.);
    }

    pub(super) fn picker(&mut self, u: &mut Panel) {
        u.head("Color", Some((Act::Custom, "Usar")));
        u.clip(56., 0.);
        let w = (u.w - 24.).min(500.);
        let x = (u.w - w) / 2.;
        let y = 68. - self.scroll;
        let p = u.p.clone();
        let [r, g, b] = self.rgb;
        fill(&p, rect(x + 2., y, w - 4., 64.), 12, C::from_rgb(r, g, b));
        let contrast = if r as u32 * 299 + g as u32 * 587 + b as u32 * 114 > 145000 {
            TEXT
        } else {
            WHITE
        };
        center(
            &p,
            pos2(u.w / 2., y + 32.),
            &format!("#{r:02X}{g:02X}{b:02X}"),
            19.,
            contrast,
        );
        for (i, name) in ["Rojo", "Verde", "Azul"].iter().enumerate() {
            u.field(
                rect(x, y + 76. + i as f32 * 48., w, 46.),
                Control::Channel(i),
                name,
                self.rgb[i] as usize,
                [PENS[2], GREEN, PENS[1]][i],
            );
        }
        label(&p, pos2(x + 6., y + 242.), "Paleta", 15., SUB);
        let marker = self.tool == Tool::Marker;
        for i in 0..12 {
            let cell = rect(
                x + w / 6. * (i % 6) as f32,
                y + 257. + (i / 6) as f32 * 47.,
                w / 6.,
                47.,
            );
            p.circle_filled(cell.center(), 14., ink_color(marker, i));
            if self.colors[self.style_index()] == i {
                p.circle_stroke(cell.center(), 17., (2., TEXT));
            }
            u.hit(cell, Act::Color(i));
        }
        let mut end = 360.;
        if !self.lib.swatches.is_empty() {
            label(&p, pos2(x + 6., y + 378.), "Personalizados", 15., SUB);
            for (i, &code) in self.lib.swatches.iter().enumerate() {
                let cell = rect(x + w / 6. * i as f32, y + 394., w / 6., 48.);
                p.circle_filled(cell.center(), 14., ink_color(marker, code));
                p.circle_stroke(cell.center(), 14., (1., EDGE));
                u.hit(cell, Act::Color(code));
            }
            end = 452.;
        }
        u.button(
            rect(x, y + end, w, 52.),
            Act::Custom,
            "Usar y guardar color",
            true,
        );
        self.max_scroll = (y + self.scroll + end + 72. - u.h).max(0.);
    }
}
