use super::*;
use std::sync::atomic::{AtomicU32, Ordering};
static AZIMUTH: AtomicU32 = AtomicU32::new(0);
pub fn view(yaw: f32) {
    AZIMUTH.store(yaw.to_bits(), Ordering::Relaxed);
}

type Draw<'a> = &'a mut dyn BlockEntityDrawContext;
const X: [f32; 3] = [1., 0., 0.];
const Y: [f32; 3] = [0., 1., 0.];
const SLATE: u32 = 0x48536e;
const INK: u32 = 0x263048;
const CORAL: u32 = 0xe36761;

fn block(d: Draw, center: [f32; 3], size: [f32; 3], rgb: u32) {
    let a = std::array::from_fn(|i| center[i] - size[i] * 0.5);
    let b = std::array::from_fn(|i| center[i] + size[i] * 0.5);
    let white = CubeFace::new("pigeon_horizon:entity/feather").with_uv([0., 0., 16., 16.]);
    d.cube(a, b, [Some(white); 6], rgb);
}

fn feet(d: Draw, swing: f32) {
    for sign in [-1., 1.] {
        d.push();
        let x = sign * 1.35;
        d.rotate_about(X, sign * swing, [x / 16., 3. / 16., 0.]);
        block(d, [x, 1.6, 0.], [0.65, 2.6, 0.65], 0xc74a5a);
        block(d, [x, 0.32, 0.65], [1.45, 0.64, 2.2], CORAL);
        for toe in [-0.5, 0.5] {
            block(d, [x + toe, 0.21, 1.94], [0.42, 0.42, 0.75], CORAL);
        }
        d.pop();
    }
}

fn concert(d: Draw, n: i32) {
    let yaw = f32::from_bits(AZIMUTH.load(Ordering::Relaxed));
    d.rotate_about(Y, 180. - yaw, [0.; 3]);
    // Both feet belong to the video. Align the toes with the ground contact.
    d.translate([0., -0.039, 0.]);
    // Two 504x450 halves fit on one 1008x450 atlas page. The entity pass
    // already draws both sides. A second face doubles the fringe opacity.
    let sprite = format!("pigeon_horizon:entity/solo{n}");
    let unit = 1.248 / 608.;
    let (left, right, mid) = (-176. * unit, 160. * unit, 300. * unit);
    for (top, bottom, u) in [(2. * mid, mid, 0.), (mid, 0., 8.)] {
        d.quad(
            &sprite,
            [
                [left, top, 0.036],
                [left, bottom, 0.036],
                [right, bottom, 0.036],
                [right, top, 0.036],
            ],
            [u, 0., u + 8., 16.],
            0xffffff,
        );
    }
}

fn street(d: Draw, m: LivingRenderState, t: f32, sitting: bool) {
    d.rotate_about(Y, -m.body_rot, [0.; 3]);
    if m.death_time > 0. {
        d.rotate_about(
            [0., 0., 1.],
            90. * (m.death_time / 12.).sqrt().min(1.),
            [0.; 3],
        );
    }
    d.scale([m.scale; 3]);
    let pace = m.walk_animation_speed;
    let stride = (m.walk_animation_pos * 0.73).sin();
    if sitting {
        d.translate([0., -0.155, 0.]);
    } else {
        feet(d, stride * 42. * pace);
    }
    // Round stepped breast, iridescent collar, two wing bars and a fanned tail.
    block(d, [0., 5.35, -0.45], [5.8, 5.25, 7.3], 0x8192ad);
    block(d, [0., 5.6, 3.4], [4.4, 3.55, 1.15], 0xa4b4c8);
    block(d, [0., 6.15, 3.99], [2.5, 1.15, 0.12], 0xc1cfdb);
    d.push();
    d.rotate_about(X, 12., [0., 0.36, -0.21]);
    block(d, [0., 5.9, -6.], [4.4, 1.1, 5.], SLATE);
    block(d, [0., 5.9, -8.25], [4.55, 1.22, 1.55], INK);
    d.pop();
    for s in [-1., 1.] {
        d.push();
        d.rotate_about(X, 14., [0., 0.4, 0.]);
        block(d, [s * 3., 6.05, -1.45], [1.25, 3.35, 7.], 0x99a8bd);
        block(d, [s * 3.1, 6., -4.9], [1., 2.15, 2.], SLATE);
        for z in [-2.7, -1.1] {
            block(d, [s * 3.66, 6., z], [0.15, 3.25, 0.75], INK);
        }
        d.pop();
    }
    block(d, [0., 8., 1.75], [4.7, 1.15, 4.35], 0x82467e);
    block(d, [0., 8.93, 1.75], [4.45, 1.1, 4.15], 0x247773);
    d.push();
    d.translate([0., (t * 0.12).sin() * 0.008, pace * stride * 0.053]);
    d.rotate_about(Y, -m.y_rot.clamp(-72., 72.), [0., 0.59, 0.11]);
    d.rotate_about(X, m.x_rot.clamp(-35., 35.), [0., 0.59, 0.11]);
    block(d, [0., 11.1, 1.95], [4.15, 4.2, 4.2], SLATE);
    block(d, [0., 13.22, 1.95], [3.55, 0.44, 3.5], 0x65738a);
    block(d, [0., 9.54, 4.08], [2.7, 0.74, 0.17], 0x38afa0);
    for s in [-1., 1.] {
        block(d, [s * 1.89, 11.67, 3.48], [0.63, 1.27, 1.32], 0xffb944);
        block(d, [s * 1.98, 11.69, 3.64], [0.65, 0.85, 1.11], 0x171729);
        block(d, [s * 2.08, 11.95, 4.08], [0.52, 0.27, 0.29], 0xffffff);
    }
    block(d, [0., 10.65, 4.95], [1.58, 0.91, 2.1], INK);
    block(d, [0., 11.16, 4.56], [1.7, 0.55, 1.07], 0xdce1df);
    d.pop();
}

pub struct Pigeon;
impl EntityRenderer for Pigeon {
    fn submit(&self, e: &EntityRenderState, d: Draw) -> Result<(), String> {
        let s = sync::visual(e.id);
        if s.roost {
            d.translate([0., -0.48, 0.]);
        }
        if let Some(frame) = s.frame(d.game_time()) {
            concert(d, pose_frame(frame));
        } else if let Some(m) = e.living {
            street(d, m, e.age, s.roost);
        }
        Ok(())
    }
}
