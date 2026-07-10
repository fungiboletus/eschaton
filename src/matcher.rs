use std::sync::LazyLock;

use crate::machine::Display;

static ESCHATON: LazyLock<Display> = LazyLock::new(|| {
    let data: &[u8] = include_bytes!("../eschaton.txt");
    // Each line is 64 chars followed by a newline: 65-byte stride.
    Display::from_shape_fn((64, 32), |(x, y)| data.get(y * 65 + x) == Some(&b'#'))
});

#[inline]
pub(crate) fn eschaton_detector(display: &Display) -> bool {
    display.eq(&*ESCHATON)
}
