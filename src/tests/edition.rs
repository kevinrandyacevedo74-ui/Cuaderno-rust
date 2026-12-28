use super::*;
use egui::{pos2, vec2};

#[test]
fn folders_and_book_moves_survive_a_restart() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Home);
    for (i, name) in ["Clase", "Álgebra"].iter().enumerate() {
        a.apply(Act::NewFolder);
        a.title = name.to_string();
        a.apply(Act::Create);
        a.apply(Act::Folder(i + 1));
    }
    assert_eq!(a.lib.folders[1].parent, 1);
    a.apply(Act::Folder(0));
    a.apply(Act::MoveBook(0));
    a.apply(Act::Folder(1));
    a.apply(Act::Folder(2));
    a.apply(Act::Place);
    let dir = std::env::temp_dir().join(format!("cuaderno-folder-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    {
        let writer = store::Writer::new(dir.clone(), false);
        writer.submit(a.rev, &a.lib);
    }
    let (lib, recovered) = store::load(&dir).unwrap();
    assert!(!recovered);
    assert_eq!(lib.book().folder, 2);
    assert_eq!(lib.page().strokes.len(), 1);
    assert_eq!(lib.folders[1].name, "Álgebra");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn navigation_depends_on_pen_mode() {
    let mut a = app();
    a.apply(Act::PenOnly);
    a.down(1, contact(130., 110., false));
    a.up(1, contact(142., 125., false), false);
    assert!(a.view.pan.y > 10.);
    assert!(a.lib.page().strokes.is_empty());
    a.apply(Act::PenOnly);
    a.down(1, contact(100., 120., false));
    a.down(2, contact(180., 120., false));
    a.motion(1, contact(100., 100., false));
    a.up(2, contact(180., 100., false), false);
    a.up(1, contact(100., 100., false), false);
    assert!(a.view.pan.y < 0.);
    assert!(a.lib.page().strokes.is_empty());
}

#[test]
fn last_line_adds_one_page_with_same_layout() {
    let mut a = app();
    a.lib.edit_page().paper.margins = [10, 12, 14, 18];
    a.lib.edit_page().paper.spacing = 9;
    let p = a.frame.unwrap().screen(pos2(70., 278.));
    let tip = contact(p.x, p.y, true);
    for _ in 0..2 {
        a.down(1, tip);
        a.up(1, tip, false);
    }
    assert_eq!(a.lib.book().pages.len(), 2);
    assert_eq!(a.lib.book().pages[1].paper, a.lib.page().paper);
    a.apply(Act::Undo);
    a.apply(Act::Undo);
    assert_eq!(a.lib.book().pages.len(), 1);
}

pub(super) fn path(points: &[(f32, f32)]) -> Ink {
    Ink {
        layer: 0,
        bounds: Default::default(),
        marker: false,
        color: 0,
        width: 1.,
        points: points
            .iter()
            .map(|&(x, y)| Point { x, y, force: 1. })
            .collect(),
    }
}

#[test]
fn partial_erase_splits_a_sparse_line_without_changing_the_original() {
    let s = Arc::new(path(&[(10., 45.), (175., 45.)]));
    let mut lines = vec![s.clone()];
    assert!(geometry::erase(
        &mut lines,
        pos2(90., 25.),
        pos2(90., 65.),
        5.
    ));
    assert_eq!(lines.len(), 2);
    assert!(lines[0].points.last().unwrap().x < 86.);
    assert!(lines[1].points[0].x > 94.);
    assert_eq!(s.points[1].x, 175.);
}

#[test]
fn figure_mode_fits_four_shapes_and_leaves_scribbles() {
    let circle: Vec<_> = (0..=40)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 40.;
            (75. + 40. * angle.cos(), 75. + 40. * angle.sin())
        })
        .collect();
    for (points, count) in [
        (vec![(10., 10.), (31., 10.5), (50., 10.)], 2),
        (vec![(10., 10.), (70., 11.), (40., 70.), (11., 10.)], 4),
        (
            vec![(10., 10.), (70., 11.), (71., 70.), (10., 70.), (11., 10.)],
            5,
        ),
        (circle, 97),
    ] {
        let mut s = path(&points);
        assert!(geometry::recognize(&mut s, vec2(210., 297.)));
        assert_eq!(s.points.len(), count);
    }
    let mut s = path(&[(20., 20.), (20., 65.), (50., 12.), (90., 43.)]);
    assert!(!geometry::recognize(&mut s, vec2(210., 297.)));
}

#[test]
fn copy_to_another_page_resize_and_undo() {
    let mut a = app();
    draw(&mut a);
    a.apply(Act::Tool(Tool::Lasso));
    a.selected = vec![0];
    a.apply(Act::Copy);
    a.apply(Act::Add);
    a.apply(Act::Paste);
    let ctx = ui::context();
    render(&mut a, &ctx, 400., 660.);
    let bounds = a.selection_bounds().unwrap();
    let f = a.frame.unwrap();
    let start = f.screen(bounds.max);
    let end = f.screen(bounds.center());
    a.down(1, contact(start.x, start.y, true));
    a.up(1, contact(end.x, end.y, true), false);
    assert!(a.selection_bounds().unwrap().width() < bounds.width() * 0.6);
    a.apply(Act::DeleteSelection);
    assert!(a.lib.page().strokes.is_empty());
    a.apply(Act::Undo);
    assert_eq!(a.lib.page().strokes.len(), 1);
    assert_eq!(a.lib.book().pages[0].strokes.len(), 1);
}

#[test]
fn opens_original_books_with_default_margins() {
    use bincode::Options;
    let dir = std::env::temp_dir().join(format!("cuaderno-migrate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stroke = path(&[(20., 30.), (44., 56.)]);
    let page = (
        (2usize, 1usize, true),
        vec![(stroke.marker, stroke.color, stroke.width, stroke.points)],
    );
    let book = ("Física".to_owned(), vec![page], 0usize, 4usize);
    let mut data = b"CUADERNO\x01".to_vec();
    bincode::options()
        .serialize_into(&mut data, &(vec![book], 0usize, true))
        .unwrap();
    std::fs::write(dir.join("library"), &data).unwrap();
    let (lib, recovered) = store::load(&dir).unwrap();
    assert!(!recovered && lib.pen_only);
    assert_eq!(lib.book().name, "Física");
    assert_eq!(lib.book().folder, 0);
    assert_eq!(lib.page().paper.margins, [0; 4]);
    assert_eq!(lib.page().paper.step(), 8);
    assert_eq!(lib.page().strokes[0].points[1].x, 44.);
    {
        let writer = store::Writer::new(dir.clone(), false);
        writer.submit(1, &lib);
    }
    assert_eq!(std::fs::read(dir.join("previous")).unwrap(), data);
    assert_eq!(store::load(&dir).unwrap().0.book().cover, 4);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn partial_erase_cancellation_and_undo() {
    let mut a = app();
    a.lib
        .edit_page()
        .strokes
        .push(Arc::new(path(&[(20., 50.), (150., 50.)])));
    a.apply(Act::Tool(Tool::Eraser));
    a.partial = true;
    let point = a.frame.unwrap().screen(pos2(70., 50.));
    let tip = contact(point.x, point.y, true);
    for canceled in [true, false] {
        a.down(1, tip);
        a.up(1, tip, canceled);
        assert_eq!(a.lib.page().strokes.len(), if canceled { 1 } else { 2 });
    }
    a.apply(Act::Undo);
    assert_eq!(a.lib.page().strokes[0].points[1].x, 150.);
}

#[test]
fn slider_color_and_pdf_share_ink_and_margins() {
    let mut a = app();
    let ctx = ui::context();
    a.apply(Act::Style);
    render(&mut a, &ctx, 360., 620.);
    let bar = a
        .hits
        .iter()
        .find(|(_, act)| *act == Act::Slide(Control::Width))
        .unwrap()
        .0;
    let p = bar.center();
    a.down(1, contact(p.x, p.y, false));
    a.up(1, contact(bar.right(), p.y, false), false);
    assert_eq!(a.widths[0], 5.);
    a.apply(Act::Colors);
    a.rgb = [255, 0, 0];
    a.apply(Act::Custom);
    a.lib.edit_page().paper = Paper {
        margins: [10, 20, 30, 40],
        pattern: 1,
        spacing: 9,
        ..Default::default()
    };
    render(&mut a, &ctx, 360., 620.);
    draw(&mut a);
    assert_eq!(a.lib.page().strokes[0].color, RGB + 0xff0000);
    assert_eq!(a.lib.swatches[0], RGB + 0xff0000);
    assert!(a.lib.valid());
    let mut pdf = Vec::new();
    pdf::Document::new(a.lib.book(), false, true)
        .write(&mut pdf)
        .unwrap();
    let s = String::from_utf8_lossy(&pdf);
    assert!(s.contains("10 20 170 237 re S"));
    assert!(s.contains("10 29 m 180 29 l S"));
    assert!(s.contains("1.00000 0.00000 0.00000 RG"));
}

#[test]
fn pan_turns_once_and_does_not_keep_adding_empty_pages() {
    for pen_only in [true, false] {
        let mut a = app();
        draw(&mut a);
        if pen_only {
            a.apply(Act::PenOnly);
        }
        let frame = a.frame;
        let swipe = |a: &mut App, from: f32, to: f32, canceled: bool| {
            a.frame = frame;
            a.update_frame();
            a.down(1, contact(90., from, false));
            if !pen_only {
                a.down(2, contact(210., from, false));
                a.motion(2, contact(210., to, false));
            }
            a.up(1, contact(90., to, false), canceled);
            if !pen_only {
                a.up(2, contact(210., to, false), canceled);
            }
        };
        swipe(&mut a, 300., 60., true);
        assert_eq!(a.lib.book().pages.len(), 1);
        swipe(&mut a, 300., 60., false);
        assert_eq!(a.lib.book().index, 1);
        swipe(&mut a, 300., 60., false);
        assert_eq!(a.lib.book().pages.len(), 2);
        swipe(&mut a, 60., 300., false);
        assert_eq!(a.lib.book().index, 0);
        assert_eq!(a.lib.page().strokes.len(), 1);
    }
}
