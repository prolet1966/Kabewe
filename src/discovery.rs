// Discovery state is shared by the screen, preference restore and job requests.
pub fn source(index: i32, count: i32) -> i32 {
    if (0..count).contains(&index) {
        index
    } else {
        0
    }
}
pub fn period(provider: i32, index: i32) -> i32 {
    let max = match provider {
        0 => 3,
        3 => 2,
        _ => 0,
    };
    index.clamp(0, max)
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_source(
    _: usize,
    _: usize,
    index: i32,
    count: i32,
) -> i32 {
    source(index, count)
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_periodIndex(
    _: usize,
    _: usize,
    provider: i32,
    index: i32,
) -> i32 {
    period(provider, index)
}
// Empty first pages replace the old query. Empty pagination leaves the
// previous page and its selection intact, so a user can still go back.
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_replaceResults(
    _: usize,
    _: usize,
    page: i32,
    items: i32,
) -> u8 {
    (page == 0 || items > 0) as u8
}
#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_Policy_allSelected(
    _: usize,
    _: usize,
    selected: i32,
    total: i32,
) -> u8 {
    (total > 0 && selected == total) as u8
}
#[test]
fn restore_and_page() {
    for index in -4..23 {
        let provider = source(index, 12);
        assert!((0..12).contains(&provider));
        assert!((0..=2).contains(&period(3, index)));
        assert!((0..=3).contains(&period(0, index)));
        assert_eq!(period(2, index), 0);
    }
    assert_eq!(period(3, 3), 2);
    assert_eq!(Java_app_kabewe_engine_Policy_replaceResults(0, 0, 0, 0), 1);
    assert_eq!(Java_app_kabewe_engine_Policy_replaceResults(0, 0, 1, 0), 0);
    assert_eq!(Java_app_kabewe_engine_Policy_replaceResults(0, 0, 2, 12), 1);
    assert_eq!(Java_app_kabewe_engine_Policy_allSelected(0, 0, 0, 0), 0);
}
