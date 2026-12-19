//! Safe slice operations and owned buffers for RFaRea components.
#![forbid(unsafe_code)]
use crate::{Component, Text};
pub use abi::bytes;
use rmojo_memory as abi;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct MemoryError(pub i64);
fn checked(n: i64) -> Result<i64, MemoryError> {
    if n < 0 {
        Err(MemoryError(n))
    } else {
        Ok(n)
    }
}
pub fn render_le(data: &[u8], offset: usize) -> Result<String, MemoryError> {
    let word = data
        .get(offset..)
        .and_then(|s| s.first_chunk::<4>())
        .ok_or(MemoryError(-3))?;
    Ok(Text(&u32::from_le_bytes(*word).to_string()).render())
}
/// Borrow a handle from the same linked store. Never frees it.
pub fn render_handle(handle: i64, offset: i64) -> Result<String, MemoryError> {
    let n = checked(abi::rmem_read_u32_le(handle, offset))?;
    Ok(Text(&n.to_string()).render())
}
#[derive(Debug)]
pub struct Buffer(i64);
impl Buffer {
    pub fn new(size: usize) -> Result<Self, MemoryError> {
        checked(abi::rmem_alloc(
            i64::try_from(size).map_err(|_| MemoryError(-3))?,
        ))
        .map(Self)
    }
    pub fn write_le(&mut self, offset: i64, n: u32) -> Result<(), MemoryError> {
        checked(abi::rmem_write_u32_le(self.0, offset, n.into())).map(|_| ())
    }
    pub fn render_le(&self, offset: i64) -> Result<String, MemoryError> {
        render_handle(self.0, offset)
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        abi::rmem_free(self.0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_paths() {
        let mut data = [0; 5];
        assert!(bytes::copy(&mut data[1..], &305419896u32.to_le_bytes()));
        let mut b = Buffer::new(5).unwrap();
        b.write_le(1, 305419896).unwrap();
        assert_eq!(render_le(&data, 1).unwrap(), "305419896");
        assert_eq!(b.render_le(1), render_le(&data, 1));
        assert_eq!(b.write_le(2, 1), Err(MemoryError(-3)));
        assert_eq!(b.render_le(-1), Err(MemoryError(-3)));
        assert_eq!(render_le(&data, usize::MAX), Err(MemoryError(-3)));
        let h = b.0;
        drop(b);
        assert_eq!(render_handle(h, 0), Err(MemoryError(-2)));
    }
    #[test]
    fn overlap() {
        let mut data = [1, 2, 3, 4];
        assert!(!bytes::move_bytes(&mut data, 1, 0..3, false));
        assert!(bytes::move_bytes(&mut data, 1, 0..3, true));
        assert_eq!(data, [1, 1, 2, 3]);
    }
}
