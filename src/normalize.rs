use alloc::vec::Vec;

const LIMIT: usize = 64;
const SLOTS<const N: usize>: usize = const { (2 << N.bit_width()) + LIMIT };

macro_rules! normalize {
    ($name:ident, $ty:ident, $u:ty) => {
        normalize!($name, $ty, $u,
            [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p,
             q, r, s, t, u, v, w, x, y, z, aa, ab, ac, ad, ae, af], [v]);
    };
    ($name:ident, $ty:ident, $u:ty, $([$($v:ident),+]),+) => {
        pub(crate) const fn $name<const N: usize>(mut a: [$ty; N]) -> Vec<$ty> {
            let &[mut last, ref tail @ ..] = a.as_slice() else { return Vec::new() };
            let (mut out, mut len, mut rest) = (a, 1, tail);
            'sorted: {
                $(while let &[$($v,)+ ref tail @ ..] = rest {
                    $(if last != $v {
                        if last > $v { break 'sorted; }
                        out[len] = $v; len += 1;
                        last = $v;
                    })+
                    rest = tail;
                })+
                return to_vec(&out[..len]);
            }
            ${concat(sort_, $ty)}::<N, { SLOTS::<N> }>(&mut a)
        }

        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        const fn ${concat(sort_, $ty)}<const N: usize, const B: usize>(a: &mut [$ty; N]) -> Vec<$ty> {
            const fn split(a: &mut [$ty], tmp: &mut [$ty], pivot: $ty) -> usize {
                let (mut lo, mut hi, mut rest) = (0, a.len(), &*a);
                $(while let &[$($v,)+ ref tail @ ..] = rest {
                    $(if $v < pivot { tmp[lo] = $v; lo += 1; }
                    else { hi -= 1; tmp[hi] = $v; })+
                    rest = tail;
                })+
                a.copy_from_slice(&tmp[..a.len()]);
                lo
            }

            let mut out = [0; N];
            let mut ends = [N; $ty::BITS as usize + 1];
            let (mut depth, mut start, mut len) = (0, 0, 0);
            'range: loop {
                let end = ends[depth];
                let input = &a[start..end];
                let (first, mut diff, mut rest) = (input[0], 0, input);
                $(while let &[$($v,)+ ref tail @ ..] = rest && diff != !0 {
                    $(diff |= first ^ $v;)+
                    rest = tail;
                })+
                let bits = (diff as $u).bit_width();
                let key = if bits == $ty::BITS { $ty::MIN } else { first >> bits << bits };
                let width = input.len().bit_width() + 1;
                let mut shift = bits.saturating_sub((width + 1).min(N.bit_width() + 1));
                let mut slots = [$ty::MIN; B];
                let mut has_min = false;
                rest = input;

                let mut low = bits - shift;
                while shift > 0 && low > 0 && (diff as $u >> low) & ((1 << shift) - 1) != 0 {
                    low -= 1;
                }
                if shift == 0 || low > 0 {
                    let mask = (1usize << low) - 1;
                    $(while let &[$($v,)+ ref tail @ ..] = rest {
                        $(if let $ty::MIN = $v { has_min = true; }
                        else if let 0 = shift { slots[($v ^ key) as $u as usize] = $v; }
                        else {
                            let high = (($v ^ key) as $u >> shift) as usize;
                            slots[(high & !mask) | ($v as usize & mask)] = $v;
                        })+
                        rest = tail;
                    })+
                } else {
                    shift = bits - width;
                    let (mut i, mut left, mut y);
                    $(while let &[$(mut $v,)+ ref tail @ ..] = rest {
                        $(if let $ty::MIN = $v { has_min = true; } else {
                            i = (($v ^ key) as $u >> shift) as usize;
                            left = LIMIT;
                            loop {
                                let slot = &mut slots[i];
                                y = *slot;
                                if let $ty::MIN = y { *slot = $v; break; }
                                if $v == y { break; }
                                if $v < y { *slot = $v; $v = y; }
                                i += 1;
                                left -= 1;
                                if let 0 = left {
                                    let prefix = ((y ^ key) as $u).bit_width();
                                    let cut = if prefix + 4 < bits { prefix } else { bits - 1 };
                                    let mid = split(&mut a[start..end], &mut slots, key ^ (1 << cut));
                                    depth += 1;
                                    ends[depth] = start + mid;
                                    continue 'range;
                                }
                            }
                        })+
                        rest = tail;
                    })+
                }
                if has_min { out[len] = $ty::MIN; len += 1; }
                rest = &slots[..(1 << (bits - shift)) + LIMIT];
                $(while let &[$($v,)+ ref tail @ ..] = rest {
                    $(match $v { $ty::MIN => {}, _ => { out[len] = $v; len += 1; } })+
                    rest = tail;
                })+
                if depth == 0 { return to_vec(&out[..len]); }
                depth -= 1;
                start = end;
            }
        }
    };
}

const fn to_vec<T: Copy>(s: &[T]) -> Vec<T> {
    let mut result = Vec::with_capacity(s.len());
    // SAFETY: result's allocation has room for all of s and cannot overlap it.
    unsafe {
        core::ptr::copy_nonoverlapping(s.as_ptr(), result.as_mut_ptr(), s.len());
        result.set_len(s.len());
    }
    result
}

normalize!(normalize_u32, u32, u32);
normalize!(normalize_u64, u64, u64);
normalize!(normalize_u128, u128, u128);
normalize!(normalize_usize, usize, usize);
normalize!(normalize_i32, i32, u32);
normalize!(normalize_i64, i64, u64);
normalize!(normalize_i128, i128, u128);
normalize!(normalize_isize, isize, usize);
