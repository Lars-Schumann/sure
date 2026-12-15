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
        pub(crate) const fn $name<const N: usize>(a: [$ty; N]) -> Vec<$ty> {
            let &[mut last, ref tail @ ..] = a.as_slice() else { return Vec::new() };
            let mut rest = tail;
            'sorted: {
                let descending = last > a[N - 1];
                if !descending {
                    'strict: {
                        $(while let &[$($v,)+ ref tail @ ..] = rest {
                            $(if last >= $v {
                                if last > $v { break 'sorted; }
                                break 'strict;
                            }
                            last = $v;)+
                            rest = tail;
                        })+
                        return to_vec(&a);
                    }
                }
                let mut out = a;
                let mut pos;
                if descending {
                    pos = N - 1;
                    out[pos] = last;
                } else {
                    pos = N - rest.len();
                    last = out[pos - 1];
                }
                $(while let &[$($v,)+ ref tail @ ..] = rest {
                    $(if last != $v {
                        if descending {
                            if last < $v { break 'sorted; }
                            pos -= 1;
                            out[pos] = $v;
                        } else {
                            if last > $v { break 'sorted; }
                            out[pos] = $v;
                            pos += 1;
                        }
                        last = $v;
                    })+
                    rest = tail;
                })+
                return if descending { to_vec(&out[pos..]) } else { to_vec(&out[..pos]) };
            }
            ${concat(sort_, $ty)}::<N, { SLOTS::<N> }>(a)
        }

        #[allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]
        const fn ${concat(split_, $ty)}(
            a: &mut [$ty], tmp: &mut [$ty], key: $ty, bits: u32,
            width: u32, crowded: $ty, depth: usize,
        ) -> usize {
            let rank = (crowded ^ key) as $u;
            let mask = <$u>::MAX >> ($ty::BITS - bits);
            let lo = (rank.bit_width() + 1).max(width);
            let hi = ((rank ^ mask).bit_width() + 1).max(width);
            let pivot = if lo < bits {
                key ^ (1 << lo)
            } else if hi < bits && depth < $ty::BITS as usize {
                key ^ ((mask << hi & mask) as $ty)
            } else {
                key ^ (1 << (bits - 1))
            };
            let (mut lo, mut hi, mut rest) = (0, a.len(), &*a);
            $(while let &[$($v,)+ ref tail @ ..] = rest {
                $(if $v < pivot { tmp[lo] = $v; lo += 1; }
                else { hi -= 1; tmp[hi] = $v; })+
                rest = tail;
            })+
            a.copy_from_slice(&tmp[..a.len()]);
            lo
        }

        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        const fn ${concat(sort_, $ty)}<const N: usize, const B: usize>(mut a: [$ty; N]) -> Vec<$ty> {
            let mut ends = [N; 2 * $ty::BITS as usize + 1];
            let (mut depth, mut start, mut len) = (0, 0, 0);
            let mut slots = [$ty::MIN; B];
            loop {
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
                let direct = (width + 1).min(N.bit_width() + 1);
                if depth != 0 || start != 0 {
                    let used = (1 << direct) + LIMIT;
                    slots[..used].copy_from_slice(&const { [$ty::MIN; B] }[..used]);
                }

                let mut shift = bits.saturating_sub(direct);
                let mut low = 0;
                while low < bits - shift && (diff as $u >> low) & ((1 << shift) - 1) != 0 {
                    low += 1;
                }
                let mut has_min = false;
                rest = input;
                if shift == 0 || low < bits - shift {
                    if low == 0 { shift = diff.trailing_zeros().min(bits); }
                    let mask = (1usize << low) - 1;
                    $(while let &[$($v,)+ ref tail @ ..] = rest {
                        $(match $v {
                            $ty::MIN => has_min = true,
                            _ => if let 0 = shift {
                                if let 0 = key { slots[$v as usize] = $v; }
                                else { slots[($v ^ key) as $u as usize] = $v; }
                            } else {
                                let high = (($v ^ key) as $u >> shift) as usize;
                                if let 0 = mask { slots[high] = $v; }
                                else { slots[(high & !mask) | ($v as usize & mask)] = $v; }
                            }
                        })+
                        rest = tail;
                    })+
                } else {
                    shift = bits - width;
                    let (mut i, mut left);
                    let crowded = 'place: {
                        $(while let &[$(mut $v,)+ ref tail @ ..] = rest {
                            $(if let $ty::MIN = $v { has_min = true; } else {
                                i = (($v ^ key) as $u >> shift) as usize;
                                match slots[i] {
                                    ref mut slot @ $ty::MIN => *slot = $v,
                                    mut y => {
                                        left = LIMIT;
                                        loop {
                                            if $v < y {
                                                slots[i] = $v;
                                                $v = y;
                                            } else if $v == y { break; }
                                            i += 1;
                                            match slots[i] {
                                                ref mut slot @ $ty::MIN => { *slot = $v; break; }
                                                next => y = next,
                                            }
                                            left -= 1;
                                            if let 0 = left { break 'place $v; }
                                        }
                                    }
                                }
                            })+
                            rest = tail;
                        })+
                        $ty::MIN
                    };
                    if crowded != $ty::MIN {
                        let mid = ${concat(split_, $ty)}(
                            &mut a[start..end], &mut slots, key, bits, width, crowded, depth,
                        );
                        depth += 1;
                        ends[depth] = start + mid;
                        continue;
                    }
                }
                if has_min { a[len] = $ty::MIN; len += 1; }
                rest = &slots[..(1 << (bits - shift)) + LIMIT];
                $(while let &[$($v,)+ ref tail @ ..] = rest {
                    $(match $v { $ty::MIN => {}, _ => { a[len] = $v; len += 1; } })+
                    rest = tail;
                })+
                if depth == 0 { return to_vec(&a[..len]); }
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
