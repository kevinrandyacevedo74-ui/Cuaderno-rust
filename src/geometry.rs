use super::*;

// The eraser sweeps a capsule. Find its intersection with the ink segment
// p + t*v, combining the rectangle and its two circular ends.
fn cut(p: Pos2, q: Pos2, a: Pos2, b: Pos2, r: f32) -> Option<(f32, f32)> {
    if !Rect::from_two_pos(p, q).intersects(Rect::from_two_pos(a, b).expand(r)) {
        return None;
    }
    let v = q - p;
    let len = v.length_sq();
    if len < 1e-10 {
        return (distance(p, a, b) <= r).then_some((0., 1.));
    }
    let (mut lo, mut hi) = (1f32, 0f32);
    let mut include = |l: f32, h: f32| {
        if l < h && h > 0. && l < 1. {
            lo = lo.min(l.max(0.));
            hi = hi.max(h.min(1.));
        }
    };
    for center in [a, b] {
        let t = (center - p).dot(v) / len;
        let d = r * r - center.distance_sq(p + v * t);
        if d > 0. {
            let half = (d / len).sqrt();
            include(t - half, t + half);
        }
    }
    let axis = b - a;
    if axis.length_sq() > 1e-10 {
        let u = axis.normalized();
        let (mut left, mut right) = (0f32, 1f32);
        for (n, min, max) in [(u, 0., axis.length()), (u.rot90(), -r, r)] {
            let pos = (p - a).dot(n);
            let step = v.dot(n);
            if step.abs() < 1e-7 {
                if pos < min || pos > max {
                    right = -1.;
                }
            } else {
                let (t0, t1) = ((min - pos) / step, (max - pos) / step);
                left = left.max(t0.min(t1));
                right = right.min(t0.max(t1));
            }
        }
        include(left, right);
    }
    (lo < hi).then_some((lo, hi))
}
fn interpolate(p: Point, q: Point, t: f32) -> Point {
    Point {
        x: p.x + (q.x - p.x) * t,
        y: p.y + (q.y - p.y) * t,
        force: p.force + (q.force - p.force) * t,
    }
}
fn split(s: &Ink, a: Pos2, b: Pos2, r: f32) -> Option<Vec<Arc<Ink>>> {
    if !s.bounds().intersects(Rect::from_two_pos(a, b).expand(r)) {
        return None;
    }
    let radius = |p: &Point| r + s.width * 0.5 * if s.marker { 1. } else { p.force };
    if s.points.len() == 1 {
        let p = &s.points[0];
        return (distance(p.pos(), a, b) <= radius(p)).then(Vec::new);
    }
    let mut fragments = Vec::new();
    let mut from = 0;
    let mut start = None;
    let mut changed = false;
    let mut push = |points: Vec<Point>| {
        if !points.is_empty() {
            fragments.push(Arc::new(Ink {
                points,
                color: s.color,
                width: s.width,
                marker: s.marker,
                layer: s.layer,
                bounds: Default::default(),
            }));
        }
    };
    for (i, pair) in s.points.windows(2).enumerate() {
        let (p, q) = (pair[0], pair[1]);
        let Some((l, h)) = cut(p.pos(), q.pos(), a, b, radius(&p).max(radius(&q))) else {
            continue;
        };
        changed = true;
        if l > 0. || i > from {
            let mut part = Vec::new();
            part.extend(start);
            if from <= i {
                part.extend_from_slice(&s.points[from..=i]);
            }
            if l > 0. {
                part.push(interpolate(p, q, l));
            }
            push(part);
        }
        from = i + 1;
        start = (h < 1.).then(|| interpolate(p, q, h));
    }
    if !changed {
        return None;
    }
    if start.is_some() || from + 1 < s.points.len() {
        let mut part = Vec::new();
        part.extend(start);
        part.extend_from_slice(&s.points[from..]);
        push(part);
    }
    Some(fragments)
}
#[cfg(test)]
pub fn erase(strokes: &mut Vec<Arc<Ink>>, a: Pos2, b: Pos2, r: f32) -> bool {
    erase_layer(strokes, a, b, r, 0)
}
pub fn erase_layer(strokes: &mut Vec<Arc<Ink>>, a: Pos2, b: Pos2, r: f32, layer: u8) -> bool {
    let mut changed = false;
    for i in (0..strokes.len()).rev() {
        if strokes[i].layer == layer
            && let Some(parts) = split(&strokes[i], a, b, r)
        {
            strokes.splice(i..=i, parts);
            changed = true;
        }
    }
    changed
}
fn farthest(pts: &[Pos2], a: Pos2) -> usize {
    (0..pts.len())
        .max_by(|&i, &j| pts[i].distance_sq(a).total_cmp(&pts[j].distance_sq(a)))
        .unwrap()
}
fn corners(path: &[Pos2], tolerance: f32, out: &mut Vec<Pos2>) {
    if out.len() >= 6 || path.len() < 2 {
        return;
    }
    let end = path[path.len() - 1];
    let mut best = tolerance;
    let mut split = 0;
    for (i, p) in path.iter().enumerate().skip(1).take(path.len() - 2) {
        let d = distance(*p, path[0], end);
        if d > best {
            best = d;
            split = i;
        }
    }
    if split == 0 {
        out.push(path[0]);
    } else {
        corners(&path[..=split], tolerance, out);
        corners(&path[split..], tolerance, out);
    }
}

// Start at an extremal sample and simplify both halves of the loop.
// If the constraints fail, leave the user's ink intact.
pub fn recognize(ink: &mut Ink, size: Vec2) -> bool {
    if ink.points.len() < 2 || ink.marker {
        return false;
    }
    let mut pts: Vec<_> = ink.points.iter().map(Point::pos).collect();
    let bounds = Rect::from_points(&pts);
    let span = bounds.size().length();
    if span < 3. {
        return false;
    }
    let first = pts[0];
    let last = pts[pts.len() - 1];
    let length = pts.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    let shape = if first.distance(last) > span * 0.20 {
        if length > first.distance(last) * 1.18
            || pts.iter().any(|&p| distance(p, first, last) > span * 0.065)
        {
            return false;
        }
        vec![first, last]
    } else {
        if length < 1.8 * span || length > 3.5 * span || bounds.size().min_elem() < span * 0.08 {
            return false;
        }
        let i = farthest(&pts, first);
        pts.rotate_left(i);
        pts.push(pts[0]);
        let middle = farthest(&pts, pts[0]);
        let mut vertices = Vec::new();
        corners(&pts[..=middle], span * 0.055, &mut vertices);
        corners(&pts[middle..], span * 0.055, &mut vertices);
        match vertices.as_slice() {
            [a, b, c] if (*b - *a).rot90().dot(*c - *a).abs() > 0.07 * span * span => {
                vec![*a, *b, *c, *a]
            }
            [a, b, c, d] => {
                let u = ((*b - *a) + (*c - *d)).normalized();
                let v = u.rot90();
                let center = *c + ((*a - *c) + (*b - *c) + (*d - *c)) * 0.25;
                let x = u * (((*b - *a) + (*c - *d)).dot(u) * 0.25);
                let y = v * (((*d - *a) + (*c - *b)).dot(v) * 0.25);
                let rect = vec![
                    center - x - y,
                    center + x - y,
                    center + x + y,
                    center - x + y,
                    center - x - y,
                ];
                if vertices
                    .iter()
                    .zip(&rect)
                    .any(|(a, b)| a.distance(*b) > span * 0.09)
                {
                    return false;
                }
                rect
            }
            _ => {
                let center = bounds.center();
                let radius = (bounds.width() + bounds.height()) * 0.25;
                if pts.len() < 9
                    || pts
                        .iter()
                        .any(|p| (p.distance(center) - radius).abs() > radius * 0.18)
                    || (length / radius - std::f32::consts::TAU).abs() > 1.3
                {
                    return false;
                }
                (0..=96)
                    .map(|i| {
                        center
                            + Vec2::angled(std::f32::consts::TAU * (i % 96) as f32 / 96.) * radius
                    })
                    .collect()
            }
        }
    };
    let r = Rect::from_points(&shape);
    if r.width() > size.x || r.height() > size.y {
        return false;
    }
    let shift = Vec2::ZERO.clamp(
        -r.min.to_vec2(),
        (size - r.max.to_vec2()).max(-r.min.to_vec2()),
    );
    ink.points = shape
        .into_iter()
        .map(|p| {
            let p = p + shift;
            Point {
                x: p.x,
                y: p.y,
                force: 1.,
            }
        })
        .collect();
    true
}

pub fn transform(ink: &Ink, origin: Pos2, scale: f32, delta: Vec2) -> Ink {
    let mut copy = ink.clone();
    copy.bounds.take();
    copy.width *= scale;
    for p in &mut copy.points {
        let q = origin + (p.pos() - origin) * scale + delta;
        (p.x, p.y) = (q.x, q.y);
    }
    copy
}
