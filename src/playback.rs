// Dense playlist positions. A complete shuffled cycle visits every eligible item once.
pub fn choose(count: u64, anchor: i32, tick: u64, shuffle: bool, seed: u64) -> i32 {
    if count == 0 || count > 4096 {
        return -1;
    }
    let n = count;
    let mut stride = 1;
    if shuffle && n > 2 {
        stride = 2 + seed % (n - 2);
        loop {
            let (mut a, mut b) = (n, stride);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            if a == 1 {
                break;
            }
            stride += 1;
        }
    }
    let offset = anchor.max(0) as u64;
    ((offset + (tick % n) * stride) % n) as i32
}
pub fn sample(w: i32, h: i32, bytes: i64, quality: i32) -> i32 {
    if w <= 0 || h <= 0 || w > 16384 || h > 16384 || bytes <= 0 || bytes > 16 * 1024 * 1024 {
        return 0;
    }
    let pixels = w as i64 * h as i64;
    if pixels > 64000000 {
        return 0;
    }
    let mut s = 1;
    let limit = match quality {
        1 => 100000,
        2 => 1200000,
        3 => 4000000,
        _ => 8400000,
    };
    while pixels > limit * s * s {
        s *= 2;
    }
    s as i32
}
pub fn interval(mode: i32, custom: i64) -> i64 {
    match mode {
        1 => 10000,
        2 => 60000,
        3 => 900000,
        4 => 3600000,
        5 => 86400000,
        7 => custom.clamp(1000, 2592000000),
        _ => 0,
    }
}
// Bounded integer wave for the animated ridge lines, no platform math library.
pub fn ridge(x: i32, layer: i32, phase: i64) -> i32 {
    let l = layer.clamp(0, 6) as i64;
    let wave = |t: i64| {
        let v = t.rem_euclid(2048) - 1024;
        v.abs() * (2048 - v.abs()) / 4096 - 128
    };
    let t = x as i64 * (2 + l) + phase.rem_euclid(65536) * (1 + l) + l * 397;
    (490 + l * 82 + wave(t) / 3 + wave(t / 2 + 811) / 2 + wave(t * 3) / 12) as i32
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation() {
        for n in 1..=63 {
            let m = (1u64 << n) - 1;
            for seed in 0..100 {
                let mut seen = 0;
                for tick in 0..n {
                    let i = choose(n, 3, tick, true, seed);
                    assert_eq!(seen & (1u64 << i), 0);
                    seen |= 1u64 << i;
                }
                assert_eq!(m, seen);
            }
        }
        assert_eq!(choose(0, 0, 0, false, 0), -1);
        assert_eq!(choose(3, 2, u64::MAX, false, 0), 2);
    }
    #[test]
    fn limits() {
        assert_eq!(sample(i32::MAX, 1, 1, 0), 0);
        assert_eq!(sample(8000, 8000, 16 * 1024 * 1024, 0), 4);
        assert_eq!(sample(8000, 8000, 16 * 1024 * 1024 + 1, 1), 0);
        assert_eq!(sample(10, 0, 1, 0), 0);
        assert_eq!(interval(-1, 0), 0);
        for i in 0..10000 {
            assert!((0..1200).contains(&ridge(i, i % 6, i64::MAX)));
        }
    }
}

// Equal slots on a local calendar day. Return the index and milliseconds to the next boundary.
pub fn day(ms: i64, n: i32) -> i64 {
    let n = n.clamp(1, 4096) as i64;
    let t = ms.rem_euclid(86400000);
    let idx = t * n / 86400000;
    let next = ((idx + 1) * 86400000 + n - 1) / n;
    (idx << 32) | (next - t)
}
#[test]
fn clock_boundaries() {
    for n in 1..=2048 {
        let mut t = 0;
        for slot in 0..n {
            let v = day(t, n);
            assert_eq!(v >> 32, slot as i64);
            t += v & 0xffffffff;
            assert_eq!(day(t - 1, n) >> 32, slot as i64);
        }
        assert_eq!(t, 86400000);
    }
}

#[test]
fn large() {
    for n in [935, 1170, 2048, 2051] {
        for seed in 0..25 {
            let mut seen = std::collections::HashSet::new();
            for i in 0..n {
                assert!(seen.insert(choose(n, 0, i, true, seed)));
            }
        }
    }
}

// Even steps are independent. Odd steps exclude both neighbours, so any
// position can be reconstructed directly after sleeping or restarting.
pub fn random_at(n: u64, anchor: i32, step: u64, seed: u64) -> i32 {
    if n == 0 || n > 4096 {
        return -1;
    }
    let first = anchor.max(0) as u64 % n;
    if n <= 2 {
        return (first.wrapping_add(step) % n) as i32;
    }
    let hash = |i: u64| {
        let mut x = seed.wrapping_add(i.wrapping_mul(0x9e3779b97f4a7c15));
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    };
    let even = |i| if i == 0 { first } else { hash(i) % n };
    if step % 2 == 0 {
        return even(step) as i32;
    }
    let a = even(step - 1);
    let b = even(step.wrapping_add(1));
    let mut v = hash(step) % (n - 1 - u64::from(a != b));
    if v >= a.min(b) {
        v += 1;
    }
    if a != b && v >= a.max(b) {
        v += 1;
    }
    v as i32
}
#[test]
fn random_playback() {
    for n in [2, 3, 4, 5, 1170, 2051] {
        let mut last = 1;
        assert_eq!(random_at(n, 1, 0, 987), last);
        for i in 1..100000 {
            let v = random_at(n, 1, i, 987);
            assert!(v >= 0 && v < n as i32 && v != last);
            last = v;
        }
    }
    assert_eq!(interval(7, 5000), 5000);
    assert_eq!(interval(7, i64::MAX), 2592000000);
}

// High 32 bits are the dense queue position; low 32 bits are milliseconds
// until the next deadline. A 30-day custom period fits u32 but not i32.
pub fn schedule(
    count: i32,
    anchor: i32,
    elapsed: i64,
    local: i64,
    mode: i32,
    custom: i64,
    sequence: i32,
    seed: i64,
    pos: i64,
) -> i64 {
    if count <= 1 || count > 4096 {
        return 0;
    }
    if mode == 6 {
        let plan = day(local, count);
        return (plan & !0xffffffff) | (plan & 0xffffffff).min(60_000);
    }
    let slot = pick(
        count as i64,
        anchor,
        elapsed,
        mode,
        custom,
        sequence,
        seed,
        pos,
    );
    ((slot as i64) << 32) | delay(elapsed, mode, custom)
}
#[test]
fn plan_boundaries() {
    for size in [0, 1, 2, 127, 369, 493, 2051] {
        for t in [
            0, 1, 2699999, 2700000, 2700001, 86399999, 86400000, 2592000000,
        ] {
            for mode in 0..=7 {
                for seq in 0..3 {
                    let plan = schedule(size, 4, t, t, mode, 2700000, seq, 999, -17);
                    if size <= 1 {
                        assert_eq!(plan, 0);
                        continue;
                    }
                    assert!((0..size as i64).contains(&(plan >> 32)));
                    if mode == 6 {
                        assert_eq!(plan >> 32, day(t, size) >> 32);
                        assert_eq!(plan & 0xffffffff, (day(t, size) & 0xffffffff).min(60000));
                    } else {
                        assert_eq!(plan & 0xffffffff, delay(t, mode, 2700000));
                        assert_eq!(
                            plan >> 32,
                            pick(size as i64, 4, t, mode, 2700000, seq, 999, -17) as i64
                        );
                    }
                }
            }
        }
    }
    assert_eq!(
        schedule(2, 0, 0, 0, 7, 2592000000, 0, 0, 0) & 0xffffffff,
        2592000000
    );
}

pub fn pick(
    mask: i64,
    anchor: i32,
    elapsed: i64,
    mode: i32,
    custom: i64,
    shuffle: i32,
    seed: i64,
    pos: i64,
) -> i32 {
    let ms = interval(mode, custom);
    let tick = if ms == 0 { 0 } else { elapsed.max(0) / ms };
    let tick = tick.wrapping_add(pos);
    if shuffle == 2 {
        return random_at(mask as u64, anchor, tick as u64, seed as u64);
    }
    choose(
        mask as u64,
        anchor,
        tick.rem_euclid(mask.max(1)) as u64,
        shuffle != 0,
        seed as u64,
    )
}

pub fn delay(elapsed: i64, mode: i32, custom: i64) -> i64 {
    let ms = interval(mode, custom);
    if ms == 0 {
        0
    } else {
        ms - elapsed.max(0) % ms
    }
}
