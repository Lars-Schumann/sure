use alloc::vec::Vec;

macro_rules! each {
    ($s:expr $(, $cond:expr)? => |$v:ident| $body:block) => {
        each!($s, $v, $body $(, $cond)?;
            a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p,
            q, r, s, t, u, v, w, x, y, z, aa, ab, ac, ad, ae, af)
    };
    ($s:expr, $v:ident, $body:block $(, $cond:expr)?; $($x:ident),+) => {{
        let mut rest = $s;
        while let &[$($x,)+ ref tail @ ..] = rest $(&& $cond)? {
            $(let $v = $x; $body)+
            rest = tail;
        }
        while let &[$v, ref tail @ ..] = rest $(&& $cond)? {
            $body
            rest = tail;
        }
    }};
}

const LIMIT: usize = 64;
const SLOTS<const N: usize>: usize = const { (2 << N.bit_width()) + LIMIT };

const fn to_vec<T: Copy>(s: &[T]) -> Vec<T> {
    let mut result = Vec::with_capacity(s.len());
    // SAFETY: result's allocation has room for all of s and cannot overlap it.
    unsafe {
        core::ptr::copy_nonoverlapping(s.as_ptr(), result.as_mut_ptr(), s.len());
        result.set_len(s.len());
    }
    result
}

macro_rules! normalize {
    ($name:ident, $ty:ty, $uty:ty) => {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        pub(crate) const fn $name<const N: usize>(mut a: [$ty; N]) -> Vec<$ty> {
            const fn split(a: &mut [$ty], tmp: &mut [$ty], bits: u32) -> usize {
                let bit = 1 << (bits - 1);
                let (mut lo, mut hi) = (0, a.len());
                each!(&*a => |v| {
                    if (v ^ <$ty>::MIN) & bit == 0 { tmp[lo] = v; lo += 1; }
                    else { hi -= 1; tmp[hi] = v; }
                });
                a.copy_from_slice(&tmp[..a.len()]);
                lo
            }

            const fn sort<const N: usize, const B: usize>(a: &mut [$ty; N]) -> Vec<$ty> {
                let mut out = [0; N];
                let mut len = 0;
                let mut ends = [N; <$ty>::BITS as usize + 1];
                let (mut depth, mut start) = (0, 0);
                'range: loop {
                    let end = ends[depth];
                    let input = &a[start..end];
                    let (first, mut diff) = (input[0], 0);
                    each!(input, diff & const { 1 << (<$ty>::BITS - 1) } == 0 => |v| {
                        diff |= first ^ v;
                    });
                    let bits = (diff as $uty).bit_width();
                    let key = if bits == <$ty>::BITS { <$ty>::MIN } else { first >> bits << bits };
                    let shift = bits.saturating_sub(input.len().bit_width() + 1);
                    let mut slots = [<$ty>::MIN; B];
                    let mut has_min = false;

                    if shift == 0 {
                        each!(input => |v| {
                            if let <$ty>::MIN = v { has_min = true; }
                            else { slots[(v ^ key) as $uty as usize] = v; }
                        });
                    } else {
                        each!(input => |v| {
                            if let <$ty>::MIN = v {
                                has_min = true;
                            } else {
                                let mut i = ((v ^ key) as $uty >> shift) as usize;
                                let mut x = v;
                                let mut left = LIMIT;
                                loop {
                                    let slot = &mut slots[i];
                                    let y = *slot;
                                    if let <$ty>::MIN = y { *slot = x; break; }
                                    if x == y { break; }
                                    if x < y { *slot = x; x = y; }
                                    i += 1;
                                    left -= 1;
                                    if let 0 = left {
                                        depth += 1;
                                        let mid = split(&mut a[start..end], &mut out[len..], bits);
                                        ends[depth] = start + mid;
                                        continue 'range;
                                    }
                                }
                            }
                        });
                    }

                    if has_min { out[len] = <$ty>::MIN; len += 1; }
                    let used = (1 << (bits - shift)) + LIMIT;
                    each!(&slots[..used] => |v| {
                        match v {
                            <$ty>::MIN => {}
                            _ => { out[len] = v; len += 1; }
                        }
                    });
                    if depth == 0 { return to_vec(&out[..len]); }
                    depth -= 1;
                    start = end;
                }
            }

            let &[mut last, ref tail @ ..] = a.as_slice() else { return Vec::new() };
            let mut out = a;
            let (mut len, mut sorted) = (1, true);
            each!(tail, sorted => |v| {
                if v != last {
                    sorted &= last < v;
                    out[len] = v;
                    len += 1;
                    last = v;
                }
            });
            if sorted { return to_vec(&out[..len]); }
            sort::<N, { SLOTS::<N> }>(&mut a)
        }
    };
}

normalize!(normalize_u32, u32, u32);
normalize!(normalize_u64, u64, u64);
normalize!(normalize_u128, u128, u128);
normalize!(normalize_usize, usize, usize);
normalize!(normalize_i32, i32, u32);
normalize!(normalize_i64, i64, u64);
normalize!(normalize_i128, i128, u128);
normalize!(normalize_isize, isize, usize);
