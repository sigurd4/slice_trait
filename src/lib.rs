#![cfg_attr(not(test), no_std)]
#![feature(const_trait_impl)]
#![feature(ptr_metadata)]
#![feature(const_index)]
#![feature(sized_hierarchy)]
#![allow(internal_features)]
#![cfg_attr(feature = "length", feature(associated_type_defaults))]
#![cfg_attr(feature = "length", feature(int_roundings))]
#![cfg_attr(feature = "length", feature(macro_metavar_expr_concat))]
#![cfg_attr(feature = "length", feature(freeze))]
#![cfg_attr(feature = "length", feature(gca_min_const_items, gca_const_items, generic_const_items, function_arg_const_generics))]
#![cfg_attr(feature = "length", feature(const_result_trait_fn))]
#![cfg_attr(feature = "length", feature(const_cmp))]
#![cfg_attr(feature = "length", feature(const_default))]
#![cfg_attr(feature = "length", feature(rustc_attrs))]
#![cfg_attr(feature = "length", feature(const_destruct))]
#![cfg_attr(feature = "same", feature(specialization))]

//! A trait for any slice, with item as an associated type.
//!
//! This crate is a subset of the crate [`slice_ops`](https://crates.io/crates/slice_ops).
//!
//! # Example
//!
//! ```rust
//! #![feature(const_trait_impl)]
//!
//! use slice_trait::*;
//!
//! const A: &[i32] = [1, 2, 3].as_slice();
//!
//! const fn first<'a, S: ~const Slice + ?Sized>(slice: &'a S) -> Option<&'a S::Elem>
//! where
//!     S::Elem: Copy,
//! {
//!     slice.as_slice().first()
//! }
//!
//! assert_eq!(first(A), Some(&1));
//! ```

#[cfg(feature = "alloc")]
extern crate alloc;

moddef::moddef!(
    flat(pub) mod {
        elem,
        as_slice,
        into_boxed_slice for cfg(feature = "alloc"),
        slice,
        boxed_slice for cfg(feature = "alloc")
    },
    pub mod {
        same for cfg(feature = "same"),
        length for cfg(feature = "length")
    }
);

#[cfg(test)]
mod test
{
    use crate::*;

    #[test]
    fn test()
    {
        const A: &[i32] = [1, 2, 3].as_slice();

        const fn first<S: [const] Slice + ?Sized>(slice: &S) -> Option<&S::Elem>
        where
            S::Elem: Copy
        {
            slice.as_slice().first()
        }

        assert_eq!(first(A), Some(&1));
    }
}

mod private
{
    pub trait Slice: crate::AsSlice {}

    impl<T> Slice for [T] {}

    #[cfg(feature = "alloc")]
    pub trait BoxedSlice: crate::IntoBoxedSlice {}

    #[cfg(feature = "alloc")]
    impl<T> BoxedSlice for alloc::boxed::Box<[T]> {}
}
