//! Signal processing: FFT, windows, filters, a small spectrum plot. Plain floating point work.

use std::f64::consts::{PI, SQRT_2, TAU};
use std::ops::{Add, Mul, MulAssign, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Complex<T> {
    re: T,
    im: T,
}

impl<T: Add<Output = T>> Add for Complex<T> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Complex { re: self.re + o.re, im: self.im + o.im }
    }
}
impl<T: Sub<Output = T>> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Complex { re: self.re - o.re, im: self.im - o.im }
    }
}
impl<T> Mul for Complex<T>
where
    T: Copy + Mul<Output = T> + Add<Output = T> + Sub<Output = T>,
{
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Complex { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}
impl<T: Copy + Mul<Output = T>> Mul<T> for Complex<T> {
    type Output = Self;
    fn mul(self, k: T) -> Self {
        Complex { re: self.re * k, im: self.im * k }
    }
}
impl<T: Copy> MulAssign<T> for Complex<T>
where
    Complex<T>: Mul<T, Output = Complex<T>>,
{
    fn mul_assign(&mut self, k: T) {
        *self = *self * k;
    }
}
impl<T: Neg<Output = T>> Complex<T> {
    fn conj(self) -> Self {
        Complex { re: self.re, im: -self.im }
    }
}

type C64 = Complex<f64>;

impl C64 {
    fn polar(r: f64, theta: f64) -> Self {
        let (s, c) = theta.sin_cos();
        Complex { re: r * c, im: r * s }
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
}

impl From<f64> for C64 {
    fn from(re: f64) -> Self {
        Complex { re, im: 0.0 }
    }
}

fn fft(buf: &mut [C64], inverse: bool) {
    let n = buf.len();
    assert!(n.is_power_of_two(), "length {n} is not a power of two");
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = if bits == 0 { 0 } else { i.reverse_bits() >> (usize::BITS - bits) };
        if i < j {
            buf.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= n {
        let twiddles: Vec<C64> = (0..len / 2).map(|k| C64::polar(1.0, sign * TAU * k as f64 / len as f64)).collect();
        for block in buf.chunks_exact_mut(len) {
            let (lo, hi) = block.split_at_mut(len / 2);
            for ((a, b), &w) in lo.iter_mut().zip(hi).zip(&twiddles) {
                let t = *b * w;
                (*a, *b) = (*a + t, *a - t);
            }
        }
        len <<= 1;
    }
    if inverse {
        buf.iter_mut().for_each(|x| *x *= 1.0 / n as f64);
    }
}

fn naive_dft(x: &[C64]) -> Vec<C64> {
    let n = x.len();
    (0..n)
        .map(|k| {
            x.iter()
                .enumerate()
                .map(|(t, &v)| v * C64::polar(1.0, -TAU * ((k * t) % n) as f64 / n as f64))
                .fold(C64::default(), Add::add)
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Window {
    Rect,
    Hann,
    Hamming,
    Blackman,
    Kaiser(f64),
}

impl Window {
    fn at(self, i: usize, n: usize) -> f64 {
        let x = i as f64 / (n - 1) as f64;
        match self {
            Window::Rect => 1.0,
            Window::Hann => 0.5 - 0.5 * (TAU * x).cos(),
            Window::Hamming => 0.54 - 0.46 * (TAU * x).cos(),
            Window::Blackman => 0.42 - 0.5 * (TAU * x).cos() + 0.08 * (2.0 * TAU * x).cos(),
            Window::Kaiser(beta) => bessel_i0(beta * (1.0 - (2.0 * x - 1.0).powi(2)).max(0.0).sqrt()) / bessel_i0(beta),
        }
    }
}

fn bessel_i0(x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1.. {
        term *= (x / (2 * k) as f64).powi(2);
        sum += term;
        if term < sum * f64::EPSILON {
            break;
        }
    }
    sum
}

/// Direct form II transposed biquad.
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    fn low_pass(rate: f64, cutoff: f64, q: f64) -> Self {
        let w = TAU * cutoff / rate;
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        let b1 = 1.0 - w.cos();
        Biquad { b: [b1 / 2.0 / a0, b1 / a0, b1 / 2.0 / a0], a: [-2.0 * w.cos() / a0, (1.0 - alpha) / a0], z: [0.0; 2] }
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

fn decibel(x: f64) -> f64 {
    20.0 * x.log10()
}

fn spectrum(signal: &[f64], window: Window) -> Vec<f64> {
    let n = signal.len();
    let mut buf: Vec<C64> = signal.iter().enumerate().map(|(i, &x)| C64::from(x * window.at(i, n))).collect();
    fft(&mut buf, false);
    let gain: f64 = (0..n).map(|i| window.at(i, n)).sum::<f64>() / 2.0;
    buf[..n / 2].iter().map(|c| c.abs() / gain).collect()
}

fn peaks(mags: &[f64], floor: f64) -> Vec<(usize, f64)> {
    let mut found: Vec<(usize, f64)> = mags
        .windows(3)
        .enumerate()
        .filter(|(_, w)| w[1] > w[0] && w[1] >= w[2] && w[1] > floor)
        .map(|(i, w)| (i + 1, w[1]))
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found
}

fn stats(x: &[f32]) -> (f32, f32, f32) {
    let n = x.len() as f32;
    let mean = x.iter().sum::<f32>() / n;
    let var = x.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    (mean, var.sqrt(), peak)
}

fn quantize(x: f64) -> i16 {
    (x * 32767.0).round() as i16
}

fn main() {
    const N: usize = 256;
    let rate = 8000.0;
    let tone = |f: f64, amp: f64| move |i: usize| amp * (TAU * f * i as f64 / rate).sin();
    let (a, b, c) = (tone(1000.0, 1.0), tone(2093.75, 0.25), tone(3500.0, 0.05));
    let signal: Vec<f64> = (0..N).map(|i| a(i) + b(i) + c(i)).collect();

    let input: Vec<C64> = signal.iter().take(32).copied().map(C64::from).collect();
    let mut fast = input.clone();
    fft(&mut fast, false);
    let worst = naive_dft(&input).iter().zip(&fast).map(|(&x, &y)| (x - y).abs()).fold(0.0, f64::max);
    println!("fft matches dft: {}", worst < 1e-12);
    fft(&mut fast, true);
    println!("inverse restores: {}", fast.iter().zip(&input).all(|(x, y)| (*x - *y).abs() < 1e-14));

    let mut tiny = [1.0, 2.0, 3.0, 4.0].map(C64::from);
    fft(&mut tiny, false);
    for c in tiny {
        println!("  {:+.3}{:+.3}i  |{:.4}|  {:>8.2} deg  conj {:?}", c.re, c.im, c.abs(), c.arg().to_degrees(), c.conj().im == -c.im);
    }

    for w in [Window::Rect, Window::Hann, Window::Hamming, Window::Blackman, Window::Kaiser(8.6)] {
        let s = spectrum(&signal, w);
        let p: Vec<String> = peaks(&s, 0.02)
            .iter()
            .take(3)
            .map(|&(bin, m)| format!("{:.1} Hz {:+.2} dB", bin as f64 * rate / N as f64, decibel(m)))
            .collect();
        println!("{w:?}: {}", p.join(", "));
    }

    let s = spectrum(&signal, Window::Hann);
    for row in (0..8).rev() {
        let level = -10.0 * (8 - row) as f64;
        let bars: String = s.chunks(2).map(|c| if decibel(c.iter().cloned().fold(1e-9, f64::max)) > level { '█' } else { ' ' }).collect();
        println!("{level:>6.0} |{}", bars.trim_end());
    }

    let mut chain = [Biquad::low_pass(rate, 1500.0, 0.541), Biquad::low_pass(rate, 1500.0, 1.307)];
    for f in [100.0, 1000.0, 1500.0, 3000.0] {
        chain.iter_mut().for_each(|s| s.z = [0.0; 2]);
        let src = tone(f, 1.0);
        let out: Vec<f64> = (0..2000).map(|i| chain.iter_mut().fold(src(i), |x, stage| stage.process(x))).collect();
        let rms = (out[1000..].iter().map(|x| x * x).sum::<f64>() / 1000.0).sqrt();
        println!("low pass at {f:>4} Hz: {:>7.2} dB", decibel(rms * SQRT_2));
    }

    let pcm: Vec<i16> = [0.0, 0.5, 1.0, -1.0, 1.5, -2.0, f64::NAN, 1e-5, -0.99999].iter().map(|&x| quantize(x)).collect();
    println!("{pcm:?}");
    let floats: Vec<f32> = signal.iter().map(|&x| quantize(x / 2.0) as f32 / 32768.0).collect();
    let (mean, dev, peak) = stats(&floats);
    println!("mean {mean:.6} dev {dev:.5} peak {peak}");
    println!("{:?} {:?} {:e} {:.3e}", 0.1f32 + 0.2f32, 0.1 + 0.2, PI * 1e-9, 123456.789f32);
    println!("{:?} {:?} {:?} {}", f64::MAX, f32::MIN_POSITIVE, 1e21, 1e15 as f32);
    println!("{:?}", [2.5f64, -2.5, 3.5, 0.49999999999999994].map(|x| (x.round(), x.round_ties_even(), x.trunc(), x.fract())));

    let mut bad = vec![C64::default(); 12];
    fft(&mut bad, false);
}
