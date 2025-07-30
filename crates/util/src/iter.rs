
use core::mem::align_of;

pub struct BytesToU32<I> {
    bytes: I,
}

impl<I> BytesToU32<I> {
    pub fn new(bytes: I) -> Self {
        Self { bytes }
    }
}

impl<'a, I: Iterator<Item = &'a u8>> Iterator for BytesToU32<I> {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let b1 = *self.bytes.next()?;
        let b2 = *self.bytes.next()?;
        let b3 = *self.bytes.next()?;
        let b4 = *self.bytes.next()?;

        Some(u32::from_le_bytes([b1, b2, b3, b4]))
    }
}

pub struct TypedBytesRead<'a, T> {
    bytes: &'a [u8],
    ptr: *const T,
}

impl<'a, T> TypedBytesRead<'a, T> {
    pub fn from_slice(bytes: &'a [u8]) -> Self {
        assert!(bytes.len() % core::mem::size_of::<T>() == 0);
        assert!(bytes.as_ptr() as usize % align_of::<T>() == 0);

        assert!(bytes.len() > 0);

        Self{
            ptr: bytes.as_ptr().cast(),
            bytes,
        }
    }
}

impl<'a, T> Iterator for TypedBytesRead<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ptr > self.bytes.last().unwrap() as *const _ as *const _ {
            return None;
        }

        let r = unsafe { self.ptr.read() };

        self.ptr = unsafe { self.ptr.add(1) };

        Some(r)
    }
}

