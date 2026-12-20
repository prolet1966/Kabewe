// The first half contains slot flags; the second half is a dense ID list.
const N: usize = 2051;
const ALL: i32 = 1;
const STAR: i32 = 2;
const ALBUM: i32 = 4;
const MARK: i32 = 8;
const SEEN: i32 = 64;
pub fn transform(data: &mut [i32], op: i32, count: i32, options: i32, anchor: i32) -> i32 {
    if data.len() != 2 * N || !(0..=N as i32).contains(&count) {
        return -1;
    }
    let (meta, ids) = data.split_at_mut(N);
    let mut out = 0;
    match op {
        0 | 1 => {
            if options & 1 != 0 || op == 1 {
                for j in 0..count as usize {
                    let id = ids[j] as usize;
                    if id < N && meta[id] & (ALL | SEEN) == ALL {
                        meta[id] |= SEEN;
                        ids[out] = id as i32;
                        out += 1;
                    }
                }
            }
            if out == 0 && op == 0 {
                let filter = if meta.iter().any(|v| v & (ALBUM | ALL) == (ALBUM | ALL)) {
                    ALBUM
                } else if options & 2 != 0 && meta.iter().any(|v| v & (STAR | ALL) == (STAR | ALL))
                {
                    STAR
                } else {
                    ALL
                };
                for (id, v) in meta.iter().enumerate() {
                    if v & ALL != 0 && v & filter != 0 {
                        ids[out] = id as i32;
                        out += 1;
                    }
                }
            }
        }
        2 => {
            let reject = if options != 0 { 16 } else { 32 };
            let mut skipped = false;
            for j in 0..count as usize {
                let id = ids[j] as usize;
                if id >= N {
                    return -1;
                }
                if meta[id] & reject == 0 {
                    ids[out] = id as i32;
                    out += 1
                } else if id as i32 == anchor {
                    skipped = true
                }
            }
            if out == 0 {
                return count;
            }
            if skipped && out < N {
                ids[out] = anchor;
                out += 1
            }
        }
        3 | 4 | 5 | 8 => {
            for (id, v) in meta.iter().enumerate() {
                let include = match op {
                    3 => v & (MARK | ALBUM) != 0,
                    4 => v & ALBUM != 0 && v & MARK == 0,
                    // Filter by favorites, then include or exclude album members.
                    8 => {
                        (options & 1 == 0 || v & STAR != 0)
                            && (options & 2 == 0 || (v & ALBUM != 0) != (options & 4 != 0))
                    }
                    _ => id >= 3 && v & MARK != 0,
                };
                if include && v & ALL != 0 {
                    ids[out] = id as i32;
                    out += 1;
                }
            }
        }
        _ => return -1,
    }
    out as i32
}
#[test]
fn queue() {
    let mut a = [0; N * 2];
    a[4] = ALL | STAR | 16;
    a[7] = ALL | ALBUM | 32;
    a[8] = ALBUM;
    assert_eq!(transform(&mut a, 0, 0, 2, 0), 1);
    assert_eq!(a[N], 7);
    a[N..N + 5].copy_from_slice(&[4, -1, 4, 8, 7]);
    assert_eq!(transform(&mut a, 0, 5, 3, 0), 2);
    assert_eq!(&a[N..N + 2], &[4, 7]);
    assert_eq!(transform(&mut a, 2, 2, 1, 4), 2);
    assert_eq!(&a[N..N + 2], &[7, 4]);
    assert_eq!(transform(&mut a, 2, 1, 0, 4), 1);
    assert_eq!(a[N], 7);
}
