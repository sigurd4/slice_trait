use core::{pin::Pin, ptr::Thin};

/// A trait for obtaining a slice `[Self::Item]`
pub const trait AsSlice
{
    type Elem: Sized + Thin;

    /// Yields slice from generic
    fn as_slice(&self) -> &[Self::Elem];

    /// Yields mutable slice from generic
    fn as_mut_slice(&mut self) -> &mut [Self::Elem];

    /// Yields pinned slice from generic
    fn as_pin_slice(self: Pin<&Self>) -> Pin<&[Self::Elem]>;
    
    /// Yields pinned mutable slice from generic
    fn as_pin_mut_slice(self: Pin<&mut Self>) -> Pin<&mut [Self::Elem]>;
}

const impl<T> AsSlice for [T]
{
    type Elem = T;

    fn as_slice(&self) -> &[Self::Elem]
    {
        self
    }
    fn as_mut_slice(&mut self) -> &mut [Self::Elem]
    {
        self
    }
    fn as_pin_slice(self: Pin<&Self>) -> Pin<&[Self::Elem]>
    {
        self
    }
    fn as_pin_mut_slice(self: Pin<&mut Self>) -> Pin<&mut [Self::Elem]>
    {
        self
    }
}

const impl<T, const N: usize> AsSlice for [T; N]
{
    type Elem = T;

    fn as_slice(&self) -> &[Self::Elem]
    {
        self.as_slice()
    }
    fn as_mut_slice(&mut self) -> &mut [Self::Elem]
    {
        self.as_mut_slice()
    }
    fn as_pin_slice(self: Pin<&Self>) -> Pin<&[Self::Elem]>
    {
        unsafe {
            Pin::new_unchecked(Pin::into_inner_unchecked(self).as_slice())
        }
    }
    fn as_pin_mut_slice(self: Pin<&mut Self>) -> Pin<&mut [Self::Elem]>
    {
        unsafe {
            Pin::new_unchecked(Pin::into_inner_unchecked(self).as_mut_slice())
        }
    }
}

#[cfg(feature = "alloc")]
const impl<T, A> AsSlice for alloc::vec::Vec<T, A>
where
    A: core::alloc::Allocator
{
    type Elem = T;

    fn as_slice(&self) -> &[Self::Elem]
    {
        self.as_slice()
    }
    fn as_mut_slice(&mut self) -> &mut [Self::Elem]
    {
        self.as_mut_slice()
    }
    fn as_pin_slice(self: Pin<&Self>) -> Pin<&[Self::Elem]>
    {
        unsafe {
            Pin::new_unchecked(Pin::into_inner_unchecked(self).as_slice())
        }
    }
    fn as_pin_mut_slice(self: Pin<&mut Self>) -> Pin<&mut [Self::Elem]>
    {
        unsafe {
            Pin::new_unchecked(Pin::into_inner_unchecked(self).as_mut_slice())
        }
    }
}

#[cfg(feature = "alloc")]
const impl<T, A> AsSlice for alloc::boxed::Box<T, A>
where
    A: core::alloc::Allocator,
    T: ~const AsSlice + ?Sized
{
    type Elem = T::Elem;

    fn as_slice(&self) -> &[Self::Elem]
    {
        (**self).as_slice()
    }
    fn as_mut_slice(&mut self) -> &mut [Self::Elem]
    {
        (**self).as_mut_slice()
    }
    fn as_pin_slice(self: Pin<&Self>) -> Pin<&[Self::Elem]>
    {
        unsafe {
            Pin::new_unchecked(Pin::into_inner_unchecked(self).as_slice())
        }
    }
    fn as_pin_mut_slice(self: Pin<&mut Self>) -> Pin<&mut [Self::Elem]>
    {
        unsafe {
            Pin::new_unchecked(Pin::into_inner_unchecked(self).as_mut_slice())
        }
    }
}
