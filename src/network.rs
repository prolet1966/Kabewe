// Inputs are byte-encoded by the Android adapter. Only exact hosts can use
// the optional desktop relay. Prefix checks always include the path separator.
const RELAY_HOSTS: [&str; 16] = [
    "safebooru.org",
    "danbooru.donmai.us",
    "aibooru.online",
    "cdn.donmai.us",
    "cdn.aibooru.download",
    "yande.re",
    "assets.yande.re",
    "files.yande.re",
    "theanimegallery.com",
    "cdn.theanimegallery.com",
    "konachan.net",
    "wallhaven.cc",
    "th.wallhaven.cc",
    "w.wallhaven.cc",
    "www.pixiv.net",
    "i.pximg.net",
];
fn matches(bytes: &[u8], rule: i32) -> bool {
    if bytes.iter().any(|b| matches!(b, 0 | 10 | 13)) {
        return false;
    }
    match rule {
        0 => RELAY_HOSTS.iter().any(|host| {
            bytes.len() == host.len() && bytes.iter().zip(host.as_bytes()).all(|(a, b)| a == b)
        }),
        1 => bytes.len() <= 4096 && bytes.starts_with(b"https://") && bytes.is_ascii(),
        2 => bytes.starts_with(b"https://i.pximg.net/"),
        3 => bytes.starts_with(b"https://picsum.photos/id/"),
        4 => bytes.starts_with(b"https://fastly.picsum.photos/id/"),
        5 => bytes.starts_with(b"https://safebooru.org/"),
        6 => !bytes.is_empty() && !bytes.starts_with(b"-") && !bytes.contains(&b':'),
        7 => [b".jpg".as_slice(), b".jpeg", b".png", b".webp"]
            .iter()
            .any(|ext| {
                bytes.len() > ext.len()
                    && bytes
                        .iter()
                        .rev()
                        .zip(ext.iter().rev())
                        .all(|(a, b)| a == b)
            }),
        _ => false,
    }
}
pub fn check(bytes: &[u8], rule: i32) -> u8 {
    matches(bytes, rule) as u8
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_body(
    _: usize,
    _: usize,
    remaining: i64,
    read: i64,
) -> i64 {
    if remaining < 0 {
        -1
    } else if read < 0 && remaining > 0 {
        -2
    } else if read > remaining {
        -3
    } else {
        remaining - read.max(0)
    }
}
#[test]
fn routing() {
    assert!(matches(b"wallhaven.cc", 0));
    assert!(!matches(b"wallhaven.cc.example", 0));
    assert!(!matches(b"https://x/\nurl", 1));
    assert!(!matches(b"https://fastly.picsum.photos.bad/id/0", 4));
    assert!(matches(b"https://fastly.picsum.photos/id/0", 4));
    assert!(!matches(b"-exclude", 6));
    assert!(!matches(b"tag:value", 6));
    assert!(matches(b"i.webp", 7));
    assert!(!matches(b"i.png.html", 7));
}
