#![expect(clippy::undocumented_unsafe_blocks)]

use core::marker::ConstParamTy_;
use core::marker::Destruct;
use core::marker::Freeze;

/// Types that can be used as the underlying `T` of a [`Sure<T, _>`](crate::Sure).
///
/// # Safety
///
/// You may only implement this trait for a type if it meets all of the following conditions:
/// 1. This type must not be a [`union`](https://doc.rust-lang.org/std/keyword.union.html), [`pointer`](https://doc.rust-lang.org/std/primitive.pointer.html), [`reference`](https://doc.rust-lang.org/std/primitive.reference.html), [`UnsafeCell`](core::cell::UnsafeCell), or [`Atomic`](https://doc.rust-lang.org/std/sync/atomic/struct.Atomic.html)
/// 2. Condition #1 must hold recursively for this type's fields, variants, or elements (if it has any).
/// 3. This type's [`PartialEq`] implementation must be equivalent to comparing all non-padding bytes of the data bytewise.
/// 4. This type's [`Clone`] implementation must be equivalent to its [`Copy`] implementation.
///
/// If the type fails to meet any one of these, implementing this trait is considered to be UB.
///
/// # How to implement this trait
///
/// The recommended way to justify the safety of an implementation of this trait is to ensure the following:
///
/// 1. All of the type's fields or variants (if it has any) implement [`SureType`].
/// 2. [`Clone`], [`Copy`], [`PartialEq`] and [`Eq`] are derived using the `std` derive macros, namely `#[derive(Clone, Copy, PartialEq, Eq)]`.
///
/// (FIXME: The above doesn't account for the fact that this wouldn't make the `Eq` implementation `const`.)
///
/// If these conditions are fulfilled, this is sufficient to argue that the four required preconditions are satisfied.
pub unsafe trait SureType:
    Copy + const Eq + const Destruct + Freeze + ConstParamTy_ + Send + Sync + 'static
{
}

// For the types below we simply assume that all requirements of are fulfilled.

unsafe impl SureType for () {}
unsafe impl SureType for bool {}
unsafe impl SureType for char {}
unsafe impl SureType for i8 {}
unsafe impl SureType for i16 {}
unsafe impl SureType for i32 {}
unsafe impl SureType for i64 {}
unsafe impl SureType for i128 {}
unsafe impl SureType for isize {}
unsafe impl SureType for u8 {}
unsafe impl SureType for u16 {}
unsafe impl SureType for u32 {}
unsafe impl SureType for u64 {}
unsafe impl SureType for u128 {}
unsafe impl SureType for usize {}

unsafe impl<T: SureType, const N: usize> SureType for [T; N] {}

macro_rules! unsafe_impl_sure_type_for_tuples {
    ($(($($T:ident),+)),+,) => {
        $(unsafe impl<$($T: SureType),+> SureType for ($($T),+,) {})+
    };
}

// implementations for tuples up to length 12, because that is as far as `core` goes for `ConstParamTy_`
unsafe_impl_sure_type_for_tuples! {
    (A),
    (A, B),
    (A, B, C),
    (A, B, C, D),
    (A, B, C, D, E),
    (A, B, C, D, E, F),
    (A, B, C, D, E, F, G),
    (A, B, C, D, E, F, G, H),
    (A, B, C, D, E, F, G, H, I),
    (A, B, C, D, E, F, G, H, I, J),
    (A, B, C, D, E, F, G, H, I, J, K),
    (A, B, C, D, E, F, G, H, I, J, K, L),
}
