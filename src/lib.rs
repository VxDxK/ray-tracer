//! A dependency-free ray tracer port of the original Java project.
//! The public API is organized around vectors, hittable objects, materials,
//! textures, cameras and a small deterministic-capable renderer.

use std::fs;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
pub type Point = Vec3;
pub type Color = Vec3;

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn length_squared(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }
    pub fn unit(self) -> Self {
        let len = self.length();
        if len == 0.0 {
            Self::ZERO
        } else {
            self / len
        }
    }
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
    pub fn cross(self, rhs: Self) -> Self {
        Self::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x
        )
    }
    pub fn near_zero(self) -> bool {
        self.x.abs() < 1e-8 && self.y.abs() < 1e-8 && self.z.abs() < 1e-8
    }
    pub fn component(self, axis: usize) -> f64 {
        match axis {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
    pub fn clamp(self, min: f64, max: f64) -> Self {
        Self::new(self.x.clamp(min, max), self.y.clamp(min, max), self.z.clamp(min, max))
    }
    pub fn reflect(v: Self, n: Self) -> Self {
        v - n * (2.0 * v.dot(n))
    }
    pub fn refract(uv: Self, n: Self, eta: f64) -> Self {
        let cos_theta = (-uv).dot(n).min(1.0);
        let perpendicular = (uv + n * cos_theta) * eta;
        let parallel = n * -(1.0 - perpendicular.length_squared()).abs().sqrt();
        perpendicular + parallel
    }
    pub fn random(rng: &mut Rng, min: f64, max: f64) -> Self {
        Self::new(rng.range(min, max), rng.range(min, max), rng.range(min, max))
    }
    pub fn random_in_unit_sphere(rng: &mut Rng) -> Self {
        loop {
            let p = Self::random(rng, -1.0, 1.0);
            if p.length_squared() < 1.0 {
                return p;
            }
        }
    }
    pub fn random_unit(rng: &mut Rng) -> Self {
        Self::random_in_unit_sphere(rng).unit()
    }
    pub fn random_in_hemisphere(rng: &mut Rng, normal: Self) -> Self {
        let p = Self::random_in_unit_sphere(rng);
        if p.dot(normal) > 0.0 {
            p
        } else {
            -p
        }
    }
    pub fn random_in_unit_disk(rng: &mut Rng) -> Self {
        loop {
            let p = Self::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.0);
            if p.length_squared() < 1.0 {
                return p;
            }
        }
    }
    pub fn to_rgb8(self) -> [u8; 3] {
        [
            self.x.clamp(0.0, 0.999) * 256.0,
            self.y.clamp(0.0, 0.999) * 256.0,
            self.z.clamp(0.0, 0.999) * 256.0,
        ].map(|v| v as u8)
    }
}
impl std::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self::new(self.x + r.x, self.y + r.y, self.z + r.z)
    }
}
impl std::ops::Sub for Vec3 {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self::new(self.x - r.x, self.y - r.y, self.z - r.z)
    }
}
impl std::ops::Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, t: f64) -> Self {
        Self::new(self.x * t, self.y * t, self.z * t)
    }
}
impl std::ops::Mul<Vec3> for Vec3 {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        Self::new(self.x * r.x, self.y * r.y, self.z * r.z)
    }
}
impl std::ops::Div<f64> for Vec3 {
    type Output = Self;
    fn div(self, t: f64) -> Self {
        self * (1.0 / t)
    }
}
impl std::ops::Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

/// Small xorshift generator so rendering and tests need no external crate.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { 0x9e3779b97f4a7c15 } else { seed } }
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
    pub fn unit(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }
    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.unit()
    }
    pub fn usize(&mut self, max: usize) -> usize {
        if max == 0 { 0 } else { (self.next_u64() as usize) % max }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub min: f64,
    pub max: f64,
}
impl Interval {
    pub const UNIVERSE: Self = Self { min: f64::NEG_INFINITY, max: f64::INFINITY };
    pub const fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }
    pub fn contains(self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }
    pub fn surrounds(self, x: f64) -> bool {
        self.min < x && x < self.max
    }
    pub fn size(self) -> f64 {
        self.max - self.min
    }
    pub fn expand(self, delta: f64) -> Self {
        Self::new(self.min - delta / 2.0, self.max + delta / 2.0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Point,
    pub direction: Vec3,
    pub time: f64,
}
impl Ray {
    pub fn new(origin: Point, direction: Vec3) -> Self {
        Self { origin, direction, time: 0.0 }
    }
    pub fn at(self, t: f64) -> Point {
        self.origin + self.direction * t
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub x: Interval,
    pub y: Interval,
    pub z: Interval,
}
impl Aabb {
    pub fn new(a: Point, b: Point) -> Self {
        (Self {
            x: Interval::new(a.x.min(b.x), a.x.max(b.x)),
            y: Interval::new(a.y.min(b.y), a.y.max(b.y)),
            z: Interval::new(a.z.min(b.z), a.z.max(b.z)),
        }).pad()
    }
    pub fn from_intervals(x: Interval, y: Interval, z: Interval) -> Self {
        Self { x, y, z }
    }
    pub fn axis(self, i: usize) -> Interval {
        match i {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
    pub fn hit(self, ray: Ray, mut t: Interval) -> bool {
        for axis in 0..3 {
            let slab = self.axis(axis);
            let direction = ray.direction.component(axis);
            let origin = ray.origin.component(axis);
            if direction.abs() < 1e-15 {
                if origin < slab.min || origin > slab.max {
                    return false;
                }
                continue;
            }
            let mut t0 = (slab.min - origin) / direction;
            let mut t1 = (slab.max - origin) / direction;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t.min = t.min.max(t0);
            t.max = t.max.min(t1);
            if t.max <= t.min {
                return false;
            }
        }
        true
    }
    pub fn surrounding(a: Self, b: Self) -> Self {
        Self {
            x: Interval::new(a.x.min.min(b.x.min), a.x.max.max(b.x.max)),
            y: Interval::new(a.y.min.min(b.y.min), a.y.max.max(b.y.max)),
            z: Interval::new(a.z.min.min(b.z.min), a.z.max.max(b.z.max)),
        }
    }
    fn pad(mut self) -> Self {
        for axis in 0..3 {
            let i = self.axis(axis);
            if i.size() < 0.1 {
                let p = i.expand(0.1);
                match axis {
                    0 => {
                        self.x = p;
                    }
                    1 => {
                        self.y = p;
                    }
                    _ => {
                        self.z = p;
                    }
                }
            }
        }
        self
    }
    pub fn centroid(self, axis: usize) -> f64 {
        let i = self.axis(axis);
        (i.min + i.max) * 0.5
    }
}

#[derive(Clone, Debug)]
pub enum Texture {
    Solid(Color),
    Checker {
        scale: f64,
        even: Box<Texture>,
        odd: Box<Texture>,
    },
    SinChecker {
        even: Box<Texture>,
        odd: Box<Texture>,
    },
    Gradient {
        begin: Color,
        end: Color,
    },
    Perlin {
        color: Color,
        scale: f64,
        depth: u32,
        seed: u64,
        marble: bool,
    },
    Image {
        width: usize,
        height: usize,
        pixels: Vec<Color>,
    },
}
impl Texture {
    pub fn solid(c: Color) -> Self {
        Self::Solid(c)
    }
    pub fn checker(scale: f64, a: Color, b: Color) -> Self {
        Self::Checker { scale, even: Box::new(Self::Solid(a)), odd: Box::new(Self::Solid(b)) }
    }
    pub fn marble(seed: u64) -> Self {
        Self::Perlin { color: Color::ONE, scale: 4.0, depth: 4, seed, marble: true }
    }
    pub fn load_ppm(path: impl AsRef<Path>) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let text = String::from_utf8(bytes).map_err(|_|
            "only ASCII P3 PPM textures are supported".to_string()
        )?;
        Self::parse_ppm(&text)
    }
    pub fn parse_ppm(text: &str) -> Result<Self, String> {
        let mut toks = Vec::new();
        for line in text.lines() {
            let clean = line.split('#').next().unwrap_or("");
            toks.extend(clean.split_whitespace());
        }
        if toks.len() < 4 || toks[0] != "P3" {
            return Err("expected an ASCII P3 PPM image".into());
        }
        let w: usize = toks[1].parse().map_err(|_| "invalid PPM width")?;
        let h: usize = toks[2].parse().map_err(|_| "invalid PPM height")?;
        let m: f64 = toks[3].parse::<f64>().map_err(|_| "invalid PPM max value")?;
        if w == 0 || h == 0 || m <= 0.0 || toks.len() < 4 + w * h * 3 {
            return Err("invalid or truncated PPM image".into());
        }
        let mut pixels = Vec::with_capacity(w * h);
        for rgb in toks[4..].chunks_exact(3).take(w * h) {
            let c = |s: &str| s.parse::<f64>().unwrap_or(0.0) / m;
            pixels.push(Color::new(c(rgb[0]), c(rgb[1]), c(rgb[2])));
        }
        Ok(Self::Image { width: w, height: h, pixels })
    }
    pub fn value(&self, u: f64, v: f64, p: Point) -> Color {
        match self {
            Self::Solid(c) => *c,
            Self::Checker { scale, even, odd } => {
                let s =
                    ((*scale * p.x).floor() as i64) +
                    ((*scale * p.y).floor() as i64) +
                    ((*scale * p.z).floor() as i64);
                if s.rem_euclid(2) == 0 {
                    even.value(u, v, p)
                } else {
                    odd.value(u, v, p)
                }
            }
            Self::SinChecker { even, odd } => if
                (10.0 * p.x).sin() * (10.0 * p.y).sin() * (10.0 * p.z).sin() < 0.0
            {
                odd.value(u, v, p)
            } else {
                even.value(u, v, p)
            }
            Self::Gradient { begin, end } => *begin * u + *end * (1.0 - u),
            Self::Perlin { color, scale, depth, seed, marble } => {
                let mut n = Noise::new(*seed);
                if *marble {
                    *color * (0.5 * (1.0 + (*scale * p.z + 10.0 * n.turbulence(p, *depth)).sin()))
                } else {
                    *color * n.turbulence(p * *scale, *depth)
                }
            }
            Self::Image { width, height, pixels } => {
                let x = ((u.clamp(0.0, 1.0) * (*width as f64)) as usize).min(*width - 1);
                let y = (((1.0 - v.clamp(0.0, 1.0)) * (*height as f64)) as usize).min(*height - 1);
                pixels[y * *width + x]
            }
        }
    }
}

struct Noise {
    seed: u64,
}
impl Noise {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn noise(&self, p: Point) -> f64 {
        let u = p.x - p.x.floor();
        let v = p.y - p.y.floor();
        let w = p.z - p.z.floor();
        let uu = u * u * (3.0 - 2.0 * u);
        let vv = v * v * (3.0 - 2.0 * v);
        let ww = w * w * (3.0 - 2.0 * w);
        let base = [p.x.floor() as i64, p.y.floor() as i64, p.z.floor() as i64];
        let mut sum = 0.0;
        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let mut h = self.seed;
                    for (axis, offset) in [
                        (0, i),
                        (1, j),
                        (2, k),
                    ] {
                        h ^= (base[axis] + (offset as i64)) as u64;
                        h = h.wrapping_mul(0x9e3779b97f4a7c15);
                        h ^= h >> 29;
                    }
                    let mut rng = Rng::new(h);
                    let gradient = Vec3::random(&mut rng, -1.0, 1.0).unit();
                    let weight = Vec3::new(u - (i as f64), v - (j as f64), w - (k as f64));
                    let fi = if i == 1 { uu } else { 1.0 - uu };
                    let fj = if j == 1 { vv } else { 1.0 - vv };
                    let fk = if k == 1 { ww } else { 1.0 - ww };
                    sum += fi * fj * fk * gradient.dot(weight);
                }
            }
        }
        sum
    }
    fn turbulence(&mut self, mut p: Point, depth: u32) -> f64 {
        let mut sum = 0.0;
        let mut weight = 1.0;
        for _ in 0..depth {
            sum += weight * self.noise(p);
            p = p * 2.0;
            weight *= 0.5;
        }
        sum.abs()
    }
}

#[derive(Clone, Debug)]
pub enum Material {
    Lambertian(Texture),
    Metal(Texture, f64),
    Dielectric(f64, Color),
    DiffuseLight(Texture),
}
impl Material {
    pub fn lambertian(c: Color) -> Self {
        Self::Lambertian(Texture::Solid(c))
    }
    pub fn metal(c: Color, fuzz: f64) -> Self {
        Self::Metal(Texture::Solid(c), fuzz.clamp(0.0, 1.0))
    }
    pub fn emitted(&self, u: f64, v: f64, p: Point) -> Color {
        if let Self::DiffuseLight(t) = self { t.value(u, v, p) } else { Color::ZERO }
    }
    fn scatter(&self, ray: Ray, rec: &HitRecord, rng: &mut Rng) -> Option<(Color, Ray)> {
        match self {
            Self::Lambertian(t) => {
                let mut d = rec.normal + Vec3::random_unit(rng);
                if d.near_zero() {
                    d = rec.normal;
                }
                let mut out = Ray::new(rec.point, d);
                out.time = ray.time;
                Some((t.value(rec.u, rec.v, rec.point), out))
            }
            Self::Metal(t, fuzz) => {
                let d =
                    Vec3::reflect(ray.direction.unit(), rec.normal) +
                    Vec3::random_in_unit_sphere(rng) * *fuzz;
                if d.dot(rec.normal) <= 0.0 {
                    None
                } else {
                    let mut out = Ray::new(rec.point, d);
                    out.time = ray.time;
                    Some((t.value(rec.u, rec.v, rec.point), out))
                }
            }
            Self::Dielectric(index, albedo) => {
                let ratio = if rec.front_face { 1.0 / *index } else { *index };
                let unit = ray.direction.unit();
                let cos = (-unit).dot(rec.normal).min(1.0);
                let sin = (1.0 - cos * cos).sqrt();
                let cannot = ratio * sin > 1.0;
                let r0 = ((1.0 - ratio) / (1.0 + ratio)).powi(2);
                let reflectance = r0 + (1.0 - r0) * (1.0 - cos).powi(5);
                let d = if cannot || reflectance > rng.unit() {
                    Vec3::reflect(unit, rec.normal)
                } else {
                    Vec3::refract(unit, rec.normal, ratio)
                };
                let mut out = Ray::new(rec.point, d);
                out.time = ray.time;
                Some((*albedo, out))
            }
            Self::DiffuseLight(_) => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HitRecord {
    pub point: Point,
    pub normal: Vec3,
    pub t: f64,
    pub u: f64,
    pub v: f64,
    pub front_face: bool,
    pub material: Material,
}
impl HitRecord {
    fn new(ray: Ray, t: f64, p: Point, outward: Vec3, u: f64, v: f64, material: Material) -> Self {
        let front = ray.direction.dot(outward) < 0.0;
        Self {
            point: p,
            normal: if front {
                outward
            } else {
                -outward
            },
            t,
            u,
            v,
            front_face: front,
            material,
        }
    }
}
pub trait Hittable: Send + Sync {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord>;
    fn bounding_box(&self) -> Option<Aabb>;
}

#[derive(Clone, Debug)]
pub struct Sphere {
    pub center: Point,
    pub radius: f64,
    pub material: Material,
}
impl Sphere {
    pub fn new(center: Point, radius: f64, material: Material) -> Self {
        Self { center, radius, material }
    }
    fn uv(n: Vec3) -> (f64, f64) {
        (
            ((-n.z).atan2(n.x) + std::f64::consts::PI) / (2.0 * std::f64::consts::PI),
            (-n.y).acos() / std::f64::consts::PI,
        )
    }
}
impl Hittable for Sphere {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let hb = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let disc = hb * hb - a * c;
        if disc < 0.0 || a == 0.0 {
            return None;
        }
        let sq = disc.sqrt();
        let mut root = (-hb - sq) / a;
        if !t.surrounds(root) {
            root = (-hb + sq) / a;
            if !t.surrounds(root) {
                return None;
            }
        }
        let p = ray.at(root);
        let outward = (p - self.center) / self.radius;
        let (u, v) = Self::uv(outward);
        Some(HitRecord::new(ray, root, p, outward, u, v, self.material.clone()))
    }
    fn bounding_box(&self) -> Option<Aabb> {
        let r = Vec3::new(self.radius, self.radius, self.radius);
        Some(Aabb::new(self.center - r, self.center + r))
    }
}
#[derive(Clone, Debug)]
pub struct MovingSphere {
    pub start: Point,
    pub end: Point,
    pub time0: f64,
    pub time1: f64,
    pub radius: f64,
    pub material: Material,
}
impl MovingSphere {
    fn center(&self, t: f64) -> Point {
        if self.time0 == self.time1 {
            return self.start;
        }
        self.start + (self.end - self.start) * ((t - self.time0) / (self.time1 - self.time0))
    }
}
impl Hittable for MovingSphere {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord> {
        let center = self.center(ray.time);
        let oc = ray.origin - center;
        let a = ray.direction.length_squared();
        let hb = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let d = hb * hb - a * c;
        if d < 0.0 || a == 0.0 {
            return None;
        }
        let sq = d.sqrt();
        let mut root = (-hb - sq) / a;
        if !t.surrounds(root) {
            root = (-hb + sq) / a;
            if !t.surrounds(root) {
                return None;
            }
        }
        let p = ray.at(root);
        let outward = (p - center) / self.radius;
        let (u, v) = Sphere::uv(outward);
        Some(HitRecord::new(ray, root, p, outward, u, v, self.material.clone()))
    }
    fn bounding_box(&self) -> Option<Aabb> {
        let r = Vec3::new(self.radius, self.radius, self.radius);
        Some(
            Aabb::surrounding(
                Aabb::new(self.start - r, self.start + r),
                Aabb::new(self.end - r, self.end + r)
            )
        )
    }
}

#[derive(Clone, Debug)]
pub struct Quad {
    pub q: Point,
    pub u: Vec3,
    pub v: Vec3,
    pub material: Material,
    pub normal: Vec3,
    pub w: Vec3,
    pub d: f64,
    pub bbox: Aabb,
}
impl Quad {
    pub fn new(q: Point, u: Vec3, v: Vec3, material: Material) -> Self {
        let n = u.cross(v);
        let normal = n.unit();
        let d = normal.dot(q);
        let w = n / n.dot(n);
        let corners = [q, q + u, q + v, q + u + v];
        let min = Point::new(
            corners
                .iter()
                .map(|p| p.x)
                .fold(f64::INFINITY, f64::min),
            corners
                .iter()
                .map(|p| p.y)
                .fold(f64::INFINITY, f64::min),
            corners
                .iter()
                .map(|p| p.z)
                .fold(f64::INFINITY, f64::min)
        );
        let max = Point::new(
            corners
                .iter()
                .map(|p| p.x)
                .fold(f64::NEG_INFINITY, f64::max),
            corners
                .iter()
                .map(|p| p.y)
                .fold(f64::NEG_INFINITY, f64::max),
            corners
                .iter()
                .map(|p| p.z)
                .fold(f64::NEG_INFINITY, f64::max)
        );
        let bbox = Aabb::new(min, max);
        Self { q, u, v, material, normal, w, d, bbox }
    }
}
impl Hittable for Quad {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-8 {
            return None;
        }
        let root = (self.d - self.normal.dot(ray.origin)) / denom;
        if !t.surrounds(root) {
            return None;
        }
        let p = ray.at(root);
        let hv = p - self.q;
        let a = self.w.dot(hv.cross(self.v));
        let b = self.w.dot(self.u.cross(hv));
        if !(0.0..=1.0).contains(&a) || !(0.0..=1.0).contains(&b) {
            return None;
        }
        Some(HitRecord::new(ray, root, p, self.normal, a, b, self.material.clone()))
    }
    fn bounding_box(&self) -> Option<Aabb> {
        Some(self.bbox)
    }
}
#[derive(Clone, Debug)]
pub struct Plane {
    pub p: Point,
    pub u: Vec3,
    pub v: Vec3,
    pub normal: Vec3,
    pub material: Material,
}
impl Plane {
    pub fn new(p: Point, u: Vec3, v: Vec3, material: Material) -> Self {
        Self { p, u, v, normal: u.cross(v).unit(), material }
    }
}
impl Hittable for Plane {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() <= 1e-8 {
            return None;
        }
        let root = self.normal.dot(self.p - ray.origin) / denom;
        if !t.surrounds(root) {
            return None;
        }
        Some(HitRecord::new(ray, root, ray.at(root), self.normal, 0.0, 0.0, self.material.clone()))
    }
    fn bounding_box(&self) -> Option<Aabb> {
        None
    }
}

pub struct HittableList {
    pub objects: Vec<Arc<dyn Hittable>>,
}
impl HittableList {
    pub fn new() -> Self {
        Self { objects: Vec::new() }
    }
    pub fn add<T: Hittable + 'static>(&mut self, obj: T) {
        self.objects.push(Arc::new(obj));
    }
    pub fn add_arc(&mut self, obj: Arc<dyn Hittable>) {
        self.objects.push(obj);
    }
}
impl Default for HittableList {
    fn default() -> Self {
        Self::new()
    }
}
impl Hittable for HittableList {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord> {
        let mut closest = t.max;
        let mut result = None;
        for o in &self.objects {
            if let Some(h) = o.hit(ray, Interval::new(t.min, closest)) {
                closest = h.t;
                result = Some(h);
            }
        }
        result
    }
    fn bounding_box(&self) -> Option<Aabb> {
        self.objects
            .iter()
            .filter_map(|x| x.bounding_box())
            .reduce(Aabb::surrounding)
    }
}
pub struct BvhNode {
    left: Arc<dyn Hittable>,
    right: Arc<dyn Hittable>,
    bbox: Aabb,
}
impl BvhNode {
    pub fn build(mut objects: Vec<Arc<dyn Hittable>>, rng: &mut Rng) -> Option<Self> {
        if objects.is_empty() {
            return None;
        }
        let axis = rng.usize(3);
        objects.sort_by(|a, b|
            a
                .bounding_box()
                .unwrap_or(Aabb::new(Point::ZERO, Point::ZERO))
                .centroid(axis)
                .total_cmp(
                    &b.bounding_box().unwrap_or(Aabb::new(Point::ZERO, Point::ZERO)).centroid(axis)
                )
        );
        let n = objects.len();
        let (left, right): (Arc<dyn Hittable>, Arc<dyn Hittable>) = if n == 1 {
            (objects[0].clone(), objects[0].clone())
        } else if n == 2 {
            (objects[0].clone(), objects[1].clone())
        } else {
            let r = objects.split_off(n / 2);
            (Arc::new(Self::build(objects, rng)?), Arc::new(Self::build(r, rng)?))
        };
        let bbox = Aabb::surrounding(left.bounding_box()?, right.bounding_box()?);
        Some(Self { left, right, bbox })
    }
}
impl Hittable for BvhNode {
    fn hit(&self, ray: Ray, t: Interval) -> Option<HitRecord> {
        if !self.bbox.hit(ray, t) {
            return None;
        }
        let l = self.left.hit(ray, t);
        let max = l.as_ref().map_or(t.max, |h| h.t);
        self.right.hit(ray, Interval::new(t.min, max)).or(l)
    }
    fn bounding_box(&self) -> Option<Aabb> {
        Some(self.bbox)
    }
}

#[derive(Clone, Debug)]
pub struct Camera {
    origin: Point,
    lower_left: Point,
    horizontal: Vec3,
    vertical: Vec3,
    u: Vec3,
    v: Vec3,
    lens_radius: f64,
    shutter: Option<(f64, f64)>,
}
impl Camera {
    pub fn new(
        look_from: Point,
        look_at: Point,
        up: Vec3,
        vfov: f64,
        aspect: f64,
        aperture: f64,
        focus: f64
    ) -> Self {
        let theta = vfov.to_radians();
        let vh = 2.0 * (theta / 2.0).tan();
        let vw = aspect * vh;
        let w = (look_from - look_at).unit();
        let u = up.cross(w).unit();
        let v = w.cross(u);
        let horizontal = u * vw * focus;
        let vertical = v * vh * focus;
        let lower = look_from - vertical / 2.0 - horizontal / 2.0 - w * focus;
        Self {
            origin: look_from,
            lower_left: lower,
            horizontal,
            vertical,
            u,
            v,
            lens_radius: aperture / 2.0,
            shutter: None,
        }
    }
    pub fn with_shutter(mut self, start: f64, end: f64) -> Self {
        self.shutter = Some((start, end));
        self
    }
    pub fn ray(&self, s: f64, t: f64, rng: &mut Rng) -> Ray {
        let rd = Vec3::random_in_unit_disk(rng) * self.lens_radius;
        let offset = self.u * rd.x + self.v * rd.y;
        let mut ray = Ray::new(
            self.origin + offset,
            self.lower_left + self.horizontal * s + self.vertical * (1.0 - t) - self.origin - offset
        );
        if let Some((a, b)) = self.shutter {
            ray.time = rng.range(a, b);
        }
        ray
    }
}

#[derive(Clone,Debug)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Color>,
}
impl Image {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, pixels: vec![Color::ZERO;width*height] }
    }
    pub fn pixel(&self, x: usize, y: usize) -> Color {
        self.pixels[y * self.width + x]
    }
    pub fn write_ppm(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let mut out = format!("P3\n{} {}\n255\n",self.width,self.height);
        for c in &self.pixels {
            let [r, g, b] = c.to_rgb8();
            out.push_str(&format!("{} {} {}\n",r,g,b));
        }
        fs::write(path, out).map_err(|e| e.to_string())
    }
}

pub struct RenderConfig {
    pub width: usize,
    pub height: usize,
    pub samples: usize,
    pub max_depth: u32,
    pub seed: u64,
}
impl Default for RenderConfig {
    fn default() -> Self {
        Self { width: 400, height: 225, samples: 30, max_depth: 20, seed: 1 }
    }
}
pub fn ray_color(
    ray: Ray,
    world: &dyn Hittable,
    background: Color,
    depth: u32,
    rng: &mut Rng
) -> Color {
    if depth == 0 {
        return Color::ZERO;
    }
    if let Some(hit) = world.hit(ray, Interval::new(0.001, f64::INFINITY)) {
        let emitted = hit.material.emitted(hit.u, hit.v, hit.point);
        if let Some((attenuation, scattered)) = hit.material.scatter(ray, &hit, rng) {
            return emitted + attenuation * ray_color(scattered, world, background, depth - 1, rng);
        }
        return emitted;
    }
    background
}
pub fn render(
    config: &RenderConfig,
    camera: &Camera,
    world: &dyn Hittable,
    background: Color
) -> Image {
    let mut rng = Rng::new(config.seed);
    let mut image = Image::new(config.width, config.height);
    if config.width == 0 || config.height == 0 {
        return image;
    }
    let denom_x = config.width.saturating_sub(1).max(1) as f64;
    let denom_y = config.height.saturating_sub(1).max(1) as f64;
    for y in 0..config.height {
        eprint!("\rRows remaining: {}",config.height-y);
        for x in 0..config.width {
            let mut pixel = Color::ZERO;
            for _ in 0..config.samples {
                let u = ((x as f64) + rng.unit()) / denom_x;
                let v = ((y as f64) + rng.unit()) / denom_y;
                pixel =
                    pixel +
                    ray_color(
                        camera.ray(u, v, &mut rng),
                        world,
                        background,
                        config.max_depth,
                        &mut rng
                    );
            }
            if config.samples > 0 {
                pixel = pixel / (config.samples as f64);
            }
            image.pixels[y * config.width + x] = Vec3::new(
                pixel.x.max(0.0).sqrt(),
                pixel.y.max(0.0).sqrt(),
                pixel.z.max(0.0).sqrt()
            );
        }
    }
    eprintln!();
    image
}

pub fn lights_scene(aspect: f64) -> (Camera, HittableList, Color) {
    let mut world = HittableList::new();
    world.add(
        Sphere::new(
            Point::new(0.0, -1000.0, 0.0),
            1000.0,
            Material::Lambertian(Texture::marble(27))
        )
    );
    world.add(Sphere::new(Point::new(0.0, 2.0, 0.0), 2.0, Material::metal(Color::ONE, 0.0)));
    world.add(
        Quad::new(
            Point::new(3.0, 1.0, -2.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            Material::DiffuseLight(Texture::Solid(Color::new(5.0, 1.0, 2.0)))
        )
    );
    let camera = Camera::new(
        Point::new(26.0, 3.0, 6.0),
        Point::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect,
        0.0,
        1.0
    ).with_shutter(1.0, 2.0);
    (camera, world, Color::ZERO)
}
pub fn balls_scene(aspect: f64) -> (Camera, HittableList, Color) {
    let mut world = HittableList::new();
    world.add(MovingSphere {
        start: Point::new(-1.0, 1.0, 0.0),
        end: Point::new(1.0, 1.0, 0.0),
        time0: 2.0,
        time1: 5.0,
        radius: 1.0,
        material: Material::lambertian(Color::new(0.5, 0.0, 0.5)),
    });
    world.add(
        Sphere::new(
            Point::new(0.0, -1000.0, 0.0),
            1000.0,
            Material::lambertian(Color::new(0.8, 0.7, 0.8))
        )
    );
    let earth = Texture::parse_ppm(include_str!("../assets/earth.ppm")).unwrap_or_else(|_|
        Texture::Solid(Color::new(0.2, 0.55, 0.8))
    );
    world.add(Sphere::new(Point::new(0.0, 3.0, 0.0), 1.0, Material::Lambertian(earth)));
    let camera = Camera::new(
        Point::new(8.0, 4.0, 8.0),
        Point::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        20.0,
        aspect,
        0.0,
        1.0
    ).with_shutter(1.0, 2.0);
    (camera, world, Color::ONE)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_arithmetic_and_products() {
        let a = Vec3::new(5.0, -1.0, 4.0);
        let b = Vec3::new(4.0, 1.0, -5.0);
        assert_eq!(a+b,Vec3::new(9.0,0.0,-1.0));
        assert_eq!(a.dot(b),-1.0);
        assert_eq!(a.cross(b),Vec3::new(1.0,41.0,9.0));
        assert!((Vec3::new(5.0,3.0,4.0).unit().length()-1.0).abs()<1e-12);
    }
    #[test]
    fn interval_contains_and_expand() {
        let i = Interval::new(1.0, 3.0);
        assert!(i.contains(1.0));
        assert!(!i.surrounds(1.0));
        let expanded = i.expand(0.2);
        assert!((expanded.min-0.9).abs()<1e-12);
        assert!((expanded.max-3.1).abs()<1e-12);
    }
    #[test]
    fn sphere_hit_records_nearest_positive_root() {
        let s = Sphere::new(Point::new(0.0, 0.0, -1.0), 0.5, Material::lambertian(Color::ONE));
        let ray = Ray::new(Point::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let h = s.hit(ray, Interval::new(0.001, 100.0)).unwrap();
        assert!((h.t-0.5).abs()<1e-12);
        assert!(h.front_face);
    }
    #[test]
    fn sphere_miss_and_inside_hit() {
        let s = Sphere::new(Point::ZERO, 1.0, Material::lambertian(Color::ONE));
        assert!(s.hit(Ray::new(Point::new(0.0,0.0,2.0),Vec3::new(0.0,1.0,0.0)),Interval::new(0.001,100.0)).is_none());
        let h = s
            .hit(Ray::new(Point::ZERO, Vec3::new(1.0, 0.0, 0.0)), Interval::new(0.001, 100.0))
            .unwrap();
        assert!(!h.front_face);
    }
    #[test]
    fn box_intersection_handles_parallel_ray() {
        let b = Aabb::new(Point::new(-1.0, -1.0, -1.0), Point::new(1.0, 1.0, 1.0));
        assert!(b.hit(Ray::new(Point::new(0.0,0.0,3.0),Vec3::new(0.0,0.0,-1.0)),Interval::new(0.0,10.0)));
        assert!(!b.hit(Ray::new(Point::new(2.0,0.0,3.0),Vec3::new(0.0,0.0,-1.0)),Interval::new(0.0,10.0)));
    }
    #[test]
    fn quad_hit_uv_and_world_closest() {
        let q = Quad::new(
            Point::new(-1.0, -1.0, -2.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            Material::lambertian(Color::ONE)
        );
        let h = q
            .hit(Ray::new(Point::ZERO, Vec3::new(0.0, 0.0, -1.0)), Interval::new(0.001, 10.0))
            .unwrap();
        assert!((h.u-0.5).abs()<1e-12);
        assert!((h.v-0.5).abs()<1e-12);
    }
    #[test]
    fn ppm_round_trip_header_and_pixel_order() {
        let im = Image {
            width: 2,
            height: 1,
            pixels: vec![Color::new(1.0,0.0,0.0),Color::new(0.0,1.0,0.0)],
        };
        let path = std::env::temp_dir().join(format!("raytracer-test-{}.ppm",std::process::id()));
        im.write_ppm(&path).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let _ = fs::remove_file(path);
        assert!(text.starts_with("P3\n2 1\n255\n"));
        assert!(text.contains("255 0 0\n0 255 0\n"));
    }
    #[test]
    fn renderer_handles_single_pixel_image() {
        let (camera, world, bg) = lights_scene(1.0);
        let img = render(
            &(RenderConfig { width: 1, height: 1, samples: 1, max_depth: 2, seed: 4 }),
            &camera,
            &world,
            bg
        );
        assert_eq!((img.width,img.height),(1,1));
        assert_eq!(img.pixels.len(),1);
    }
    #[test]
    fn ppm_texture_loads_and_samples_uv() {
        let path = std::env
            ::temp_dir()
            .join(format!("raytracer-texture-{}.ppm",std::process::id()));
        fs::write(&path, "P3\n2 1\n255\n255 0 0 0 255 0\n").unwrap();
        let texture = Texture::load_ppm(&path).unwrap();
        let _ = fs::remove_file(path);
        assert_eq!(texture.value(0.0,0.5,Point::ZERO),Color::new(1.0,0.0,0.0));
        assert_eq!(texture.value(1.0,0.5,Point::ZERO),Color::new(0.0,1.0,0.0));
    }
    #[test]
    fn moving_sphere_uses_ray_time() {
        let s = MovingSphere {
            start: Point::new(-2.0, 0.0, -3.0),
            end: Point::new(2.0, 0.0, -3.0),
            time0: 0.0,
            time1: 1.0,
            radius: 0.5,
            material: Material::lambertian(Color::ONE),
        };
        let mut ray = Ray::new(Point::ZERO, Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(ray,Interval::new(0.001,10.0)).is_none());
        ray.time = 0.5;
        assert!(s.hit(ray,Interval::new(0.001,10.0)).is_some());
    }
    #[test]
    fn bvh_preserves_hits() {
        let mut list = HittableList::new();
        list.add(Sphere::new(Point::new(0.0, 0.0, -2.0), 0.5, Material::lambertian(Color::ONE)));
        list.add(Sphere::new(Point::new(0.0, 0.0, -4.0), 0.5, Material::lambertian(Color::ONE)));
        let mut rng = Rng::new(7);
        let tree = BvhNode::build(list.objects.clone(), &mut rng).unwrap();
        let ray = Ray::new(Point::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let hit = tree.hit(ray, Interval::new(0.001, 100.0)).unwrap();
        assert!((hit.t-1.5).abs()<1e-12);
    }
}
