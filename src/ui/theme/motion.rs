use gpui::{SpringAnimation, SpringConfig};
use std::time::Duration;

pub const BASE: Duration = Duration::from_millis(200);
/// How long the leading edge of a stretching shape moves.
pub const STRETCH: Duration = Duration::from_millis(300);
/// How much later its trailing edge follows.
pub const STRETCH_TRAIL: Duration = Duration::from_millis(70);

/// `cubic-bezier(0.2, 0, 0, 1)`, the easing of everything that must not overshoot.
pub fn ease(progress: f32) -> f32 {
    let x = progress.clamp(0., 1.);
    let bezier = |a: f32, b: f32, t: f32| {
        let u = 1. - t;
        3. * u * u * t * a + 3. * u * t * t * b + t * t * t
    };

    let (mut low, mut high) = (0., 1.);
    for _ in 0..16 {
        let middle = (low + high) / 2.;
        if bezier(0.2, 0., middle) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier(0., 1., (low + high) / 2.)
}

/// The slightly bouncy spring of switch thumbs.
pub fn snappy(target: f32) -> SpringAnimation<f32> {
    spring(380., 0.72, target)
}

/// Reaches its target in about 200 ms without passing it.
pub fn settle(target: f32) -> SpringAnimation<f32> {
    spring(900., 1., target)
}

fn spring(stiffness: f32, damping_ratio: f32, target: f32) -> SpringAnimation<f32> {
    let damping = 2. * damping_ratio * stiffness.sqrt();
    SpringAnimation::new(SpringConfig::new(stiffness, damping, 1.))
        .to(target)
        .with_epsilon(0.002)
}
