// NativeActivity does not expose onActivityResult. Accept a content URI via
// Android's "Open with" chooser. Only one activity owns the local library.
use super::*;
use crate::sheet::Source;
use android_activity::AndroidAppWaker;
use jni::{
    Env, JavaVM,
    errors::Result as JResult,
    jni_sig as sig, jni_str as j,
    objects::{JObject, JString, JValue as V},
    refs::Global,
};
use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsRawFd, FromRawFd},
    path::Path,
    sync::{Mutex, mpsc},
    time::{SystemTime, UNIX_EPOCH},
};
type Incoming = Result<File, ()>;
type Outcome = Result<Vec<Arc<Page>>, ()>;
static OWNER: Mutex<Option<(mpsc::Sender<Incoming>, AndroidAppWaker)>> = Mutex::new(None);

pub struct Inbox {
    files: mpsc::Receiver<Incoming>,
    results: mpsc::Receiver<Outcome>,
    tx: mpsc::Sender<Outcome>,
    busy: bool,
}
impl Drop for Inbox {
    fn drop(&mut self) {
        *OWNER.lock().unwrap() = None;
    }
}
impl Inbox {
    pub fn new(app: &AndroidApp) -> Option<Self> {
        let file = JavaVM::singleton()
            .and_then(|vm| {
                vm.attach_current_thread(|env| {
                    let ptr = app.activity_as_ptr().cast();
                    // AndroidApp owns this reference throughout the synchronous call.
                    let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&ptr)? };
                    incoming(env, &activity)
                })
            })
            .unwrap_or_else(|_| Some(Err(())));
        let mut owner = OWNER.lock().unwrap();
        if let Some((send, waker)) = &*owner {
            if let Some(file) = file {
                let _ = send.send(file);
                waker.wake();
            }
            return None;
        }
        let (send, files) = mpsc::channel();
        if let Some(file) = file {
            let _ = send.send(file);
        }
        *owner = Some((send, app.create_waker()));
        let (tx, results) = mpsc::channel();
        Some(Self {
            files,
            results,
            tx,
            busy: false,
        })
    }
    pub fn poll(&mut self, app: &AndroidApp, state: &mut App) -> bool {
        if let Ok(res) = self.results.try_recv() {
            self.busy = false;
            if let Ok(pages) = res {
                let i = state.lib.books.len();
                state.cancel();
                state
                    .lib
                    .create(format!("Documento {}", i + 1), Paper::default(), i % 6);
                state.lib.edit_book().pages = pages;
                state.open(i);
                state.notice = Some("PDF importado · Toca el título para cambiarlo".into());
            } else {
                state.notice = Some("No se pudo importar el PDF".into());
            }
            return true;
        }
        if !self.busy
            && let Ok(file) = self.files.try_recv()
        {
            self.busy = true;
            let tx = self.tx.clone();
            let root = state.dir.clone();
            let wake = app.create_waker();
            state.notice = Some("Importando PDF…".into());
            std::thread::spawn(move || {
                let _ = tx.send(file.and_then(|file| convert(file, &root)));
                wake.wake();
            });
            return true;
        }
        false
    }
}
fn incoming(env: &mut Env, activity: &JObject) -> JResult<Option<Incoming>> {
    let intent = env
        .call_method(
            activity,
            j!("getIntent"),
            sig!("()Landroid/content/Intent;"),
            &[],
        )?
        .l()?;
    let uri = env
        .call_method(&intent, j!("getData"), sig!("()Landroid/net/Uri;"), &[])?
        .l()?;
    if uri.is_null() {
        return Ok(None);
    }
    let scheme = env
        .call_method(&uri, j!("getScheme"), sig!("()Ljava/lang/String;"), &[])?
        .l()?;
    if scheme.is_null() || env.cast_local::<JString>(scheme)?.try_to_string(env)? != "content" {
        return Ok(None);
    }
    let resolver = env
        .call_method(
            activity,
            j!("getContentResolver"),
            sig!("()Landroid/content/ContentResolver;"),
            &[],
        )?
        .l()?;
    let mode = env.new_string("r")?;
    let parcel = env
        .call_method(
            &resolver,
            j!("openFileDescriptor"),
            sig!("(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;"),
            &[V::Object(&uri), V::Object(&mode)],
        )?
        .l()?;
    let fd = env
        .call_method(parcel, j!("detachFd"), sig!("()I"), &[])?
        .i()?;
    // detachFd transfers ownership of a descriptor granted by the document provider.
    Ok(Some(if fd < 0 {
        Err(())
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }))
}
fn convert(input: File, root: &Path) -> Outcome {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ())?
        .as_nanos();
    let path = root.join(format!("incoming-{id}"));
    let mut file = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|_| ())?;
    std::fs::remove_file(path).map_err(|_| ())?;
    let limit = 64 * 1024 * 1024;
    if io::copy(&mut input.take(limit + 1), &mut file).map_err(|_| ())? > limit {
        return Err(());
    }
    let mut pages = Vec::new();
    let ok = JavaVM::singleton().and_then(|vm| {
        vm.attach_current_thread(|env| {
            let fd = env
                .call_static_method(
                    j!("android/os/ParcelFileDescriptor"),
                    j!("fromFd"),
                    sig!("(I)Landroid/os/ParcelFileDescriptor;"),
                    &[V::Int(file.as_raw_fd())],
                )?
                .l()?;
            let renderer = env.new_object(
                j!("android/graphics/pdf/PdfRenderer"),
                sig!("(Landroid/os/ParcelFileDescriptor;)V"),
                &[V::Object(&fd)],
            )?;
            let count = env
                .call_method(&renderer, j!("getPageCount"), sig!("()I"), &[])?
                .i()?;
            let mut done = (1..=100).contains(&count);
            if done {
                for index in 0..count {
                    let saved = env.with_local_frame(24, |env| -> JResult<_> {
                        let page = env
                            .call_method(
                                &renderer,
                                j!("openPage"),
                                sig!("(I)Landroid/graphics/pdf/PdfRenderer$Page;"),
                                &[V::Int(index)],
                            )?
                            .l()?;
                        let image = raster(env, &page, id, index as u32);
                        let _ = env.call_method(&page, j!("close"), sig!("()V"), &[]);
                        let (src, bytes) = image?;
                        if src.save(root, &bytes).is_err() {
                            return Ok(false);
                        }
                        let paper = Paper {
                            wide: src.width > src.height,
                            ..Default::default()
                        };
                        pages.push(Arc::new(Page {
                            paper,
                            source: Some(src),
                            ..Default::default()
                        }));
                        Ok(true)
                    })?;
                    if !saved {
                        done = false;
                        break;
                    }
                }
            }
            env.call_method(renderer, j!("close"), sig!("()V"), &[])?;
            Ok(done)
        })
    });
    if matches!(ok, Ok(true)) {
        Ok(pages)
    } else {
        for p in pages {
            let path = p.source.unwrap().path(root);
            let _ = std::fs::remove_file(path.with_extension("thumb"));
            let _ = std::fs::remove_file(path);
        }
        Err(())
    }
}

fn raster(env: &mut Env, page: &JObject, id: u128, index: u32) -> JResult<(Source, Vec<u8>)> {
    let width = env
        .call_method(page, j!("getWidth"), sig!("()I"), &[])?
        .i()?
        .max(1);
    let height = env
        .call_method(page, j!("getHeight"), sig!("()I"), &[])?
        .i()?
        .max(1);
    let scale = 1440. / width.max(height) as f32;
    let w = (width as f32 * scale).round().max(1.) as i32;
    let h = (height as f32 * scale).round().max(1.) as i32;
    let cfg = env
        .get_static_field(
            j!("android/graphics/Bitmap$Config"),
            j!("ARGB_8888"),
            sig!("Landroid/graphics/Bitmap$Config;"),
        )?
        .l()?;
    let bmp = env
        .call_static_method(
            j!("android/graphics/Bitmap"),
            j!("createBitmap"),
            sig!("(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;"),
            &[V::Int(w), V::Int(h), V::Object(&cfg)],
        )?
        .l()?;
    env.call_method(&bmp, j!("eraseColor"), sig!("(I)V"), &[V::Int(-1)])?;
    let null = JObject::null();
    env.call_method(
        page,
        j!("render"),
        sig!("(Landroid/graphics/Bitmap;Landroid/graphics/Rect;Landroid/graphics/Matrix;I)V"),
        &[
            V::Object(&bmp),
            V::Object(&null),
            V::Object(&null),
            V::Int(1),
        ],
    )?;
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    let buf = env.new_int_array((w * 32) as usize)?;
    let mut line = vec![0i32; (w * 32) as usize];
    for y in (0..h).step_by(32) {
        let rows = (h - y).min(32);
        env.call_method(
            &bmp,
            j!("getPixels"),
            sig!("([IIIIIII)V"),
            &[
                V::Object(&buf),
                V::Int(0),
                V::Int(w),
                V::Int(0),
                V::Int(y),
                V::Int(w),
                V::Int(rows),
            ],
        )?;
        let line = &mut line[..(w * rows) as usize];
        buf.get_region(env, 0, line)?;
        for v in line {
            rgb.extend_from_slice(&v.to_be_bytes()[1..]);
        }
    }
    env.call_method(bmp, j!("recycle"), sig!("()V"), &[])?;
    Ok((
        Source {
            id,
            page: index,
            width: w as u32,
            height: h as u32,
        },
        rgb,
    ))
}
