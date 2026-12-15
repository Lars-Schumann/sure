use alloc::vec::Vec;

const LIMIT: usize = 80;
const SLOTS<const N: usize>: usize = const { (2 << N.bit_width()) + LIMIT };

const fn index_bits(diff: u128, bits: u32, width: u32, direct: u32) -> (u32, Option<usize>) {
    let mut low = 0;
    while low < direct {
        let shift = (diff >> low).trailing_zeros().min(bits);
        if bits - shift <= direct {
            return (shift, Some((1 << low) - 1));
        }
        low += shift + 1;
    }
    (bits - width, None)
}

macro_rules! normalize {
    ($ty:ident, $u:ty) => {
        normalize!($ty, $u, prev, last,
            [prev a k1, a b k2, b c k3, c d k4, d e k5, e f k6, f g k7, g h k8,
             h i k9, i j k10, j k k11, k l k12, l m k13, m n k14, n o k15, o p k16,
             p q k17, q r k18, r s k19, s t k20, t u k21, u v k22, v w k23, w x k24,
             x y k25, y z k26, z aa k27, aa ab k28, ab ac k29, ac ad k30, ad ae k31, ae last k32],
            [prev last i]);
    };
    ($ty:ident, $u:ty, $prev:ident, $last:ident, $([$($p:ident $v:ident $i:ident),+]),+) => {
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
                let (prefix, sign) = if bits == $ty::BITS { (0, $ty::MIN) }
                    else { (first >> bits << bits, 0) };
                let width = input.len().bit_width() + 1;
                let direct = (width + 1).min(N.bit_width() + 1);
                if input.len() != N {
                    let used = (1 << direct) + LIMIT;
                    slots[..used].copy_from_slice(&const { [$ty::MIN; B] }[..used]);
                }

                let (shift, direct_mask) = index_bits(diff as $u as u128, bits, width, direct);
                let high = (prefix as $u >> shift) as usize;
                rest = input;
                let mut has_min = false;
                let crowded = 'place: {
                    $(while let &[$(mut $v,)+ ref tail @ ..] = rest {
                        $(let mut $i;)+
                        if shift == 0 { $($i = $v as $u as usize;)+ }
                        else { $($i = ($v as $u >> shift) as usize;)+ }
                        if high != 0 { $($i ^= high;)+ }
                        if let Some(mask) = direct_mask {
                            if mask != 0 { $($i = ($i & !mask) | ($v as usize & mask);)+ }
                            $(if let $ty::MIN = $v { has_min = true; } else { slots[$i] = $v; })+
                        } else {
                            let mut probes = LIMIT;
                            $(if let $ty::MIN = $v { has_min = true; } else {
                                loop {
                                    match slots[$i] {
                                        ref mut slot @ $ty::MIN => { *slot = $v; break; }
                                        y => {
                                            if ($v as $u) < y as $u { slots[$i] = $v; $v = y; }
                                            else if $v == y { break; }
                                            $i += 1;
                                            probes -= 1;
                                            if let 0 = probes { break 'place $v; }
                                        }
                                    }
                                }
                            })+
                        }
                        rest = tail;
                    })+
                    $ty::MIN
                };
                if crowded != $ty::MIN {
                    let key = prefix | sign;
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
                if has_min { a[len] = $ty::MIN; len += 1; }
                let mut mid = (sign as $u >> shift) as usize;
                while (slots[mid] as $u) < sign as $u { mid += 1; }
                let used = (1 << (bits - shift)) + LIMIT;
                let mut runs = &[&slots[mid..used], &slots[..mid]][..];
                while let &[mut rest, ref next @ ..] = runs {
                    $(while let &[$($v,)+ ref tail @ ..] = rest {
                        $(match $v { $ty::MIN => {}, _ => { a[len] = $v; len += 1; } })+
                        rest = tail;
                    })+
                    runs = next;
                }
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
