// Only the worker serializes and synchronizes files. The render thread hands
// over a copy-on-write snapshot and may replace a queued revision.
use crate::model::Library;
use bincode::Options;
use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread,
};
const MAGIC: &[u8; 9] = b"CUADERNO\x03";
fn read(path: &Path) -> io::Result<Library> {
    let mut input = BufReader::new(File::open(path)?);
    let mut header = [0; 9];
    input.read_exact(&mut header)?;
    let options = bincode::options().with_limit(512 << 20);
    let lib: Library = match &header {
        b"CUADERNO\x01" => options
            .deserialize_from::<_, legacy::Archive>(&mut input)
            .map_err(io::Error::other)?
            .upgrade(),
        b"CUADERNO\x02" => options
            .deserialize_from::<_, legacy::V2>(&mut input)
            .map_err(io::Error::other)?
            .upgrade(),
        MAGIC => options
            .deserialize_from(&mut input)
            .map_err(io::Error::other)?,
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    if !lib.valid() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(lib)
}
pub fn load(dir: &Path) -> io::Result<(Library, bool)> {
    let file = dir.join("library");
    let backup = dir.join("previous");
    if !file.try_exists()? && !backup.try_exists()? {
        return Ok((Library::default(), false));
    }
    match read(&file) {
        Ok(data) => Ok((data, false)),
        Err(_) => read(&backup).map(|data| (data, true)),
    }
}
fn save(dir: &Path, data: &Library, recovered: bool) -> io::Result<()> {
    let tmp = dir.join("pending");
    let dest = dir.join("library");
    let mut out = BufWriter::new(File::create(&tmp)?);
    out.write_all(MAGIC)?;
    bincode::options()
        .with_limit(512 << 20)
        .serialize_into(&mut out, data)
        .map_err(io::Error::other)?;
    out.flush()?;
    out.get_ref().sync_all()?;
    if !recovered && dest.try_exists()? {
        // Keep the existing library in place until the atomic rename.
        let next = dir.join("previous.tmp");
        if next.try_exists()? {
            fs::remove_file(&next)?
        }
        if fs::hard_link(&dest, &next).is_err() {
            fs::copy(&dest, &next)?;
            File::open(&next)?.sync_all()?;
        }
        fs::rename(next, dir.join("previous"))?;
    }
    fs::rename(tmp, dest)?;
    File::open(dir)?.sync_all()
}
pub struct Writer {
    slot: Arc<Mutex<Option<(u64, Library)>>>,
    wake: mpsc::SyncSender<()>,
    pub results: mpsc::Receiver<(u64, bool)>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Writer {
    pub fn new(dir: PathBuf, mut recovered: bool) -> Self {
        let slot: Arc<Mutex<Option<(u64, Library)>>> = Arc::default();
        let pending = slot.clone();
        let (wake, rx) = mpsc::sync_channel(1);
        let (tx, results) = mpsc::channel();
        let worker = thread::spawn(move || {
            while rx.recv().is_ok() {
                // Collapse bursts of strokes, but never postpone an ongoing burst indefinitely.
                // A disconnected channel (activity teardown) bypasses the delay.
                let start = std::time::Instant::now();
                while start.elapsed() < std::time::Duration::from_millis(300)
                    && rx
                        .recv_timeout(std::time::Duration::from_millis(90))
                        .is_ok()
                {}
                let next = pending.lock().unwrap().take();
                if let Some((rev, data)) = next {
                    let res = save(&dir, &data, recovered);
                    if let Err(e) = &res {
                        log::error!("Guardar: {e}")
                    } else {
                        recovered = false;
                    }
                    let _ = tx.send((rev, res.is_ok()));
                }
            }
        });
        Self {
            slot,
            wake,
            results,
            worker: Some(worker),
        }
    }
    pub fn submit(&self, rev: u64, lib: &Library) {
        *self.slot.lock().unwrap() = Some((rev, lib.clone()));
        let _ = self.wake.try_send(());
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        let (dummy, _) = mpsc::sync_channel(1);
        self.wake = dummy;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
pub fn load_pen(dir: &Path) -> crate::Pen {
    match fs::read(dir.join("pen")).as_deref() {
        Ok([smooth @ 0..=2, pressure @ 0..=1]) => crate::Pen {
            smooth: *smooth,
            pressure: *pressure != 0,
        },
        _ => crate::Pen::default(),
    }
}
pub fn save_pen(dir: &Path, pen: crate::Pen) -> io::Result<()> {
    let tmp = dir.join("pen.tmp");
    fs::write(&tmp, [pen.smooth, pen.pressure as u8])?;
    fs::rename(tmp, dir.join("pen"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durable_and_recover() {
        let dir = std::env::temp_dir().join(format!("cuaderno-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut data = Library::default();
        data.create("Álgebra".into(), Default::default(), 1);
        save(&dir, &data, false).unwrap();
        data.edit_book().name = "Diseño".into();
        save(&dir, &data, false).unwrap();
        assert_eq!(load(&dir).unwrap().0.book().name, "Diseño");
        fs::write(dir.join("library"), [0]).unwrap();
        let (prev, recovered) = load(&dir).unwrap();
        assert!(recovered);
        assert_eq!(prev.book().name, "Álgebra");
        fs::remove_dir_all(dir).unwrap();
    }
}

// Preserve the exact field order of the original wire format.
mod legacy {
    use crate::model::*;
    use serde::Deserialize;
    use std::sync::Arc;

    #[derive(Deserialize)]
    pub(super) struct Archive {
        books: Vec<OldBook>,
        current: usize,
        pen_only: bool,
    }
    #[derive(Deserialize)]
    struct OldBook {
        name: String,
        pages: Vec<OldPage>,
        index: usize,
        cover: usize,
    }
    #[derive(Deserialize)]
    struct OldPage {
        paper: (usize, usize, bool),
        strokes: Vec<OldInk>,
    }

    #[derive(Deserialize)]
    struct OldInk {
        marker: bool,
        color: usize,
        width: f32,
        points: Vec<Point>,
    }
    fn upgrade_ink(strokes: Vec<OldInk>) -> Vec<Arc<Ink>> {
        strokes
            .into_iter()
            .map(|s| {
                Arc::new(Ink {
                    marker: s.marker,
                    color: s.color,
                    width: s.width,
                    points: s.points,
                    layer: 0,
                    bounds: Default::default(),
                })
            })
            .collect()
    }
    #[derive(Deserialize)]
    pub(super) struct V2 {
        folders: Vec<Folder>,
        swatches: Vec<usize>,
        books: Vec<V2Book>,
        current: usize,
        pen_only: bool,
    }
    #[derive(Deserialize)]
    struct V2Book {
        folder: usize,
        name: String,
        pages: Vec<(Paper, Vec<OldInk>)>,
        index: usize,
        cover: usize,
    }
    impl V2 {
        pub(super) fn upgrade(self) -> Library {
            Library {
                folders: self.folders,
                swatches: self.swatches,
                current: self.current,
                pen_only: self.pen_only,
                books: self
                    .books
                    .into_iter()
                    .map(|b| Book {
                        folder: b.folder,
                        name: b.name,
                        index: b.index,
                        cover: b.cover,
                        starred: false,
                        pages: b
                            .pages
                            .into_iter()
                            .map(|(paper, strokes)| {
                                Arc::new(Page {
                                    paper,
                                    strokes: upgrade_ink(strokes),
                                    ..Default::default()
                                })
                            })
                            .collect(),
                    })
                    .collect(),
                ..Default::default()
            }
        }
    }
    impl Archive {
        pub(super) fn upgrade(self) -> Library {
            Library {
                current: self.current,
                pen_only: self.pen_only,
                books: self
                    .books
                    .into_iter()
                    .map(|b| Book {
                        name: b.name,
                        index: b.index,
                        cover: b.cover,
                        folder: 0,
                        starred: false,
                        pages: b
                            .pages
                            .into_iter()
                            .map(|p| {
                                Arc::new(Page {
                                    paper: Paper {
                                        size: p.paper.0,
                                        pattern: p.paper.1,
                                        wide: p.paper.2,
                                        ..Default::default()
                                    },
                                    strokes: upgrade_ink(p.strokes),
                                    ..Default::default()
                                })
                            })
                            .collect(),
                    })
                    .collect(),
                ..Default::default()
            }
        }
    }
}
