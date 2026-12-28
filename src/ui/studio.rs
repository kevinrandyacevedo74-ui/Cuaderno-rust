use super::*;
impl App {
    pub(super) fn search_results(&mut self, u: &mut Panel, x: f32, mut y: f32, w: f32) {
        let key = self.title.trim().to_lowercase();
        let mut row = |a: Act, glyph: &str, title: &str| {
            let r = rect(x, y, w, 54.);
            if u.p.clip_rect().intersects(r) {
                fill(&u.p, r.shrink(2.), 10, WHITE);
                center(&u.p, r.left_center() + vec2(26., 0.), glyph, 22., GREEN);
                fit(
                    &u.p,
                    r.left_center() + vec2(50., 0.),
                    w - 62.,
                    title,
                    16.,
                    TEXT,
                );
                u.hit(r, a);
            }
            y += 54.;
        };
        for (i, b) in self
            .lib
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| b.name.to_lowercase().contains(&key))
        {
            row(Act::Open(i), icon::NOTEBOOK, &b.name);
        }
        for (i, f) in self
            .lib
            .folders
            .iter()
            .enumerate()
            .filter(|(_, f)| f.name.to_lowercase().contains(&key))
        {
            row(Act::Folder(i + 1), icon::FOLDER, &f.name);
        }
        self.max_scroll = (y + self.scroll + 12. - u.h).max(0.);
    }
    pub(super) fn shortcuts(&self, u: &mut Panel, mut x: f32, end: f32) {
        for (i, v) in self.lib.presets.iter().enumerate() {
            if x + 45. > end {
                break;
            }
            let r = rect(x, 2., 44., 48.);
            let c = ink_color(v.marker, v.color);
            if self.preset() == *v {
                fill(&u.p, r.shrink(3.), 10, MINT);
            }
            center(
                &u.p,
                r.center() - vec2(0., 3.),
                if v.marker {
                    icon::HIGHLIGHTER
                } else {
                    icon::PEN_NIB
                },
                21.,
                c,
            );
            line(
                &u.p,
                r.center() + vec2(-9., 12.),
                r.center() + vec2(9., 12.),
                (v.width * 1.8).clamp(1., 6.),
                c,
            );
            u.hit(r, Act::UsePreset(i));
            x += 45.;
        }
        for &i in self.lib.recent.iter().filter(|&&i| i != self.lib.current) {
            if x + 96. > end {
                break;
            }
            let width = (end - x).min(154.);
            let r = rect(x, 5., width, 42.);
            fill(&u.p, r.shrink(2.), 10, BG);
            let b = &self.lib.books[i];
            fill(&u.p, rect(x + 11., 16., 5., 20.), 2, COVERS[b.cover]);
            fit(&u.p, pos2(x + 23., 26.), width - 32., &b.name, 14., TEXT);
            u.hit(r, Act::Open(i));
            x += width;
        }
    }
    pub(super) fn studio(&mut self, u: &mut Panel) {
        use Act::*;
        u.head("Estudio", Some((Close, "Listo")));
        u.clip(56., 0.);
        let w = (u.w - 24.).min(520.);
        let x = (u.w - w) / 2.;
        let p = u.p.clone();
        let mut y = 66. - self.scroll;
        let page = self.lib.page();
        u.button(rect(x, y, w / 2., 50.), Focus, "Pantalla completa", false);
        u.button(
            rect(x + w / 2., y, w / 2., 50.),
            Mark,
            if page.marked {
                "Desmarcar"
            } else {
                "Marcar página"
            },
            page.marked,
        );
        y += 53.;
        if page.audio.is_some() {
            u.button(rect(x, y, w * 0.58, 48.), Voice, "Escuchar nota", false);
            u.button(
                rect(x + w * 0.58, y, w * 0.42, 48.),
                RemoveVoice,
                "Desvincular",
                false,
            );
        } else {
            u.button(
                rect(x, y, w, 48.),
                Voice,
                &format!("{}   Grabar nota de voz", icon::MICROPHONE),
                false,
            );
        }
        y += 72.;
        label(&p, pos2(x + 5., y), "Capas", 18., TEXT);
        label(
            &p,
            pos2(x + 5., y + 25.),
            "Solo se edita la capa activa.",
            14.,
            SUB,
        );
        y += 42.;
        for (i, name) in ["Base", "Apuntes", "Esquema", "Cinta de estudio"]
            .iter()
            .enumerate()
        {
            let n = i as u8;
            let r = rect(x, y, w - 54., 49.);
            let on = page.active == n;
            fill(&p, r.shrink(2.), 10, if on { GREEN } else { WHITE });
            let c = if on { WHITE } else { TEXT };
            center(
                &p,
                r.left_center() + vec2(25., 0.),
                if n == TAPE {
                    icon::HIGHLIGHTER
                } else {
                    icon::STACK
                },
                20.,
                c,
            );
            label(&p, r.left_center() + vec2(49., 0.), name, 15., c);
            u.hit(r, Layer(n));
            u.icon(
                rect(x + w - 52., y, 52., 49.),
                Visibility(n),
                if page.visible(n) {
                    icon::EYE
                } else {
                    icon::EYE_SLASH
                },
                false,
            );
            y += 50.;
        }
        label(
            &p,
            pos2(x + 6., y + 14.),
            "Tapa respuestas con la cinta.",
            14.,
            SUB,
        );
        label(
            &p,
            pos2(x + 6., y + 34.),
            "Usa el ojo para verlas u ocultarlas.",
            14.,
            SUB,
        );
        y += 76.;
        label(&p, pos2(x + 6., y), "Estuche", 18., TEXT);
        y += 21.;
        if self.lib.presets.is_empty() {
            label(
                &p,
                pos2(x + 6., y + 13.),
                "Guarda un estilo desde la pluma",
                14.,
                SUB,
            );
            label(
                &p,
                pos2(x + 6., y + 33.),
                "o el resaltador para usarlo aquí.",
                14.,
                SUB,
            );
            y += 52.;
        }
        for (i, v) in self.lib.presets.iter().enumerate() {
            let r = rect(x, y, w - 50., 49.);
            fill(&p, r.shrink(2.), 10, WHITE);
            p.circle_filled(
                r.left_center() + vec2(24., 0.),
                10.,
                ink_color(v.marker, v.color),
            );
            let name = if v.marker {
                "Resaltador"
            } else {
                ["Pluma", "Bolígrafo", "Caligrafía"][v.nib as usize]
            };
            label(
                &p,
                r.left_center() + vec2(48., 0.),
                &format!("{name} · {:.2} mm", v.width).replace('.', ","),
                15.,
                TEXT,
            );
            u.hit(r, UsePreset(i));
            u.icon(
                rect(x + w - 50., y, 50., 49.),
                ForgetPreset(i),
                icon::X,
                false,
            );
            y += 50.;
        }
        y += 12.;
        if page.source.is_none() && page.paper.size < 7 {
            u.button(
                rect(x, y, w, 51.),
                Grow,
                "Ampliar lienzo sin escalar la tinta",
                false,
            );
            y += 61.;
        }
        let book = self.lib.book();
        for (i, _) in book.pages.iter().enumerate().filter(|(_, v)| v.marked) {
            u.button(
                rect(x, y, w, 48.),
                Go(i),
                &format!("{}  Página {}", icon::BOOKMARK, i + 1),
                i == book.index,
            );
            y += 49.;
        }
        if self.lib.recent.len() > 1 {
            label(&p, pos2(x + 6., y + 25.), "Cuadernos recientes", 17., TEXT);
            y += 48.;
            for &i in self.lib.recent.iter().filter(|&&n| n != self.lib.current) {
                let r = rect(x, y, w, 50.);
                fill(&p, r.shrink(2.), 9, WHITE);
                fit(
                    &p,
                    r.left_center() + vec2(15., 0.),
                    w - 26.,
                    &self.lib.books[i].name,
                    15.,
                    TEXT,
                );
                u.hit(r, Open(i));
                y += 51.;
            }
        }
        self.max_scroll = (y + self.scroll + 16. - u.h).max(0.);
    }
}
