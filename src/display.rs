// Rect components are computed in the original f32 evaluation order.
pub struct Fit {
    pub image: (i32, i32),
    pub viewport: (f32, f32),
    pub mode: i32,
    pub zoom: i32,
    pub shift: (i32, i32),
    pub pan: bool,
    pub page: f32,
}
impl Fit {
    pub fn rect(&self) -> [f32; 4] {
        let (iw, ih) = self.image;
        let (w, h) = self.viewport;
        if iw <= 0 || ih <= 0 {
            return [0.; 4];
        }
        let (x, y) = (iw as f32, ih as f32);
        let (sx, sy) = (w / x, h / y);
        let (contain, cover) = (sx.min(sy), sx.max(sy));
        let pan = self.pan && h > w && iw > ih && self.mode != 1;
        let scale = if self.mode == 2 {
            cover
        } else if pan {
            cover.min(contain * 1.2)
        } else {
            contain
        };
        let scale = scale * self.zoom as f32 / 100.;
        let (width, height) = (x * scale, y * scale);
        let mut dx = self.shift.0 as f32 / 100.;
        if pan && width > w {
            dx = (dx + 1. - self.page * 2.).clamp(-1., 1.);
        }
        let left = (w - width + (w - width).abs() * dx) / 2.;
        let top = (h - height + (h - height).abs() * self.shift.1 as f32 / 100.) / 2.;
        [left, top, width, height]
    }
}
pub fn drag(page: f32, start: f32, dx: f32, dy: f32, width: i32) -> f32 {
    if width <= 0 || dx.abs() <= 20f32.max(dy.abs()) {
        return page;
    }
    let v = (start + dx / width as f32).clamp(0., 1.);
    if v.is_finite() {
        v
    } else {
        page
    }
}
pub fn deadline(wait: i64, failures: i32, ok: bool, fps: i32, active: bool) -> (i32, i64) {
    let failures = failures.clamp(0, 3);
    let (next, cap) = if ok {
        (0, if fps > 0 { 1000 / fps as i64 } else { 0 })
    } else if failures < 3 {
        (failures + 1, 250 << failures)
    } else {
        (3, 0)
    };
    let delay = match (wait, cap) {
        (0, c) => c,
        (w, 0) => w,
        (w, c) => w.min(c),
    };
    (
        next,
        if active && delay > 0 {
            delay.max(16)
        } else {
            0
        },
    )
}
#[test]
fn backoff() {
    for (i, d) in [250, 500, 1000, 0].into_iter().enumerate() {
        assert_eq!(
            deadline(0, i as i32, false, 0, true),
            ((i as i32 + 1).min(3), d)
        );
    }
    assert_eq!(deadline(100, 1, false, 0, true), (2, 100));
    assert_eq!(deadline(2700000, 3, true, 0, true), (0, 2700000));
    assert_eq!(deadline(0, 3, true, 60, true), (0, 16));
    assert_eq!(deadline(0, 1, false, 0, false), (2, 0));
}
