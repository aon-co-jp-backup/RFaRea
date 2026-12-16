use crate::{Component, Text};

/// Render a UTF-8 text node. Return the required byte count, or -1 for invalid input.
/// A short buffer is never partially written. No ownership crosses this boundary.
///
/// # Safety
/// For nonzero lengths, input must be readable and output writable for the
/// declared byte counts. Buffers must not overlap. Null output is a size query.
#[no_mangle]
pub unsafe extern "C" fn rfarea_render_text(
    input: *const u8,
    len: usize,
    output: *mut u8,
    capacity: usize,
) -> isize {
    if len == 0 {
        return 0;
    }
    if input.is_null() || len > 1 << 20 {
        return -1;
    }
    // SAFETY: caller supplies len readable bytes, bounded above.
    let bytes = unsafe { std::slice::from_raw_parts(input, len) };
    let Ok(value) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let html = Text(value).render();
    if !output.is_null() && capacity >= html.len() {
        // SAFETY: capacity checked; html is a separate Rust allocation.
        unsafe { std::ptr::copy_nonoverlapping(html.as_ptr(), output, html.len()) };
    }
    html.len() as isize
}

#[test]
fn short_buffer_and_invalid_utf8() {
    let mut out = [42u8; 3];
    unsafe {
        assert_eq!(rfarea_render_text(b"<".as_ptr(), 1, out.as_mut_ptr(), 3), 4);
        assert_eq!(
            rfarea_render_text([255].as_ptr(), 1, out.as_mut_ptr(), 3),
            -1
        );
    }
    assert_eq!(out, [42; 3]);
}
