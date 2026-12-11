use std::f64::consts::PI;

pub type Vec3 = [f64; 3];

pub const COXA: f64 = 0.05875;
pub const FEMUR: f64 = 0.05875;
pub const TIBIA: f64 = 0.100;
pub const FOOT_RADIUS: f64 = 0.0135;
pub const BODY_HEIGHT: f64 = 0.09041;
pub const NEUTRAL_REACH: f64 = 0.118;
pub const ZONE_RADIUS: f64 = 0.060;
pub const STEP_HEIGHT: f64 = 0.030;
pub const GAIT_PERIOD: f64 = 1.0;

pub const LIMITS: [(f64, f64); 3] = [
    (-1.012291, 1.012291),
    (-1.850049, 0.959931),
    (-0.872665, 2.478368),
];

pub struct Leg {
    pub name: &'static str,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub tripod: usize,
}

pub const LEGS: [Leg; 6] = [
    Leg { name: "FL", x: 0.1095, y: 0.062, yaw: PI / 4.0, tripod: 0 },
    Leg { name: "ML", x: 0.0, y: 0.082, yaw: PI / 2.0, tripod: 1 },
    Leg { name: "BL", x: -0.1095, y: 0.062, yaw: 3.0 * PI / 4.0, tripod: 0 },
    Leg { name: "FR", x: 0.1095, y: -0.062, yaw: -PI / 4.0, tripod: 1 },
    Leg { name: "MR", x: 0.0, y: -0.082, yaw: -PI / 2.0, tripod: 0 },
    Leg { name: "BR", x: -0.1095, y: -0.062, yaw: -3.0 * PI / 4.0, tripod: 1 },
];

pub fn ik(foot: Vec3) -> Option<Vec3> {
    let [x, y, z] = foot;
    let coxa = y.atan2(x);
    let r = x.hypot(y) - COXA;
    let d = r.hypot(z);
    if d >= FEMUR + TIBIA || d <= TIBIA - FEMUR {
        return None;
    }
    let alpha = z.atan2(r);
    let beta = ((FEMUR * FEMUR + d * d - TIBIA * TIBIA) / (2.0 * FEMUR * d)).acos();
    let gamma = ((FEMUR * FEMUR + TIBIA * TIBIA - d * d) / (2.0 * FEMUR * TIBIA)).acos();
    let q = [coxa, -(alpha + beta), PI - gamma];
    let ok = q.iter().zip(LIMITS).all(|(a, (lo, hi))| *a >= lo && *a <= hi);
    ok.then_some(q)
}

pub fn fk(q: Vec3) -> Vec3 {
    let [coxa, femur, tibia] = q;
    let r = COXA + FEMUR * femur.cos() + TIBIA * (femur + tibia).cos();
    let z = -FEMUR * femur.sin() - TIBIA * (femur + tibia).sin();
    [r * coxa.cos(), r * coxa.sin(), z]
}

pub fn leg_points(q: Vec3) -> [Vec3; 4] {
    let [coxa, femur, tibia] = q;
    let knee_r = COXA + FEMUR * femur.cos();
    let knee_z = -FEMUR * femur.sin();
    let at = |r: f64, z: f64| [r * coxa.cos(), r * coxa.sin(), z];
    [at(0.0, 0.0), at(COXA, 0.0), at(knee_r, knee_z), fk([coxa, femur, tibia])]
}

pub fn body_to_leg(leg: &Leg, p: Vec3) -> Vec3 {
    let (s, c) = leg.yaw.sin_cos();
    let dx = p[0] - leg.x;
    let dy = p[1] - leg.y;
    [c * dx + s * dy, -s * dx + c * dy, p[2]]
}

pub fn leg_to_body(leg: &Leg, p: Vec3) -> Vec3 {
    let (s, c) = leg.yaw.sin_cos();
    [leg.x + c * p[0] - s * p[1], leg.y + s * p[0] + c * p[1], p[2]]
}

pub fn neutral_foot(leg: &Leg) -> Vec3 {
    let (s, c) = leg.yaw.sin_cos();
    [leg.x + NEUTRAL_REACH * c, leg.y + NEUTRAL_REACH * s, FOOT_RADIUS - BODY_HEIGHT]
}

pub fn clamp_to_zone(leg: &Leg, p: Vec3) -> Vec3 {
    let n = neutral_foot(leg);
    let dx = p[0] - n[0];
    let dy = p[1] - n[1];
    let d = dx.hypot(dy);
    if d <= ZONE_RADIUS {
        return p;
    }
    let k = ZONE_RADIUS / d;
    [n[0] + dx * k, n[1] + dy * k, p[2]]
}

pub fn joint_names() -> Vec<String> {
    LEGS.iter()
        .flat_map(|leg| ["coxa", "femur", "tibia"].map(|j| format!("{}_{}_joint", leg.name, j)))
        .collect()
}

pub fn joint_angles(feet: &[Vec3; 6]) -> Option<Vec<f64>> {
    let mut out = Vec::with_capacity(18);
    for (leg, foot) in LEGS.iter().zip(feet) {
        out.extend(ik(body_to_leg(leg, *foot))?);
    }
    Some(out)
}

pub struct Gait {
    phase: f64,
    feet: [Vec3; 6],
}

impl Default for Gait {
    fn default() -> Self {
        Self { phase: 0.0, feet: std::array::from_fn(|i| neutral_foot(&LEGS[i])) }
    }
}

fn ground_speed(p: Vec3, vx: f64, vy: f64, wz: f64) -> [f64; 2] {
    [vx - wz * p[1], vy + wz * p[0]]
}

impl Gait {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feet(&mut self, dt: f64, vx: f64, vy: f64, wz: f64) -> [Vec3; 6] {
        let moving = vx.abs() + vy.abs() + wz.abs() > 1e-3;
        let at_home = LEGS.iter().zip(&self.feet).all(|(leg, f)| {
            let n = neutral_foot(leg);
            (f[0] - n[0]).hypot(f[1] - n[1]) < 1e-4 && (f[2] - n[2]).abs() < 1e-4
        });
        if !moving && at_home {
            self.phase = 0.0;
            return self.feet;
        }
        self.phase = (self.phase + dt / GAIT_PERIOD) % 1.0;
        for (i, leg) in LEGS.iter().enumerate() {
            let n = neutral_foot(leg);
            let p = (self.phase + 0.5 * leg.tripod as f64) % 1.0;
            let mut foot = if p < 0.5 {
                let v = ground_speed(self.feet[i], vx, vy, wz);
                [self.feet[i][0] - v[0] * dt, self.feet[i][1] - v[1] * dt, n[2]]
            } else {
                let u = 2.0 * (p - 0.5);
                let before = (u - 2.0 * dt / GAIT_PERIOD).max(0.0);
                let smooth = |x: f64| (1.0 - (PI * x).cos()) / 2.0;
                let left = 1.0 - smooth(before);
                let step = if left > 1e-9 { (smooth(u) - smooth(before)) / left } else { 1.0 };
                let v = ground_speed(n, vx, vy, wz);
                let target = [n[0] + v[0] * GAIT_PERIOD / 4.0, n[1] + v[1] * GAIT_PERIOD / 4.0];
                let a = self.feet[i];
                [
                    a[0] + (target[0] - a[0]) * step,
                    a[1] + (target[1] - a[1]) * step,
                    n[2] + STEP_HEIGHT * (PI * u).sin().powi(2),
                ]
            };
            foot = clamp_to_zone(leg, foot);
            while foot[2] > n[2] && ik(body_to_leg(leg, foot)).is_none() {
                foot[2] = (foot[2] - 0.002).max(n[2]);
            }
            self.feet[i] = foot;
        }
        self.feet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3, tol: f64) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < tol)
    }

    fn sub(a: Vec3, b: Vec3) -> Vec3 {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn segment_distance(a: [Vec3; 2], b: [Vec3; 2]) -> f64 {
        let mut best = f64::MAX;
        for i in 0..=20 {
            for j in 0..=20 {
                let t = i as f64 / 20.0;
                let u = j as f64 / 20.0;
                let p: Vec3 = std::array::from_fn(|k| a[0][k] + (a[1][k] - a[0][k]) * t);
                let q: Vec3 = std::array::from_fn(|k| b[0][k] + (b[1][k] - b[0][k]) * u);
                let d = sub(p, q);
                best = best.min((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
            }
        }
        best
    }

    #[test]
    fn standing_pose_matches_urdf_launch() {
        for leg in &LEGS {
            let q = ik(body_to_leg(leg, neutral_foot(leg))).unwrap();
            assert!(close(q, [0.0, -0.401426, 1.91986], 0.01), "{} {:?}", leg.name, q);
        }
    }

    #[test]
    fn fk_inverts_ik() {
        let mut checked = 0;
        for i in 0..20 {
            for j in 0..20 {
                for k in 0..20 {
                    let p = [0.07 + 0.005 * i as f64, -0.06 + 0.006 * j as f64, -0.12 + 0.006 * k as f64];
                    if let Some(q) = ik(p) {
                        assert!(close(fk(q), p, 1e-9));
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 1000);
    }

    #[test]
    fn unreachable_foot_is_rejected() {
        assert!(ik([0.4, 0.0, 0.0]).is_none());
    }

    #[test]
    fn frames_round_trip() {
        for leg in &LEGS {
            let p = [0.12, -0.03, -0.07];
            assert!(close(body_to_leg(leg, leg_to_body(leg, p)), p, 1e-12));
        }
    }

    #[test]
    fn gait_stays_in_zone_and_reachable() {
        let mut gait = Gait::new();
        for cmd in [[0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 2.0], [0.3, -0.3, 1.0]] {
            for _ in 0..100 {
                let feet = gait.feet(0.02, cmd[0], cmd[1], cmd[2]);
                for (leg, f) in LEGS.iter().zip(&feet) {
                    let n = neutral_foot(leg);
                    assert!((f[0] - n[0]).hypot(f[1] - n[1]) <= ZONE_RADIUS + 1e-9);
                }
                assert!(joint_angles(&feet).is_some());
            }
        }
    }

    #[test]
    fn feet_never_jump_and_return_home() {
        let mut gait = Gait::new();
        let mut last = gait.feet(0.0, 0.0, 0.0, 0.0);
        let cmds = [[0.24, 0.0, 0.0], [0.0, -0.2, 0.0], [0.0, 0.0, 0.0], [-0.1, 0.1, 0.8], [0.0, 0.0, -0.9], [0.0, 0.0, 0.0]];
        for cmd in cmds {
            for _ in 0..77 {
                let feet = gait.feet(0.02, cmd[0], cmd[1], cmd[2]);
                for (a, b) in last.iter().zip(&feet) {
                    let d = sub(*a, *b);
                    assert!((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < 0.012);
                }
                last = feet;
            }
        }
        for _ in 0..100 {
            last = gait.feet(0.02, 0.0, 0.0, 0.0);
        }
        for (leg, f) in LEGS.iter().zip(&last) {
            assert!(close(*f, neutral_foot(leg), 1e-4));
        }
    }

    #[test]
    fn neighbour_legs_keep_60_mm() {
        let pairs = [(0, 1), (1, 2), (3, 4), (4, 5)];
        let mut worst = f64::MAX;
        for (a, b) in pairs {
            for i in 0..24 {
                for j in 0..24 {
                    let edge = |leg: &Leg, k: usize| {
                        let n = neutral_foot(leg);
                        let t = k as f64 * PI / 12.0;
                        [n[0] + ZONE_RADIUS * t.cos(), n[1] + ZONE_RADIUS * t.sin(), n[2]]
                    };
                    let points = |leg: &Leg, foot: Vec3| {
                        let q = ik(body_to_leg(leg, foot)).unwrap();
                        leg_points(q).map(|p| leg_to_body(leg, p))
                    };
                    let pa = points(&LEGS[a], edge(&LEGS[a], i));
                    let pb = points(&LEGS[b], edge(&LEGS[b], j));
                    for s in 1..3 {
                        for t in 1..3 {
                            worst = worst.min(segment_distance([pa[s], pa[s + 1]], [pb[t], pb[t + 1]]));
                        }
                    }
                }
            }
        }
        assert!(worst > 0.060, "{worst}");
    }
}
