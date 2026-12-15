use alloc::vec::Vec;

const LIMIT: usize = 80;
const SLOTS<const N: usize>: usize = const { (2 << N.bit_width()) + LIMIT };

const fn gap(diff: u128, bits: u32, width: u32) -> Option<(u32, usize)> {
    let mut low = 0;
    while low < width {
        let shift = (diff >> low).trailing_zeros().min(bits);
        if bits - shift <= width {
            return Some((shift, (1 << low) - 1));
        }
        low += shift + 1;
    }
    None
}

macro_rules! normalize {
    ($ty:ident, $u:ty) => {
        normalize!($ty, $u, prev, last,
            [prev a, a b, b c, c d, d e, e f, f g, g h, h i, i j, j k, k l, l m, m n, n o, o p,
             p q, q r, r s, s t, t u, u v, v w, w x, x y, y z, z aa, aa ab, ab ac, ac ad, ad ae, ae last],
            [prev last]);
    };
    ($ty:ident, $u:ty, $prev:ident, $last:ident, $([$($p:ident $v:ident),+]),+) => {
        pub(crate) const fn ${concat(normalize_, $ty)}<const N: usize>(a: [$ty; N]) -> Vec<$ty> {
            let &[mut $prev, ref tail @ ..] = a.as_slice() else { return Vec::new() };
            let mut rest = tail;
            'sorted: {
                let descending = $prev > a[N - 1];
                let mut out = a;
                let mut pos = N;
                if descending { pos -= 1; out[pos] = $prev; }
                $(while let &[$($v,)+ ref tail @ ..] = rest {
                    if descending {
                        $(if $p > $v { pos -= 1; out[pos] = $v; }
                        else if $p < $v { break 'sorted; })+
                    } else if pos != N || $($p >= $v)||+ {
                        if pos == N { pos = N - rest.len(); }
                        $(if $p != $v {
                            if $p > $v { break 'sorted; }
                            out[pos] = $v; pos += 1;
                        })+
                    }
                    $prev = $last;
                    rest = tail;
                })+
                return to_vec(if descending { &out[pos..] } else { &out[..pos] });
            }
            ${concat(sort_, $ty)}::<N, { SLOTS::<N> }>(a)
        }

        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]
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
                if input.len() != N {
                    let used = (1 << direct) + LIMIT;
                    slots[..used].copy_from_slice(&const { [$ty::MIN; B] }[..used]);
                }

                let mut has_min = false;
                let shift;
                rest = input;
                if let Some((skip, mask)) = gap(diff as $u as u128, bits, direct) {
                    shift = skip;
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
                    let mut i;
                    let crowded = 'place: {
                        $(while let &[$(mut $v,)+ ref tail @ ..] = rest {
                            let mut probes = LIMIT;
                            $(if let $ty::MIN = $v { has_min = true; } else {
                                i = (($v ^ key) as $u >> shift) as usize;
                                loop {
                                    match slots[i] {
                                        ref mut slot @ $ty::MIN => { *slot = $v; break; }
                                        y => {
                                            if $v < y { slots[i] = $v; $v = y; }
                                            else if $v == y { break; }
                                            i += 1;
                                            probes -= 1;
                                            if let 0 = probes { break 'place $v; }
                                        }
                                    }
                                }
                            })+
                            rest = tail;
                        })+
                        $ty::MIN
                    };
                    if crowded != $ty::MIN {
                        let rank = (crowded ^ key) as $u;
                        let mask = <$u>::MAX >> ($ty::BITS - bits);
                        let edge = if depth < $ty::BITS as usize { rank.min(rank ^ mask) } else { rank };
                        let cut = (edge.bit_width() + 1).clamp(width, bits - 1);
                        let boundary = if rank == edge { 1 << cut } else { mask << cut & mask };
                        let pivot = key ^ boundary as $ty;
                        let (mut lo, mut hi) = (0, input.len());
                        rest = input;
                        $(while let &[$($v,)+ ref tail @ ..] = rest {
                            $(if $v < pivot { slots[lo] = $v; lo += 1; }
                            else { hi -= 1; slots[hi] = $v; })+
                            rest = tail;
                        })+
                        a[start..end].copy_from_slice(&slots[..end - start]);
                        depth += 1;
                        ends[depth] = start + lo;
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

normalize!(u32, u32);
normalize!(u64, u64);
normalize!(u128, u128);
normalize!(usize, usize);
normalize!(i32, u32);
normalize!(i64, u64);
normalize!(i128, u128);
normalize!(isize, usize);
