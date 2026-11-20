//! A small animation helper.
//!
//! Animations are the part of a graphical interface that costs the most, so
//! they are kept on a short leash:
//!
//! - An animation only asks for another frame while it is moving. When it is
//!   finished the interface goes back to sleep.
//! - The easing is a plain function of the time, so an animation that is
//!   dropped half way does not jump.

use std::time::Duration;

/// How a value moves towards its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ease {
    /// It starts fast and slows down.
    Out,
    /// It starts slow and speeds up.
    In,
    /// It starts slow, speeds up and slows down again.
    InOut,
}

impl Ease {
    /// The shape of the movement at a point in time.
    ///
    /// The point is a number from zero to one.
    #[must_use]
    pub fn apply(self, point: f32) -> f32 {
        let point = point.clamp(0.0, 1.0);

        match self {
            Self::Out => 1.0 - (1.0 - point).powi(3),
            Self::In => point * point * point,
            Self::InOut => {
                if point < 0.5 {
                    4.0 * point * point * point
                } else {
                    1.0 - (-2.0f32).mul_add(point, 2.0).powi(3) / 2.0
                }
            }
        }
    }
}

/// A number that moves towards a target over time.
///
/// The animation keeps the value it is easing between, so it can be asked
/// for its value at any time.
#[derive(Debug, Clone, Copy)]
pub struct Anim {
    /// Where the value was when the movement started.
    from: f32,
    /// Where the value is now.
    current: f32,
    /// Where the value is going.
    target: f32,
    /// When the movement started.
    started: Option<std::time::Instant>,
    /// How long the movement takes.
    duration: Duration,
    /// The shape of the movement.
    ease: Ease,
}

impl Anim {
    /// An animation that is already where it wants to be.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self {
            from: value,
            current: value,
            target: value,
            started: None,
            duration: Duration::from_millis(200),
            ease: Ease::Out,
        }
    }

    /// How long the movement takes.
    #[must_use]
    pub const fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// The shape of the movement.
    #[must_use]
    pub const fn with_ease(mut self, ease: Ease) -> Self {
        self.ease = ease;
        self
    }

    /// Where the value should go.
    ///
    /// The movement starts now, if it was not already moving.
    pub fn set_target(&mut self, target: f32, now: std::time::Instant) {
        // The targets are whole numbers of pixels, so an exact comparison is
        // the right one here.
        if (target - self.target).abs() < f32::EPSILON {
            return;
        }

        self.from = self.current;
        self.target = target;
        self.started = Some(now);
    }

    /// Jump to a value, with no movement.
    pub const fn set(&mut self, value: f32) {
        self.current = value;
        self.target = value;
        self.started = None;
    }

    /// The value, as it is now.
    #[must_use]
    pub const fn value(&self) -> f32 {
        self.current
    }

    /// True while the animation is still moving.
    ///
    /// While this is true the interface has to draw another frame.
    #[must_use]
    pub const fn is_moving(&self) -> bool {
        self.started.is_some()
    }

    /// Move the value along, and say whether it is still moving.
    pub fn step(&mut self, now: std::time::Instant) -> bool {
        let Some(started) = self.started else {
            return false;
        };

        let elapsed = now.saturating_duration_since(started).as_secs_f32();
        let length = self.duration.as_secs_f32().max(0.001);

        if elapsed >= length {
            self.current = self.target;
            self.started = None;
            return false;
        }

        // The value moves from where it was to where it is going, so the
        // easing is applied to the whole distance and not to what is left.
        let eased = self.ease.apply(elapsed / length);
        self.current = (self.target - self.from).mul_add(eased, self.from);
        true
    }
}

/// A group of animations that are stepped together.
///
/// The group says whether any of them are still moving, so the interface only
/// draws another frame when something is actually happening.
#[derive(Debug, Clone, Default)]
pub struct Animations {
    /// The animations in the group.
    pub items: Vec<Anim>,
}

impl Animations {
    /// A group with no animations in it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an animation to the group.
    pub fn push(&mut self, animation: Anim) -> usize {
        self.items.push(animation);
        self.items.len() - 1
    }

    /// Move every animation along.
    ///
    /// Returns true while any of them are still moving.
    pub fn step(&mut self, now: std::time::Instant) -> bool {
        // Every animation is stepped, even after one is found to be moving,
        // so they all stay in step with each other.
        let mut moving = false;
        for item in &mut self.items {
            moving |= item.step(now);
        }
        moving
    }
}

#[cfg(test)]
mod tests {
    use super::{Anim, Ease};
    use std::time::{Duration, Instant};

    #[test]
    fn an_animation_finishes_and_says_so() {
        let start = Instant::now();
        let mut animation = Anim::new(0.0).with_duration(Duration::from_millis(100));

        animation.set_target(1.0, start);
        assert!(animation.is_moving());

        // Half way through, it is on its way but not there.
        animation.step(start + Duration::from_millis(50));
        assert!(animation.is_moving());
        assert!(animation.value() > 0.0 && animation.value() < 1.0);

        // At the end, it is there and it stops.
        animation.step(start + Duration::from_millis(100));
        assert!(!animation.is_moving());
        assert_eq!(animation.value(), 1.0);
    }

    #[test]
    fn an_animation_that_is_not_moving_stays_put() {
        let start = Instant::now();
        let mut animation = Anim::new(0.5);

        assert!(!animation.step(start));
        assert_eq!(animation.value(), 0.5);
    }

    #[test]
    fn the_easing_starts_and_ends_at_the_right_place() {
        for ease in [Ease::In, Ease::Out, Ease::InOut] {
            assert!((ease.apply(0.0) - 0.0).abs() < f32::EPSILON);
            assert!((ease.apply(1.0) - 1.0).abs() < f32::EPSILON);
            // It always moves forwards.
            assert!(ease.apply(0.5) > ease.apply(0.25));
        }

        // The curve that starts and ends slowly is in the middle at the
        // halfway point.
        assert!((Ease::InOut.apply(0.5) - 0.5).abs() < 0.01);
    }
}
