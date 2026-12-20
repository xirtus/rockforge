// SPDX-License-Identifier: MPL-2.0

use super::*;

// Closely spaced samples around the joint leave room for a bevel. The
// longer, uneven intervals carry the larger faces of the fractured bed.
const ALONG: [f32; 8] = [0.0, 0.10, 0.22, 0.39, 0.57, 0.79, 0.91, 1.0];
const ACROSS: [f32; 4] = [0.0, 0.27, 0.65, 1.0];

struct BedSpan {
    leading: [Vec3; 4],
    trailing: [Vec3; 4],
    outward: Vec3,
    depth: f32,
}

impl BedSpan {
    fn point(&self, edge: usize, u: f32, v: f32) -> (Vec3, f32) {
        let left = self.leading[edge].lerp(self.trailing[edge], u);
        let right = self.leading[edge + 1].lerp(self.trailing[edge + 1], u);
        let p = left.lerp(right, v);

        // The same recess is evaluated on both sides of a section boundary.
        // A world-space chip field rounds and breaks the exposed lip.
        let joint = 1.0 - (u.min(1.0 - u) / 0.19).clamp(0.0, 1.0);
        let (primary, secondary) = (
            p.dot(Vec3::new(13.3, 17.2, -10.1)),
            p.dot(Vec3::new(37.1, -12.8, 28.5)),
        );
        let split = (primary + secondary.sin() * 0.41).sin();
        let chips = (secondary + split * 1.3).cos() * 0.23 + split * 0.77;
        let into_bed = (self.outward * 0.44 + Vec3::Y * 0.90).normalize();
        // Panel projection fades at its buried root and toe.
        let margin = [v, 1.0, 1.0 - v][edge];
        let weathering = chips * 0.033 + (1.0 - joint) * 0.014;
        (
            p + into_bed * (weathering - joint * self.depth) * margin,
            joint * margin,
        )
    }
}

impl Builder<'_> {
    pub(super) fn fracture_ledge_span(&mut self, a: [Vec3; 4], b: [Vec3; 4], out: Vec3) {
        let span = BedSpan {
            leading: a,
            trailing: b,
            outward: out,
            depth: 0.074,
        };
        for edge in 0..3 {
            let facing = if edge == 0 { Vec3::Y } else { out };
            let base = self.draw.vertices.len() as u32;
            for &u in &ALONG {
                for &v in &ACROSS {
                    let (position, crevice) = span.point(edge, u, v);
                    let tangent = span.point(edge, (u + 0.017).min(1.0), v).0
                        - span.point(edge, (u - 0.017).max(0.0), v).0;
                    let across = span.point(edge, u, (v + 0.021).min(1.0)).0
                        - span.point(edge, u, (v - 0.021).max(0.0)).0;
                    let mut normal = tangent.cross(across).normalize_or(facing);
                    if normal.dot(facing) < 0.0 {
                        normal = -normal;
                    }
                    let exposure = [0.91, 0.73, 0.62][edge] - crevice * 0.38;
                    let color = Vec3::ONE.lerp(Vec3::new(0.48, 0.37, 0.27), crevice * 0.78);
                    self.ledge_vertex(position, normal, exposure, 0.07 + crevice * 0.63, color);
                }
            }
            let stride = ACROSS.len() as u32;
            for row in 0..ALONG.len() as u32 - 1 {
                for col in 0..stride - 1 {
                    let start = base + row * stride + col;
                    for triangle in [
                        [start, start + stride, start + stride + 1],
                        [start, start + stride + 1, start + 1],
                    ] {
                        self.orient_ledge_triangle(triangle);
                    }
                }
            }
        }
        self.pack_gravel(&span);
    }

    fn orient_ledge_triangle(&mut self, mut indices: [u32; 3]) {
        let [a, b, c] = indices.map(|index| &self.draw.vertices[index as usize]);
        let origin = Vec3::from_array(a.position);
        let cross =
            (Vec3::from_array(b.position) - origin).cross(Vec3::from_array(c.position) - origin);
        let normal =
            Vec3::from_array(a.normal) + Vec3::from_array(b.normal) + Vec3::from_array(c.normal);
        if cross.dot(normal) < 0.0 {
            indices.swap(1, 2);
        }
        self.draw.indices.extend(indices);
    }

    fn pack_gravel(&mut self, span: &BedSpan) {
        // The gravel is cooked on the recessed edge shared by adjacent beds.
        // An independent seed keeps placement within each joint reproducible.
        let anchor = span.trailing[1];
        let mix = anchor.x.to_bits() as u64 ^ (anchor.z.to_bits() as u64).rotate_left(21);
        let mut seed = splitmix64(self.recipe.seed ^ mix);
        let mut rand = || {
            seed = splitmix64(seed);
            (seed >> 40) as f32 / 16_777_216.0
        };
        for edge in [0, 1, 2] {
            for grain in 0..5 {
                let v = (grain as f32 + 0.20 + rand() * 0.63) / 5.0;
                let u = 0.91 + rand() * 0.09;
                let (contact, _) = span.point(edge, u, v);
                let radius = 0.016 + rand().powi(2) * 0.042;
                if !self.clear_of_tread(contact, radius * 2.0, radius, SurfaceKind::Portal) {
                    continue;
                }
                let covered = self
                    .surface
                    .probe(contact + Vec3::Y * 0.5, Vec3::NEG_Y, 0.55)
                    .is_some_and(|hit| hit.position.y > contact.y + radius * 0.30);
                if covered {
                    continue;
                }
                let stratum = (span.trailing[edge + 1] - span.trailing[edge]).normalize_or(Vec3::X);
                let up = if edge == 0 {
                    Vec3::Y
                } else {
                    span.outward.lerp(Vec3::Y, 0.63).normalize()
                };
                let axis = (stratum - up * stratum.dot(up)).normalize_or(Vec3::Z);
                let around = up.cross(axis);
                let turn = rand() * std::f32::consts::TAU;
                let apex = contact + up * radius * 0.57 + axis * radius * (rand() - 0.50) * 0.75;
                let color = Vec3::new(0.99, 0.88, 0.70) * (0.63 + rand() * 0.73);
                let base = self.draw.vertices.len() as u32;
                self.ledge_vertex(apex, up, 0.77, 0.48, color);
                for j in 0..5 {
                    let angle = turn + j as f32 * (std::f32::consts::TAU / 5.0);
                    let radial = axis * angle.sin() + around * angle.cos();
                    let profile = 0.65 + rand() * 0.46;
                    let position = contact + radial * (radius * profile) - up * radius * 0.23;
                    let normal = (up * 0.34 + radial).normalize();
                    self.ledge_vertex(position, normal, 0.45, 0.55, color * 0.79);
                }
                for j in 0..5 {
                    self.orient_ledge_triangle([base, base + 1 + j, base + 1 + (j + 1) % 5]);
                }
                self.stats.packed_gravel += 1;
            }
        }
    }
}
