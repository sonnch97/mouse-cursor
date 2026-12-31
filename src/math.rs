use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l < 1e-6 {
            v3(1.0, 0.0, 0.0)
        } else {
            self * (1.0 / l)
        }
    }
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self + (o - self) * t
    }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// Hệ số tiến về đích trong `dt` giây với tốc độ `rate`, không phụ thuộc FPS.
pub fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
pub fn wrap_pi(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut x = (a + PI) % TAU;
    if x < 0.0 {
        x += TAU;
    }
    x - PI
}

/// Bốn số f32 tính cùng lúc. Trên x86-64 dùng SSE2 (máy nào cũng có), nơi khác dùng mảng thường.
#[cfg(target_arch = "x86_64")]
mod simd {
    use super::*;
    use core::arch::x86_64::*;
    #[derive(Clone, Copy)]
    pub struct F4(__m128);
    // SSE2 là tập lệnh nền của x86-64 nên các lệnh dưới luôn dùng được.
    impl F4 {
        #[inline(always)]
        pub fn s(x: f32) -> F4 {
            F4(unsafe { _mm_set1_ps(x) })
        }
        #[inline(always)]
        pub fn new(v: [f32; 4]) -> F4 {
            F4(unsafe { _mm_loadu_ps(v.as_ptr()) })
        }
        #[inline(always)]
        pub fn arr(self) -> [f32; 4] {
            let mut v = [0.0; 4];
            unsafe { _mm_storeu_ps(v.as_mut_ptr(), self.0) };
            v
        }
        #[inline(always)]
        pub fn min(self, o: F4) -> F4 {
            F4(unsafe { _mm_min_ps(self.0, o.0) })
        }
        #[inline(always)]
        pub fn max(self, o: F4) -> F4 {
            F4(unsafe { _mm_max_ps(self.0, o.0) })
        }
        #[inline(always)]
        pub fn sqrt(self) -> F4 {
            F4(unsafe { _mm_sqrt_ps(self.0) })
        }
        #[inline(always)]
        pub fn abs(self) -> F4 {
            F4(unsafe { _mm_andnot_ps(_mm_set1_ps(-0.0), self.0) })
        }
        #[inline(always)]
        pub fn recip(self) -> F4 {
            F4(unsafe { _mm_div_ps(_mm_set1_ps(1.0), self.0) })
        }
    }
    impl Add for F4 {
        type Output = F4;
        #[inline(always)]
        fn add(self, o: F4) -> F4 {
            F4(unsafe { _mm_add_ps(self.0, o.0) })
        }
    }
    impl Sub for F4 {
        type Output = F4;
        #[inline(always)]
        fn sub(self, o: F4) -> F4 {
            F4(unsafe { _mm_sub_ps(self.0, o.0) })
        }
    }
    impl Mul for F4 {
        type Output = F4;
        #[inline(always)]
        fn mul(self, o: F4) -> F4 {
            F4(unsafe { _mm_mul_ps(self.0, o.0) })
        }
    }
}

#[cfg(not(target_arch = "x86_64"))]
mod simd {
    use super::*;
    #[derive(Clone, Copy)]
    pub struct F4([f32; 4]);
    impl F4 {
        fn z(self, o: F4, f: impl Fn(f32, f32) -> f32) -> F4 {
            F4(std::array::from_fn(|i| f(self.0[i], o.0[i])))
        }
        pub fn s(x: f32) -> F4 {
            F4([x; 4])
        }
        pub fn new(v: [f32; 4]) -> F4 {
            F4(v)
        }
        pub fn arr(self) -> [f32; 4] {
            self.0
        }
        pub fn min(self, o: F4) -> F4 {
            self.z(o, f32::min)
        }
        pub fn max(self, o: F4) -> F4 {
            self.z(o, f32::max)
        }
        pub fn sqrt(self) -> F4 {
            F4(self.0.map(f32::sqrt))
        }
        pub fn abs(self) -> F4 {
            F4(self.0.map(f32::abs))
        }
        pub fn recip(self) -> F4 {
            F4(self.0.map(f32::recip))
        }
    }
    impl Add for F4 {
        type Output = F4;
        fn add(self, o: F4) -> F4 {
            self.z(o, |a, b| a + b)
        }
    }
    impl Sub for F4 {
        type Output = F4;
        fn sub(self, o: F4) -> F4 {
            self.z(o, |a, b| a - b)
        }
    }
    impl Mul for F4 {
        type Output = F4;
        fn mul(self, o: F4) -> F4 {
            self.z(o, |a, b| a * b)
        }
    }
}
pub use simd::F4;
