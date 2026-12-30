use std::ops::{Add, Div, Mul, Sub};

pub const PAD: usize = 4;

pub fn padded(n: usize) -> usize {
    n.div_ceil(PAD) * PAD
}

pub fn lane(n: usize, fill: f64) -> Vec<f64> {
    vec![fill; padded(n)]
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "fma"))]
mod chip {
    use std::arch::x86_64::*;

    pub type Raw = __m256d;
    pub const WIDE: usize = 4;

    pub unsafe fn load(p: *const f64) -> Raw {
        unsafe { _mm256_loadu_pd(p) }
    }
    pub unsafe fn store(p: *mut f64, v: Raw) {
        unsafe { _mm256_storeu_pd(p, v) }
    }
    pub fn all(x: f64) -> Raw {
        unsafe { _mm256_set1_pd(x) }
    }
    pub fn add(a: Raw, b: Raw) -> Raw {
        unsafe { _mm256_add_pd(a, b) }
    }
    pub fn sub(a: Raw, b: Raw) -> Raw {
        unsafe { _mm256_sub_pd(a, b) }
    }
    pub fn mul(a: Raw, b: Raw) -> Raw {
        unsafe { _mm256_mul_pd(a, b) }
    }
    pub fn fmadd(a: Raw, b: Raw, c: Raw) -> Raw {
        unsafe { _mm256_fmadd_pd(a, b, c) }
    }
    pub fn div(a: Raw, b: Raw) -> Raw {
        unsafe { _mm256_div_pd(a, b) }
    }
    pub fn max(a: Raw, b: Raw) -> Raw {
        unsafe { _mm256_max_pd(a, b) }
    }
    pub fn min(a: Raw, b: Raw) -> Raw {
        unsafe { _mm256_min_pd(a, b) }
    }
    pub fn floor(a: Raw) -> Raw {
        unsafe { _mm256_floor_pd(a) }
    }
    pub fn below(a: Raw, b: Raw, yes: Raw, no: Raw) -> Raw {
        unsafe { _mm256_blendv_pd(no, yes, _mm256_cmp_pd::<_CMP_LT_OQ>(a, b)) }
    }
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod chip {
    use std::arch::wasm32::*;

    pub type Raw = v128;
    pub const WIDE: usize = 2;

    pub unsafe fn load(p: *const f64) -> Raw {
        unsafe { v128_load(p as *const v128) }
    }
    pub unsafe fn store(p: *mut f64, v: Raw) {
        unsafe { v128_store(p as *mut v128, v) }
    }
    pub fn all(x: f64) -> Raw {
        f64x2_splat(x)
    }
    pub fn add(a: Raw, b: Raw) -> Raw {
        f64x2_add(a, b)
    }
    pub fn sub(a: Raw, b: Raw) -> Raw {
        f64x2_sub(a, b)
    }
    pub fn mul(a: Raw, b: Raw) -> Raw {
        f64x2_mul(a, b)
    }
    pub fn fmadd(a: Raw, b: Raw, c: Raw) -> Raw {
        f64x2_add(f64x2_mul(a, b), c)
    }
    pub fn div(a: Raw, b: Raw) -> Raw {
        f64x2_div(a, b)
    }
    pub fn max(a: Raw, b: Raw) -> Raw {
        f64x2_pmax(b, a)
    }
    pub fn min(a: Raw, b: Raw) -> Raw {
        f64x2_pmin(b, a)
    }
    pub fn floor(a: Raw) -> Raw {
        f64x2_floor(a)
    }
    pub fn below(a: Raw, b: Raw, yes: Raw, no: Raw) -> Raw {
        v128_bitselect(yes, no, f64x2_lt(a, b))
    }
}

#[cfg(not(any(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "fma"), all(target_arch = "wasm32", target_feature = "simd128"))))]
mod chip {
    pub type Raw = f64;
    pub const WIDE: usize = 1;

    pub unsafe fn load(p: *const f64) -> Raw {
        unsafe { *p }
    }
    pub unsafe fn store(p: *mut f64, v: Raw) {
        unsafe { *p = v }
    }
    pub fn all(x: f64) -> Raw {
        x
    }
    pub fn add(a: Raw, b: Raw) -> Raw {
        a + b
    }
    pub fn sub(a: Raw, b: Raw) -> Raw {
        a - b
    }
    pub fn mul(a: Raw, b: Raw) -> Raw {
        a * b
    }
    pub fn fmadd(a: Raw, b: Raw, c: Raw) -> Raw {
        a.mul_add(b, c)
    }
    pub fn div(a: Raw, b: Raw) -> Raw {
        a / b
    }
    pub fn max(a: Raw, b: Raw) -> Raw {
        a.max(b)
    }
    pub fn min(a: Raw, b: Raw) -> Raw {
        a.min(b)
    }
    pub fn floor(a: Raw) -> Raw {
        a.floor()
    }
    pub fn below(a: Raw, b: Raw, yes: Raw, no: Raw) -> Raw {
        if a < b { yes } else { no }
    }
}

pub const WIDE: usize = chip::WIDE;

#[derive(Clone, Copy)]
pub struct Many(chip::Raw);

impl Many {
    #[inline(always)]
    pub fn all(x: f64) -> Many {
        Many(chip::all(x))
    }

    #[inline(always)]
    pub unsafe fn read_ptr(from: *const f64, i: usize) -> Many {
        Many(unsafe { chip::load(from.add(i)) })
    }

    #[inline(always)]
    pub unsafe fn write_ptr(self, to: *mut f64, i: usize) {
        unsafe { chip::store(to.add(i), self.0) }
    }

    #[inline(always)]
    pub fn fmadd(self, b: Many, c: Many) -> Many {
        Many(chip::fmadd(self.0, b.0, c.0))
    }

    #[inline(always)]
    pub fn read(from: &[f64], i: usize) -> Many {
        assert!(i + WIDE <= from.len());
        Many(unsafe { chip::load(from.as_ptr().add(i)) })
    }

    #[inline(always)]
    pub fn write(self, to: &mut [f64], i: usize) {
        assert!(i + WIDE <= to.len());
        unsafe { chip::store(to.as_mut_ptr().add(i), self.0) }
    }

    #[inline(always)]
    pub fn max(self, o: Many) -> Many {
        Many(chip::max(self.0, o.0))
    }

    #[inline(always)]
    pub fn min(self, o: Many) -> Many {
        Many(chip::min(self.0, o.0))
    }

    #[inline(always)]
    pub fn floor(self) -> Many {
        Many(chip::floor(self.0))
    }

    #[inline(always)]
    pub fn part(self) -> Many {
        self.min(Many::all(1.0)).max(Many::all(0.0))
    }

    #[inline(always)]
    pub fn below(self, limit: Many, yes: Many, no: Many) -> Many {
        Many(chip::below(self.0, limit.0, yes.0, no.0))
    }
}

macro_rules! math {
    ($name:ident, $call:ident) => {
        impl $name for Many {
            type Output = Many;
            #[inline(always)]
            fn $call(self, o: Many) -> Many {
                Many(chip::$call(self.0, o.0))
            }
        }
    };
}
math!(Add, add);
math!(Sub, sub);
math!(Mul, mul);
math!(Div, div);

pub fn add_to(to: &mut [f64], more: &[f64]) {
    let n = to.len();
    assert!(n.is_multiple_of(WIDE) && more.len() >= n);
    let (tp, mp) = (to.as_mut_ptr(), more.as_ptr());
    for i in (0..n).step_by(WIDE) {
        unsafe { (Many::read_ptr(tp, i) + Many::read_ptr(mp, i)).write_ptr(tp, i) };
    }
}

pub fn add_times(to: &mut [f64], more: &[f64], k: f64) {
    let n = to.len();
    assert!(n.is_multiple_of(WIDE) && more.len() >= n);
    let k = Many::all(k);
    let (tp, mp) = (to.as_mut_ptr(), more.as_ptr());
    for i in (0..n).step_by(WIDE) {
        unsafe { Many::read_ptr(mp, i).fmadd(k, Many::read_ptr(tp, i)).write_ptr(tp, i) };
    }
}

pub fn sum(of: &[f64]) -> f64 {
    let n = of.len();
    assert!(n.is_multiple_of(WIDE));
    let p = of.as_ptr();
    let mut s = Many::all(0.0);
    for i in (0..n).step_by(WIDE) {
        s = s + unsafe { Many::read_ptr(p, i) };
    }
    let mut parts = [0.0; WIDE];
    s.write(&mut parts, 0);
    parts.iter().sum()
}
