use super::edition::path;
use super::*;
use bincode::Options;

fn refresh(a: &mut App) {
    a.frame = app().frame;
    a.update_frame();
}

#[test]
fn import_previous_format_and_preserve_page_and_audio() {
    let dir = std::env::temp_dir().join(format!("cuaderno-version2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let old = path(&[(2., 2.), (30., 24.)]);
    let paper = Paper {
        spacing: 11,
        margins: [5, 6, 7, 8],
        pattern: 2,
        ..Default::default()
    };
    let page = (paper, vec![(old.marker, old.color, old.width, old.points)]);
    let book = (1usize, "Clase".to_owned(), vec![page], 0usize, 3usize);
    let mut data = b"CUADERNO\x02".to_vec();
    bincode::options()
        .serialize_into(
            &mut data,
            &(
                vec![("Curso".to_owned(), 0usize)],
                vec![RGB + 9],
                vec![book],
                0usize,
                false,
            ),
        )
        .unwrap();
    std::fs::write(dir.join("library"), &data).unwrap();
    let (mut lib, recovered) = store::load(&dir).unwrap();
    assert!(!recovered);
    assert_eq!(lib.book().folder, 1);
    assert_eq!(lib.page().paper, paper);
    assert_eq!(lib.page().strokes[0].points[1].x, 30.);
    assert_eq!(lib.page().strokes[0].layer, 0);
    lib.edit_page().audio = Some(6789);
    lib.edit_page().marked = true;
    lib.edit_book().starred = true;
    {
        let writer = store::Writer::new(dir.clone(), false);
        writer.submit(1, &lib);
    }
    let lib = store::load(&dir).unwrap().0;
    assert!(lib.book().starred && lib.page().marked);
    assert_eq!(lib.page().audio, Some(6789));
    assert_eq!(std::fs::read(dir.join("previous")).unwrap(), data);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn imported_background_and_vector_ink_export_together() {
    let mut a = app();
    let root = std::path::PathBuf::from("target");
    let source = sheet::Source {
        id: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        page: 0,
        width: 2,
        height: 2,
    };
    source
        .save(
            &root,
            &[226, 23, 53, 17, 104, 86, 10, 12, 90, 255, 255, 255],
        )
        .unwrap();
    assert!(source.thumbnail(&root, &ui::context()).is_some());
    std::fs::remove_file(source.path(&root).with_extension("thumb")).unwrap();
    assert!(source.texture(&root, &ui::context()).is_some());
    a.lib.edit_page().source = Some(source);
    a.lib
        .edit_page()
        .strokes
        .push(Arc::new(path(&[(1., 1.), (200., 290.)])));
    let mut doc = pdf::Document::new(a.lib.book(), true, false);
    doc.dir = root.clone();
    let mut data = Vec::new();
    doc.write(&mut data).unwrap();
    let s = String::from_utf8_lossy(&data);
    assert!(s.contains("/AHx /Fl") && s.contains("200.0000 290.0000 l"));
    std::fs::write(root.join("anotado.pdf"), data).unwrap();
    std::fs::remove_file(source.path(&root)).unwrap();
    assert!(doc.write(Vec::new()).is_err());
}

#[test]
fn hidden_layers_and_tape_are_excluded_from_pdf_and_erasing() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Layer(TAPE));
    refresh(&mut a);
    draw(&mut a);
    assert_eq!(a.lib.page().strokes[1].points.len(), 2);
    let mut pdf = Vec::new();
    pdf::Document::new(a.lib.book(), true, true)
        .write(&mut pdf)
        .unwrap();
    assert!(String::from_utf8_lossy(&pdf).contains("0.28235 0.61176"));
    a.apply(Act::Visibility(TAPE));
    assert_eq!(a.lib.page().ordered().count(), 1);
    assert_eq!(a.lib.page().active, 0);
    let mut pdf = Vec::new();
    pdf::Document::new(a.lib.book(), true, true)
        .write(&mut pdf)
        .unwrap();
    assert!(!String::from_utf8_lossy(&pdf).contains("0.28235 0.61176"));
    a.apply(Act::Tool(Tool::Eraser));
    draw(&mut a);
    assert_eq!(a.lib.page().strokes.len(), 1);
    assert_eq!(a.lib.page().strokes[0].layer, TAPE);
    a.apply(Act::Undo);
    assert_eq!(a.lib.page().strokes.len(), 2);
}

#[test]
fn pen_case_and_straight_highlighter() {
    let mut a = app();
    a.apply(Act::Nib(1));
    a.colors[0] = RGB + 10;
    a.widths[0] = 1.2;
    a.apply(Act::SavePreset);
    a.apply(Act::Tool(Tool::Marker));
    a.apply(Act::Straight);
    refresh(&mut a);
    draw(&mut a);
    assert_eq!(a.lib.page().strokes[0].points.len(), 2);
    a.apply(Act::UsePreset(0));
    refresh(&mut a);
    draw(&mut a);
    let ink = &a.lib.page().strokes[1];
    assert!(ink.points.iter().all(|v| v.force == 1.));
    assert_eq!((ink.color, ink.width), (RGB + 10, 1.2));
    a.apply(Act::Grow);
    assert_eq!(a.lib.page().paper.size, 4);
    assert_eq!(a.lib.page().strokes[1].width, 1.2);
    assert!(a.lib.valid());
}

#[test]
fn search_matches_nested_titles_and_pins_survive_undo() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Star(0));
    a.apply(Act::Undo);
    assert!(a.lib.book().starred);
    a.apply(Act::Home);
    a.apply(Act::NewFolder);
    a.title = "Arte".into();
    a.apply(Act::Create);
    a.apply(Act::Folder(1));
    a.apply(Act::New);
    a.title = "Dibujo".into();
    a.apply(Act::Create);
    a.apply(Act::Home);
    a.apply(Act::Folder(0));
    a.apply(Act::Search);
    a.title = "DIBU".into();
    a.keyboard = false;
    render(&mut a, &ui::context(), 360., 660.);
    assert!(a.hits.iter().any(|x| x.1 == Act::Open(1)));
    assert!(!a.hits.iter().any(|x| x.1 == Act::Open(0)));
}
#[test]
fn cached_bounds_follow_copies_and_transformations() {
    let mut s = Arc::new(path(&[(1., 1.), (22., 1.)]));
    let old = s.clone();
    let before = s.bounds();
    for p in &mut Ink::edit(&mut s).points {
        p.x += 90.;
    }
    assert!(!s.bounds().intersects(before));
    assert_eq!(old.bounds(), before);
    let moved = geometry::transform(&old, Pos2::ZERO, 2., vec2(0., 20.));
    assert!(moved.bounds().contains(pos2(44., 22.)));
}
