use super::*;
use egui::{pos2, vec2};

fn contact(x: f32, y: f32, stylus: bool) -> Contact {
    Contact {
        p: pos2(x, y),
        stylus,
        rubber: false,
        force: 0.6,
    }
}
fn app() -> App {
    let mut a = App::with_library(Library::default());
    a.apply(Act::Quick);
    let r = Rect::from_min_size(Pos2::ZERO, vec2(300., 375.));
    a.frame = Some(Frame {
        canvas: r,
        sheet: r,
        scale: 1.,
    });
    a.update_frame();
    a
}
fn draw(a: &mut App) {
    a.down(8, contact(110., 120., true));
    a.motion(8, contact(120., 140., true));
    a.up(8, contact(140., 180., true), false);
}
#[test]
fn palm_before_and_after() {
    for palm_first in [false, true] {
        let mut a = app();
        let finger = contact(150., 210., false);
        let pen = contact(125., 110., true);
        if palm_first {
            a.down(12, finger)
        }
        a.down(8, pen);
        if !palm_first {
            a.down(12, finger)
        }
        a.motion(8, contact(135., 130., true));
        a.up(12, finger, true);
        a.up(8, pen, false);
        assert_eq!(a.lib.page().strokes.len(), 1);
        assert_eq!(a.undo.len(), 1);
        assert_eq!(a.lib.page().strokes[0].points.len(), 3);
    }
}
#[test]
fn only_pen_and_touch_mode() {
    let mut a = app();
    let f = contact(100., 100., false);
    a.apply(Act::PenOnly);
    a.down(1, f);
    a.up(1, f, false);
    assert!(a.lib.page().strokes.is_empty());
    a.apply(Act::PenOnly);
    a.down(2, f);
    a.up(2, f, false);
    assert_eq!(a.lib.page().strokes[0].points[0].force, 1.);
}
#[test]
fn pinch_is_not_ink() {
    let mut a = app();
    let f = contact(100., 100., false);
    let g = contact(150., 120., false);
    a.down(1, f);
    a.down(2, g);
    a.motion(2, contact(200., 140., false));
    assert!(a.view.zoom > 1.5);
    a.up(2, g, true);
    a.up(1, f, false);
    assert_eq!(a.view.zoom, 1.);
    assert!(a.lib.page().strokes.is_empty());
}
#[test]
fn eraser_cancel_and_undo() {
    let mut a = app();
    draw(&mut a);
    let mut e = contact(120., 140., true);
    e.rubber = true;
    a.down(4, e);
    a.cancel();
    assert_eq!(a.lib.page().strokes.len(), 1);
    a.down(4, e);
    a.up(4, e, false);
    assert!(a.lib.page().strokes.is_empty());
    assert_eq!(a.tool, Tool::Pen);
    a.apply(Act::Undo);
    assert_eq!(a.lib.page().strokes.len(), 1);
    a.apply(Act::Redo);
    assert!(a.lib.page().strokes.is_empty());
}
#[test]
fn lasso_moves_and_duplicates() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Tool(Tool::Lasso));
    let start = contact(80., 100., true);
    a.down(9, start);
    for (x, y) in [(180., 100.), (180., 200.), (80., 200.)] {
        a.motion(9, contact(x, y, true));
    }
    a.up(9, start, false);
    assert_eq!(a.selected, vec![0]);
    let before = a.lib.page().strokes[0].points[0].x;
    a.down(2, contact(115., 130., true));
    a.up(2, contact(127., 150., true), false);
    assert!(a.lib.page().strokes[0].points[0].x > before);
    a.apply(Act::CopySelection);
    assert_eq!(a.lib.page().strokes.len(), 2);
}
#[test]
fn independent_pages_and_undo() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Duplicate);
    a.lib.edit_page().strokes.clear();
    assert_eq!(a.lib.book().pages[0].strokes.len(), 1);
    a.apply(Act::Reorder(-1));
    assert_eq!(a.lib.book().index, 0);
    a.apply(Act::Confirm);
    assert_eq!(a.lib.book().pages.len(), 1);
    a.apply(Act::Undo);
    assert_eq!(a.lib.book().pages.len(), 2);
    a.apply(Act::New);
    a.title = "Física".into();
    a.apply(Act::Create);
    assert_eq!(a.lib.book().name, "Física");
    assert_eq!(a.lib.books.len(), 2);
}
#[test]
fn all_paper_combinations_keep_ink() {
    for size in 0..3 {
        for pattern in 0..4 {
            for wide in [false, true] {
                let mut a = app();
                draw(&mut a);
                a.apply(Act::Paper);
                a.paper = Paper {
                    size,
                    pattern,
                    wide,
                    ..Default::default()
                };
                a.apply(Act::Create);
                let r = Rect::from_min_size(Pos2::ZERO, a.paper.dims());
                assert!(
                    a.lib.page().strokes[0]
                        .points
                        .iter()
                        .all(|p| r.contains(p.pos()))
                );
                assert!(a.lib.valid());
            }
        }
    }
}
fn render(a: &mut App, ctx: &egui::Context, w: f32, h: f32) -> egui::FullOutput {
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
        ..Default::default()
    };
    ctx.run(raw, |ctx| a.paint(ctx, w, h))
}
#[test]
fn layouts_and_touch_targets() {
    let ctx = ui::context();
    for (w, h) in [
        (320., 510.),
        (360., 570.),
        (570., 300.),
        (800., 345.),
        (800., 1200.),
        (1280., 740.),
    ] {
        let mut a = App::with_library(Library::default());
        for act in [
            Act::New,
            Act::Create,
            Act::Add,
            Act::Pages,
            Act::Go(0),
            Act::Style,
            Act::Close,
            Act::Settings,
            Act::Paper,
            Act::Create,
            Act::Home,
            Act::Open(0),
        ] {
            let out = render(&mut a, &ctx, w, h);
            assert!(!ctx.tessellate(out.shapes, 1.).is_empty());
            let target = a
                .hits
                .iter()
                .find(|(_, v)| *v == act)
                .unwrap_or_else(|| panic!("{act:?} {w}×{h}"))
                .0
                .center();
            let touch = contact(target.x, target.y, false);
            a.down(0, touch);
            a.up(0, touch, false);
        }
        assert_eq!(a.lib.book().pages.len(), 2);
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "Requiere EGL_PLATFORM=surfaceless y Mesa, genera capturas en target/"]
fn capture() {
    use glow::HasContext;
    use khronos_egl as egl;
    #[link(name = "libEGL.so.1", kind = "dylib", modifiers = "+verbatim")]
    unsafe extern "C" {}
    let api = egl::Instance::new(egl::Static);
    let display = unsafe { api.get_display(egl::DEFAULT_DISPLAY) }.unwrap();
    api.initialize(display).unwrap();
    let config = api
        .choose_first_config(
            display,
            &[
                egl::SURFACE_TYPE,
                egl::PBUFFER_BIT,
                egl::RENDERABLE_TYPE,
                egl::OPENGL_ES3_BIT,
                egl::RED_SIZE,
                8,
                egl::GREEN_SIZE,
                8,
                egl::BLUE_SIZE,
                8,
                egl::ALPHA_SIZE,
                8,
                egl::NONE,
            ],
        )
        .unwrap()
        .unwrap();
    let glctx = api
        .create_context(
            display,
            config,
            None,
            &[egl::CONTEXT_CLIENT_VERSION, 3, egl::NONE],
        )
        .unwrap();
    let surface = api
        .create_pbuffer_surface(
            display,
            config,
            &[egl::WIDTH, 1600, egl::HEIGHT, 1600, egl::NONE],
        )
        .unwrap();
    api.make_current(display, Some(surface), Some(surface), Some(glctx))
        .unwrap();
    let gl = Arc::new(unsafe {
        glow::Context::from_loader_function(|s| {
            api.get_proc_address(s)
                .map_or(std::ptr::null(), |f| f as *const std::ffi::c_void)
        })
    });
    let mut painter = egui_glow::Painter::new(gl.clone(), "", None, false).unwrap();
    let ctx = ui::context();
    let mut a = App::with_library(Library::default());
    let mut snapshot = |a: &mut App, name: &str, w: i32, h: i32| {
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(w as f32 / 2., h as f32 / 2.),
            )),
            ..Default::default()
        };
        raw.viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(2.);
        let out = ctx.run(raw, |ctx| a.paint(ctx, w as f32 / 2., h as f32 / 2.));
        let shapes = ctx.tessellate(out.shapes, out.pixels_per_point);
        painter.paint_and_update_textures(
            [w as u32, h as u32],
            out.pixels_per_point,
            &shapes,
            &out.textures_delta,
        );
        let mut buf = vec![0; (w * h * 4) as usize];
        unsafe {
            gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut buf)),
            )
        }
        let mut image = format!("P6\n{w} {h}\n255\n").into_bytes();
        for row in buf.chunks_exact(w as usize * 4).rev() {
            for px in row.chunks_exact(4) {
                image.extend_from_slice(&px[..3]);
            }
        }
        std::fs::write(format!("target/{name}.ppm"), image).unwrap();
    };
    snapshot(&mut a, "inicio", 720, 1360);
    a.apply(Act::New);
    snapshot(&mut a, "nuevo", 720, 1360);
    for (i, title) in ["Biología", "Ideas", "Matemáticas", "Viajes"]
        .iter()
        .enumerate()
    {
        a.lib.create(
            title.to_string(),
            Paper {
                pattern: i,
                size: 0,
                wide: false,
                ..Default::default()
            },
            i,
        );
    }
    a.show(Screen::Library);
    snapshot(&mut a, "biblioteca", 720, 1360);
    a.open(2);
    a.apply(Act::Add);
    a.saved = a.rev;
    trigonometry(a.lib.edit_page());
    snapshot(&mut a, "editor", 720, 1360);
    a.apply(Act::Paper);
    a.paper.wide = true;
    a.apply(Act::Create);
    a.saved = a.rev;
    snapshot(&mut a, "horizontal", 1420, 640);
    a.apply(Act::SavePreset);
    a.apply(Act::Tool(Tool::Marker));
    a.apply(Act::SavePreset);
    a.apply(Act::Tool(Tool::Pen));
    a.lib.recent = vec![2, 0, 1];
    a.saved = a.rev;
    snapshot(&mut a, "tablet", 1600, 1152);
    a.apply(Act::Style);
    snapshot(&mut a, "pluma", 720, 1360);
    a.apply(Act::Export);
    snapshot(&mut a, "exportar", 720, 1360);
    a.apply(Act::Home);
    for name in ["Universidad", "Personal"] {
        a.apply(Act::NewFolder);
        a.title = name.into();
        a.apply(Act::Create);
        a.apply(Act::Folder(0));
    }
    snapshot(&mut a, "carpetas", 720, 1360);
    a.open(2);
    a.apply(Act::Style);
    a.apply(Act::Colors);
    a.rgb = [27, 130, 169];
    snapshot(&mut a, "colores", 720, 1360);
    a.apply(Act::Close);
    a.apply(Act::Close);
    a.apply(Act::Tool(Tool::Eraser));
    a.apply(Act::Tool(Tool::Eraser));
    snapshot(&mut a, "goma", 720, 1360);
    a.apply(Act::Close);
    a.apply(Act::Tool(Tool::Lasso));
    a.selected = vec![0, 1, 2, 3];
    snapshot(&mut a, "seleccion", 720, 1360);
    a.apply(Act::ClearSelection);
    a.apply(Act::Tool(Tool::Pen));
    a.apply(Act::SavePreset);
    a.apply(Act::Tool(Tool::Marker));
    a.apply(Act::SavePreset);
    a.apply(Act::Studio);
    snapshot(&mut a, "estudio", 720, 1360);
    a.apply(Act::Close);
    a.apply(Act::Home);
    a.apply(Act::Search);
    snapshot(&mut a, "buscar", 720, 1360);
    painter.destroy();
    api.make_current(display, None, None, None).unwrap();
    api.destroy_context(display, glctx).unwrap();
    api.destroy_surface(display, surface).unwrap();
    api.terminate(display).unwrap();
}

#[test]
fn transfer_preserves_last_page_and_is_reversible() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::New);
    a.apply(Act::Create);
    a.open(0);
    a.apply(Act::SendTo(1));
    assert_eq!(a.lib.current, 1);
    assert_eq!(a.lib.page().strokes.len(), 1);
    assert_eq!(a.lib.books[0].pages.len(), 1);
    assert!(a.lib.books[0].pages[0].strokes.is_empty());
    a.apply(Act::Undo);
    assert_eq!(a.lib.current, 0);
    assert_eq!(a.lib.page().strokes.len(), 1);
    assert_eq!(a.lib.books[1].pages.len(), 1);
}
#[test]
fn save_queue_drains_on_close_and_reports_io_errors() {
    let dir = std::env::temp_dir().join(format!("cuaderno-worker-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut a = app();
    {
        let writer = store::Writer::new(dir.clone(), false);
        for rev in 1..=30 {
            draw(&mut a);
            writer.submit(rev, &a.lib);
        }
    }
    let (lib, backup) = store::load(&dir).unwrap();
    assert!(!backup);
    assert_eq!(lib.page().strokes.len(), 30);
    let invalid = store::Writer::new(dir.join("library"), false);
    invalid.submit(31, &lib);
    assert_eq!(
        invalid
            .results
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap(),
        (31, false)
    );
    std::fs::remove_dir_all(dir).unwrap();
}
// Synthetic pressure samples for the visual regression test. No pages are
// installed with the app. Coordinates are millimetres on the selected paper.
#[cfg(target_os = "linux")]
fn trigonometry(page: &mut Page) {
    let mut trace = |pairs: &[(f32, f32)], color: usize, width: f32, marker: bool| {
        let points = pairs
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| Point {
                x,
                y,
                force: 1. + 0.08 * (i as f32 * 0.45).sin(),
            })
            .collect();
        page.strokes.push(Arc::new(Ink {
            layer: 0,
            bounds: Default::default(),
            points,
            color,
            width,
            marker,
        }));
    };
    trace(&[(22., 34.), (105., 33.)], 1, 10., true);
    // y = sin(x)
    for line in [
        &[
            (24., 24.),
            (26., 33.),
            (29., 34.),
            (34., 24.),
            (30., 39.),
            (27., 44.),
            (23., 42.),
        ][..],
        &[(40., 28.), (52., 27.)],
        &[(40., 33.), (52., 32.)],
        &[
            (69., 25.),
            (65., 24.),
            (60., 26.),
            (60., 28.),
            (67., 31.),
            (66., 34.),
            (59., 35.),
        ],
        &[(74., 25.), (72., 35.)],
        &[(75., 20.)],
        &[
            (79., 25.),
            (78., 35.),
            (80., 28.),
            (85., 25.),
            (87., 26.),
            (86., 34.),
        ],
        &[(97., 18.), (93., 23.), (91., 30.), (92., 37.), (94., 41.)],
        &[(99., 25.), (108., 35.)],
        &[(108., 24.), (99., 35.)],
        &[
            (114., 18.),
            (116., 24.),
            (116., 32.),
            (114., 37.),
            (110., 42.),
        ],
    ] {
        trace(line, 0, 1.35, false);
    }
    trace(
        &[
            (15., 95.),
            (194., 95.),
            (189., 92.),
            (194., 95.),
            (189., 98.),
        ],
        0,
        0.85,
        false,
    );
    trace(
        &[(25., 137.), (25., 53.), (22., 58.), (25., 53.), (28., 58.)],
        0,
        0.85,
        false,
    );
    for i in 1..5 {
        let x = 25. + 40. * i as f32;
        trace(&[(x, 92.), (x, 98.)], 0, 0.9, false);
    }
    let wave: Vec<_> = (0..=300)
        .map(|i| {
            let v = i as f32 / 300.;
            (
                25. + 160. * v,
                95. - 30. * (v * std::f32::consts::TAU).sin(),
            )
        })
        .collect();
    trace(&wave, 1, 1.4, false);
    for x in [65., 145.] {
        let y = if x == 65. { 65. } else { 125. };
        trace(&[(x, y)], 2, 3.3, false);
        for j in 0..6 {
            let dy = (95. - y) / 6.;
            trace(
                &[(x, y + j as f32 * dy), (x, y + (j as f32 + 0.5) * dy)],
                2,
                0.75,
                false,
            );
        }
    }
    trace(&[(35., 209.), (175., 209.)], 0, 0.8, false);
    trace(&[(105., 155.), (105., 266.)], 0, 0.8, false);
    let circle: Vec<_> = (0..=220)
        .map(|i| {
            let t = i as f32 * std::f32::consts::TAU / 220.;
            (105. + 50. * t.cos(), 209. + 50. * t.sin())
        })
        .collect();
    trace(&circle, 3, 1.2, false);
    trace(&[(105., 209.), (145., 179.)], 1, 1.4, false);
    trace(&[(145., 179.), (145., 209.)], 2, 1.5, false);
    trace(&[(139., 209.), (139., 203.), (145., 203.)], 0, 0.7, false);
    trace(&[(126., 209.), (125., 203.), (122., 197.)], 1, 0.9, false);
    trace(&[(145., 179.)], 1, 3.5, false);
}

#[test]
fn proximity_cancels_touch_and_expires() {
    let mut a = app();
    let finger = contact(120., 120., false);
    a.down(1, finger);
    a.proximity(true);
    a.up(1, finger, false);
    a.down(2, finger);
    a.up(2, finger, false);
    assert!(a.lib.page().strokes.is_empty());
    draw(&mut a);
    a.near = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
    a.down(3, finger);
    a.up(3, finger, false);
    assert_eq!(a.lib.page().strokes.len(), 2);
}

#[test]
fn smoothing_preserves_pen_endpoints_and_corners() {
    let mut deviations = Vec::new();
    for level in 0..=2 {
        let mut a = app();
        a.apply(Act::Smoothing(level));
        let mut trace = |p: [Pos2; 3]| {
            let f = a.frame.unwrap();
            let sample = |i: usize| {
                let screen = f.screen(p[i]);
                contact(screen.x, screen.y, true)
            };
            a.down(1, sample(0));
            a.motion(1, sample(1));
            a.up(1, sample(2), false);
            let points = &a.lib.page().strokes.last().unwrap().points;
            assert!(points[0].pos().distance(p[0]) < 0.001);
            assert!(points[2].pos().distance(p[2]) < 0.001);
            points[1].pos().distance(p[1])
        };
        deviations.push(trace([pos2(50., 70.), pos2(53., 71.), pos2(56., 70.)]));
        assert!(trace([pos2(50., 70.), pos2(53., 70.), pos2(51., 73.)]) < 0.001);
    }
    assert!(deviations[0] < 0.001 && deviations[1] > 0.1 && deviations[2] > deviations[1]);
}

#[test]
fn pressure_toggle_and_preferences_survive_restart() {
    let mut a = app();
    a.apply(Act::Pressure);
    a.apply(Act::Smoothing(2));
    let path = std::env::temp_dir().join(format!("cuaderno-pen-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    store::save_pen(&path, a.pen).unwrap();
    assert!(store::load_pen(&path) == a.pen);
    std::fs::write(path.join("pen"), [255]).unwrap();
    assert!(store::load_pen(&path) == Pen::default());
    std::fs::remove_dir_all(path).unwrap();
    draw(&mut a);
    assert!(a.lib.page().strokes[0].points.iter().all(|p| p.force == 1.));
    a.apply(Act::Pressure);
    let mut pen = contact(110., 120., true);
    pen.force = 0.1;
    a.down(2, pen);
    a.up(2, contact(120., 130., true), false);
    let points = &a.lib.page().strokes[1].points;
    assert!(points[0].force < points[1].force);
}

#[test]
fn export_snapshot_and_page_choice() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Duplicate);
    a.lib.edit_book().name = "../Curso: física".into();
    a.lib.edit_page().paper.pattern = 3;
    a.apply(Act::Export);
    a.apply(Act::Background);
    a.apply(Act::Pdf(false));
    a.apply(Act::Pdf(true));
    let job = a.export.take().unwrap();
    assert!(!job.name.contains('/') && !job.name.contains(':') && job.name.ends_with("p2"));
    assert_eq!(job.pages.len(), 1);
    a.lib.edit_page().strokes.clear();
    assert_eq!(job.pages[0].strokes.len(), 1);
    let mut bytes = Vec::new();
    job.write(&mut bytes).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Count 1") && !text.contains(" re f"));
    assert!(job.write(std::io::Cursor::new([0u8; 40])).is_err());
}

#[cfg(target_os = "linux")]
#[test]
fn export_all_papers_with_cross_references() {
    let mut a = app();
    let book = a.lib.edit_book();
    book.pages.clear();
    for size in 0..3 {
        for wide in [false, true] {
            for pattern in 0..4 {
                let mut page = Page::new(Paper {
                    size,
                    pattern,
                    wide,
                    ..Default::default()
                });
                if size == 0 && !wide {
                    trigonometry(Arc::make_mut(&mut page));
                }
                book.pages.push(page);
            }
        }
    }
    let mut bytes = Vec::new();
    pdf::Document::new(book, true, true)
        .write(&mut bytes)
        .unwrap();
    assert!(bytes.starts_with(b"%PDF-1.4") && bytes.ends_with(b"%%EOF\n"));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Count 24") && text.contains("/HL gs"));
    let offset = text
        .split("startxref\n")
        .nth(1)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let xref = std::str::from_utf8(&bytes[offset..]).unwrap();
    assert!(xref.starts_with("xref\n0 75\n"));
    for (index, line) in xref.lines().skip(3).take(74).enumerate() {
        let pos = line[..10].parse::<usize>().unwrap();
        assert!(bytes[pos..].starts_with(format!("{} 0 obj\n", index + 1).as_bytes()));
    }
    std::fs::create_dir_all("target").unwrap();
    std::fs::write("target/papers.pdf", bytes).unwrap();
}

#[test]
fn export_and_pen_controls_in_short_windows() {
    let ctx = ui::context();
    for (w, h) in [(320., 510.), (570., 300.), (800., 345.), (1280., 740.)] {
        let mut a = app();
        for act in [
            Act::Style,
            Act::Smoothing(2),
            Act::Pressure,
            Act::Close,
            Act::Settings,
            Act::Export,
            Act::Background,
            Act::Pdf(true),
        ] {
            render(&mut a, &ctx, w, h);
            let hit = |app: &App| {
                app.hits
                    .iter()
                    .find(|(r, v)| *v == act && r.height() >= 35.)
                    .map(|(r, _)| r.center())
            };
            if hit(&a).is_none() {
                a.scroll = a.max_scroll;
                render(&mut a, &ctx, w, h);
            }
            let p = hit(&a).unwrap_or_else(|| panic!("{act:?} {w}x{h}"));
            let c = contact(p.x, p.y, false);
            a.down(1, c);
            a.up(1, c, false);
        }
        assert_eq!(a.pen.smooth, 2);
        assert!(!a.pen.pressure);
        assert!(a.exporting && !a.export.as_ref().unwrap().background);
    }
}

mod edition;

#[test]
#[ignore = "synthetic CPU benchmark, run alone in release mode"]
fn ink_benchmark() {
    use std::time::Instant;
    let mut a = app();
    let ctx = ui::context();
    for i in 0..800 {
        let x = 10. + (i % 20) as f32 * 9.5;
        let y = 10. + (i / 20) as f32 * 6.7;
        let path: Vec<_> = (0..80)
            .map(|n| {
                let t = n as f32 / 79.;
                (x + t * 8., y + 1.6 * (t * 7. + i as f32).sin())
            })
            .collect();
        a.lib
            .edit_page()
            .strokes
            .push(Arc::new(edition::path(&path)));
    }
    let mut times = vec![];
    let mut counts = (0, 0);
    for i in 0..65 {
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 1100.))),
            ..Default::default()
        };
        if i == 1 {
            a.down(1, contact(100., 620., true));
        }
        if i > 1 {
            a.motion(1, contact(100. + i as f32, 620., true));
        }
        let start = Instant::now();
        let out = ctx.run(raw, |c| a.paint(c, 800., 1100.));
        let meshes = ctx.tessellate(out.shapes, 1.);
        if i > 4 {
            times.push(start.elapsed().as_micros());
        }
        counts = (0, 0);
        for item in &meshes {
            if let egui::epaint::Primitive::Mesh(m) = &item.primitive {
                counts.0 += m.vertices.len();
                counts.1 += m.indices.len();
            }
        }
        std::hint::black_box(meshes);
    }
    times.sort_unstable();
    let t = Instant::now();
    let mut list = a.lib.page().strokes.clone();
    for i in 0..100 {
        let p = pos2(206., i as f32 * 2.);
        std::hint::black_box(geometry::erase(&mut list, p, p, 1.));
    }
    println!(
        "CPU median={}us p95={}us vertices={} indices={} erase100={}us",
        times[29],
        times[56],
        counts.0,
        counts.1,
        t.elapsed().as_micros()
    );
}

mod studio;
