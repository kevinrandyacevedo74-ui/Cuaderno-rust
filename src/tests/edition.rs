use super::*;
use egui::{pos2,vec2};

#[test]
fn folders_and_book_moves_survive_a_restart() {
    let mut a=app();
    draw(&mut a);
    a.apply(Act::Home);
    for (i,name) in ["Clase","Álgebra"].iter().enumerate() {
        a.apply(Act::NewFolder);
        a.title=name.to_string();
        a.apply(Act::Create);
        a.apply(Act::Folder(i+1));
    }
    assert_eq!(a.lib.folders[1].parent,1);
    a.apply(Act::Folder(0));
    a.apply(Act::MoveBook(0));
    a.apply(Act::Folder(1));
    a.apply(Act::Folder(2));
    a.apply(Act::Place);
    let dir=std::env::temp_dir().join(format!("cuaderno-folder-{}",std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    {
        let writer=store::Writer::new(dir.clone(),false);
        writer.submit(a.rev,&a.lib);
    }
    let (lib,recovered)=store::load(&dir).unwrap();
    assert!(!recovered);
    assert_eq!(lib.book().folder,2);
    assert_eq!(lib.page().strokes.len(),1);
    assert_eq!(lib.folders[1].name,"Álgebra");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn navigation_depends_on_pen_mode() {
    let mut a=app();
    a.apply(Act::PenOnly);
    a.down(1,contact(130.,110.,false));
    a.up(1,contact(142.,125.,false),false);
    assert!(a.view.pan.y>10.);
    assert!(a.lib.page().strokes.is_empty());
    a.apply(Act::PenOnly);
    a.down(1,contact(100.,120.,false));
    a.down(2,contact(180.,120.,false));
    a.motion(1,contact(100.,100.,false));
    a.up(2,contact(180.,100.,false),false);
    a.up(1,contact(100.,100.,false),false);
    assert!(a.view.pan.y<0.);
    assert!(a.lib.page().strokes.is_empty());
}

#[test]
fn last_line_adds_one_page_with_same_layout() {
    let mut a=app();
    a.lib.edit_page().paper.margins=[10,12,14,18];
    a.lib.edit_page().paper.spacing=9;
    let p=a.frame.unwrap().screen(pos2(70.,278.));
    let tip=contact(p.x,p.y,true);
    for _ in 0..2 {a.down(1,tip);a.up(1,tip,false);}
    assert_eq!(a.lib.book().pages.len(),2);
    assert_eq!(a.lib.book().pages[1].paper,a.lib.page().paper);
    a.apply(Act::Undo);
    a.apply(Act::Undo);
    assert_eq!(a.lib.book().pages.len(),1);
}

fn path(points:&[(f32,f32)])->Ink {
    Ink {marker:false,color:0,width:1.,points:points.iter().map(|&(x,y)|Point{x,y,force:1.}).collect()}
}

#[test]
fn partial_erase_splits_a_sparse_line_without_changing_the_original(){
    let s=Arc::new(path(&[(10.,45.),(175.,45.)]));
    let mut lines=vec![s.clone()];
    assert!(geometry::erase(&mut lines,pos2(90.,25.),pos2(90.,65.),5.));
    assert_eq!(lines.len(),2);
    assert!(lines[0].points.last().unwrap().x<86.);
    assert!(lines[1].points[0].x>94.);
    assert_eq!(s.points[1].x,175.);
}

#[test]
fn figure_mode_fits_four_shapes_and_leaves_scribbles(){
    let circle:Vec<_>=(0..=40).map(|i| {
        let angle=i as f32*std::f32::consts::TAU/40.;
        (75.+40.*angle.cos(),75.+40.*angle.sin())
    }).collect();
    for (points,count) in [
        (vec![(10.,10.),(31.,10.5),(50.,10.)],2),
        (vec![(10.,10.),(70.,11.),(40.,70.),(11.,10.)],4),
        (vec![(10.,10.),(70.,11.),(71.,70.),(10.,70.),(11.,10.)],5),
        (circle,97),
    ]{
        let mut s=path(&points);
        assert!(geometry::recognize(&mut s,vec2(210.,297.)));
        assert_eq!(s.points.len(),count);
    }
    let mut s=path(&[(20.,20.),(20.,65.),(50.,12.),(90.,43.)]);
    assert!(!geometry::recognize(&mut s,vec2(210.,297.)));
}

#[test]
fn copy_to_another_page_resize_and_undo(){
    let mut a=app();
    draw(&mut a);
    a.apply(Act::Tool(Tool::Lasso));
    a.selected=vec![0];
    a.apply(Act::Copy);
    a.apply(Act::Add);
    a.apply(Act::Paste);
    let ctx=ui::context();
    render(&mut a,&ctx,400.,660.);
    let bounds=a.selection_bounds().unwrap();
    let f=a.frame.unwrap();
    let start=f.screen(bounds.max);
    let end=f.screen(bounds.center());
    a.down(1,contact(start.x,start.y,true));
    a.up(1,contact(end.x,end.y,true),false);
    assert!(a.selection_bounds().unwrap().width()<bounds.width()*0.6);
    a.apply(Act::DeleteSelection);
    assert!(a.lib.page().strokes.is_empty());
    a.apply(Act::Undo);
    assert_eq!(a.lib.page().strokes.len(),1);
    assert_eq!(a.lib.book().pages[0].strokes.len(),1);
}
