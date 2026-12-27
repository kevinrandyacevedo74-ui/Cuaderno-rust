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
            },
            i,
        );
    }
    a.show(Screen::Library);
    snapshot(&mut a, "biblioteca", 720, 1360);
    a.open(2);
    a.apply(Act::Add);
    a.saved = a.rev;
    snapshot(&mut a, "editor", 720, 1360);
    a.apply(Act::Paper);
    a.paper.wide = true;
    a.apply(Act::Create);
    a.saved = a.rev;
    snapshot(&mut a, "horizontal", 1420, 640);
    snapshot(&mut a, "tablet", 1600, 1152);
    painter.destroy();
    api.make_current(display, None, None, None).unwrap();
    api.destroy_context(display, glctx).unwrap();
    api.destroy_surface(display, surface).unwrap();
    api.terminate(display).unwrap();
}
