use super::*;
use std::borrow::Cow;

// Keep pressure extrema and the tip. Bound recursion and work per sample by
// subdividing in short runs. The stored ink and PDF always keep every sample.
pub(super) fn samples(ink: &Ink, pixels_per_mm: f32) -> Cow<'_, [Point]> {
    let src = &ink.points;
    if src.len() < 5 {
        return Cow::Borrowed(src);
    }
    let mut out = Vec::with_capacity(src.len() / 3 + 2);
    out.push(src[0]);
    let tolerance = 0.22 / pixels_per_mm.max(0.001);
    let radius = if ink.marker { 0. } else { ink.width * 0.5 };
    for start in (0..src.len() - 1).step_by(48) {
        reduce(
            &src[start..=(start + 48).min(src.len() - 1)],
            radius,
            tolerance * tolerance,
            &mut out,
        );
    }
    Cow::Owned(out)
}
fn reduce(pts: &[Point], radius: f32, tol: f32, out: &mut Vec<Point>) {
    let a = pts[0];
    let b = pts[pts.len() - 1];
    let v = b.pos() - a.pos();
    let inv = 1. / v.length_sq().max(1e-12);
    let mut worst = tol;
    let mut split = 0;
    let mut prev = 0.;
    for (i, p) in pts[1..pts.len() - 1].iter().enumerate() {
        let t = ((p.pos() - a.pos()).dot(v) * inv).clamp(0., 1.);
        let dr = (p.force - (a.force + (b.force - a.force) * t)) * radius;
        let err = (p.pos() - (a.pos() + v * t)).length_sq() + dr * dr;
        if t < prev {
            split = i + 1;
            break;
        }
        if err > worst {
            worst = err;
            split = i + 1;
        }
        prev = t;
    }
    if split == 0 {
        out.push(b);
    } else {
        reduce(&pts[..=split], radius, tol, out);
        reduce(&pts[split..], radius, tol, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_endpoints_pressure_and_corners_at_every_scale() {
        let mut ink = Ink {
            points: (0..200)
                .map(|i| Point {
                    x: i as f32,
                    y: 0.,
                    force: 1.,
                })
                .collect(),
            bounds: Default::default(),
            layer: 0,
            color: 0,
            marker: false,
            width: 4.,
        };
        ink.points[27].force = 0.2;
        ink.points[107].y = 2.;
        for scale in [0.5, 1., 4., 24.] {
            let view = samples(&ink, scale);
            assert!(view.len() < 30);
            assert_eq!(view.first().unwrap().x, 0.);
            assert_eq!(view.last().unwrap().x, 199.);
            assert!(view.iter().any(|p| p.x == 27. && p.force == 0.2));
            assert!(view.iter().any(|p| p.y == 2.));
            assert_eq!(ink.points.len(), 200);
        }
    }
}
