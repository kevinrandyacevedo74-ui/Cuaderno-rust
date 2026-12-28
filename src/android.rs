use super::*;
mod downloads;
mod import;
mod voice;
use android_activity::{
    AndroidApp, InputStatus, MainEvent, PollEvent,
    input::{InputEvent, KeyAction, Keycode, MotionAction, MotionEvent, ToolType},
};
use egui::{pos2, vec2};
use khronos_egl as egl;
use std::{ffi::c_void, time::Duration};

#[link(name = "EGL")]
unsafe extern "C" {}

struct Display {
    api: egl::Instance<egl::Static>,
    display: egl::Display,
    surface: egl::Surface,
    context: egl::Context,
    painter: egui_glow::Painter,
    ui: egui::Context,
}
impl Display {
    fn new(window: *mut c_void) -> Result<Self, String> {
        let api = egl::Instance::new(egl::Static);
        // NativeActivity retains the window until TerminateWindow is acknowledged.
        let display = unsafe { api.get_display(egl::DEFAULT_DISPLAY) }.ok_or("EGL display")?;
        api.initialize(display).map_err(|e| e.to_string())?;
        let config = api
            .choose_first_config(
                display,
                &[
                    egl::SURFACE_TYPE,
                    egl::WINDOW_BIT,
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
            .map_err(|e| e.to_string())?
            .ok_or("OpenGL ES 3")?;
        let context = api
            .create_context(
                display,
                config,
                None,
                &[egl::CONTEXT_CLIENT_VERSION, 3, egl::NONE],
            )
            .map_err(|e| e.to_string())?;
        let surface = unsafe { api.create_window_surface(display, config, window, None) }
            .map_err(|e| e.to_string())?;
        api.make_current(display, Some(surface), Some(surface), Some(context))
            .map_err(|e| e.to_string())?;
        let gl = unsafe {
            glow::Context::from_loader_function(|s| {
                api.get_proc_address(s)
                    .map_or(std::ptr::null(), |f| f as *const c_void)
            })
        };
        let painter =
            egui_glow::Painter::new(Arc::new(gl), "", None, false).map_err(|e| e.to_string())?;
        Ok(Self {
            api,
            display,
            surface,
            context,
            painter,
            ui: ui::context(),
        })
    }
    fn draw(
        &mut self,
        app: &AndroidApp,
        state: &mut App,
        viewport: &mut Viewport,
    ) -> Result<(), egl::Error> {
        let w = self
            .api
            .query_surface(self.display, self.surface, egl::WIDTH)?;
        let h = self
            .api
            .query_surface(self.display, self.surface, egl::HEIGHT)?;
        if w < 1 || h < 1 {
            return Ok(());
        }
        let cr = app.content_rect();
        let (left, top, right, bottom) =
            if cr.right > cr.left && cr.bottom > cr.top && cr.left < w && cr.top < h {
                (
                    cr.left.max(0),
                    cr.top.max(0),
                    cr.right.min(w),
                    cr.bottom.min(h),
                )
            } else {
                (0, 0, w, h)
            };
        let dim = vec2((right - left) as f32, (bottom - top) as f32);
        let density = (app.config().density().unwrap_or(160) as f32 / 160.).clamp(0.75, 5.);
        let scale = density.min(dim.x / 310.).min(dim.y / 215.).max(0.1);
        let offset = vec2(left as f32, top as f32) / scale;
        *viewport = Viewport { scale, offset };
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, dim / scale)),
            ..Default::default()
        };
        raw.viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(scale);
        let out = self
            .ui
            .run(raw, |ctx| state.paint(ctx, dim.x / scale, dim.y / scale));
        let mut meshes = self.ui.tessellate(out.shapes, scale);
        if offset != Vec2::ZERO {
            for item in &mut meshes {
                item.clip_rect = item.clip_rect.translate(offset);
                if let egui::epaint::Primitive::Mesh(mesh) = &mut item.primitive {
                    mesh.translate(offset);
                }
            }
        }
        let size = [w as u32, h as u32];
        self.painter.clear(size, [1., 1., 1., 1.]);
        self.painter
            .paint_and_update_textures(size, scale, &meshes, &out.textures_delta);
        self.api.swap_buffers(self.display, self.surface)
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        self.painter.destroy();
        let _ = self.api.make_current(self.display, None, None, None);
        let _ = self.api.destroy_surface(self.display, self.surface);
        let _ = self.api.destroy_context(self.display, self.context);
        let _ = self.api.terminate(self.display);
    }
}
struct Viewport {
    scale: f32,
    offset: Vec2,
}
impl Viewport {
    fn motion(&self, event: &MotionEvent<'_>, state: &mut App) {
        use MotionAction::*;
        let action = event.action();
        if action == Cancel {
            state.cancel();
            return;
        }
        if action == Down {
            state.cancel();
        }
        for pointer in event.pointers() {
            if action != Move && pointer.pointer_index() != event.pointer_index() {
                continue;
            }
            let id = pointer.pointer_id();
            let tool = pointer.tool_type();
            let point = |x: f32, y: f32| pos2(x / self.scale, y / self.scale) - self.offset;
            let stylus = matches!(tool, ToolType::Stylus | ToolType::Eraser);
            if stylus && matches!(action, HoverEnter | HoverMove | HoverExit) {
                state.proximity(action != HoverExit);
                continue;
            }
            let sample = Contact {
                stylus,
                rubber: tool == ToolType::Eraser || stylus && event.button_state().stylus_primary(),
                p: point(pointer.x(), pointer.y()),
                force: pointer.pressure(),
            };
            if tool == ToolType::Palm {
                if state.contacts.contains_key(&id) {
                    state.up(id, sample, true);
                }
                continue;
            }
            match action {
                Down | PointerDown => state.down(id, sample),
                Move => {
                    for old in pointer.history() {
                        state.motion(
                            id,
                            Contact {
                                p: point(old.x(), old.y()),
                                force: old.pressure(),
                                ..sample
                            },
                        );
                    }
                    state.motion(id, sample);
                }
                Up | PointerUp => state.up(id, sample, event.flags().0 & 0x20 != 0),
                _ => {}
            }
        }
    }
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Warn)
            .with_tag("Cuaderno"),
    );
    let Some(dir) = app.internal_data_path() else {
        log::error!("Sin directorio de datos");
        return;
    };
    let Some(mut inbox) = import::Inbox::new(&app) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    let result = store::load(&dir);
    let blocked = result.is_err();
    let (lib, recovered) = result.unwrap_or_default();
    let mut state = App::with_library(lib);
    state.recovered = recovered;
    state.dir = dir.clone();
    state.damaged = blocked;
    let mut pen = store::load_pen(&dir);
    state.pen = pen;
    let writer = store::Writer::new(dir.clone(), recovered);
    let (sender, results) = std::sync::mpsc::channel();
    let mut viewport = Viewport {
        scale: 1.,
        offset: Vec2::ZERO,
    };
    let mut display: Option<Display> = None;
    let (mut redraw, mut quit, mut submitted, mut active) = (false, false, 0, false);
    let mut reported = 0;
    let mut audio = voice::Voice::default();
    while !quit {
        if !blocked && state.voice.is_none() {
            redraw |= inbox.poll(&app, &mut state);
        }
        let pending = submitted > reported || state.exporting;
        let timeout = if redraw && active {
            Some(Duration::ZERO)
        } else if pending {
            Some(Duration::from_millis(90))
        } else if state.voice == Some(false) {
            Some(Duration::from_millis(400))
        } else {
            None
        };
        app.poll_events(timeout, |event| {
            let PollEvent::Main(event) = event else {
                return;
            };
            match event {
                MainEvent::InitWindow { .. } => {
                    active = true;
                    redraw = true;
                }
                MainEvent::TerminateWindow { .. } => {
                    state.previews.clear();
                    state.source_texture = None;
                    if state.voice.is_some() {
                        state.toggle_voice = true;
                    }
                    state.cancel();
                    display = None;
                    active = false;
                }
                MainEvent::WindowResized { .. }
                | MainEvent::ConfigChanged { .. }
                | MainEvent::ContentRectChanged { .. } => {
                    state.cancel();
                    redraw = true;
                }
                MainEvent::RedrawNeeded { .. }
                | MainEvent::GainedFocus
                | MainEvent::Resume { .. } => redraw = true,
                MainEvent::LostFocus | MainEvent::Pause => {
                    if state.voice.is_some() {
                        state.toggle_voice = true;
                    }
                    state.cancel();
                    redraw = true;
                }
                MainEvent::Destroy => quit = true,
                MainEvent::InputAvailable => {
                    if let Ok(mut events) = app.input_events_iter() {
                        while events.next(|ev| {
                            match ev {
                                InputEvent::MotionEvent(ev) => {
                                    if !blocked {
                                        let hover = matches!(
                                            ev.action(),
                                            MotionAction::HoverMove
                                                | MotionAction::HoverEnter
                                                | MotionAction::HoverExit
                                        );
                                        let drawing = state.gesture.is_some();
                                        viewport.motion(ev, &mut state);
                                        redraw |= !hover || (drawing && state.gesture.is_none());
                                    }
                                }
                                InputEvent::KeyEvent(k)
                                    if k.key_code() == Keycode::Back
                                        && (state.screen != Screen::Library
                                            || state.folder != 0) =>
                                {
                                    if k.action() == KeyAction::Up {
                                        state.back();
                                        redraw = true;
                                    }
                                }
                                _ => return InputStatus::Unhandled,
                            }
                            InputStatus::Handled
                        }) {}
                    }
                }
                _ => {}
            }
        });
        if quit && state.voice.is_some() {
            state.toggle_voice = true;
        }
        if state.toggle_voice || state.voice == Some(false) {
            redraw |= audio.update(&app, &mut state);
        }
        if pen != state.pen {
            pen = state.pen;
            if let Err(e) = store::save_pen(&dir, pen) {
                log::warn!("Preferencias: {e}");
            }
        }
        if let Some(job) = state.export.take() {
            let android = app.clone();
            let sender = sender.clone();
            std::thread::spawn(move || {
                let _ = sender.send(downloads::export(&android, job));
            });
        }
        if let Ok(result) = results.try_recv() {
            state.exporting = false;
            state.result = Some(result);
            redraw = true;
        }
        if state.rev != submitted && !blocked {
            writer.submit(state.rev, &state.lib);
            submitted = state.rev;
        }
        for (rev, ok) in writer.results.try_iter() {
            reported = rev;
            if ok {
                state.saved = rev;
            }
            if rev == state.rev {
                state.failed = !ok;
                redraw = true;
            }
        }
        if active && redraw && !quit {
            redraw = false;
            if display.is_none()
                && let Some(window) = app.native_window()
            {
                match Display::new(window.ptr().as_ptr().cast()) {
                    Ok(d) => display = Some(d),
                    Err(e) => log::error!("Pantalla: {e}"),
                }
            }
            if let Some(d) = display.as_mut()
                && let Err(e) = d.draw(&app, &mut state, &mut viewport)
            {
                log::error!("Redibujar: {e}");
                display = None;
                state.previews.clear();
                state.source_texture = None;
            }
        }
    }
}
