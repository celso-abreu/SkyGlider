//! SkyGlider: a small server-side fall-glide prototype.
//!
//! The movement hook is server-authoritative; the client does not predict this
//! custom delta. Keep the transformation bounded and leave unrelated movement
//! unchanged.

use mod_api::{self, EntityMoveEvent, Flow, Hooks, ItemsEvent, LoopContext, RegistrationContext};

const FALLING_FAST_ENOUGH: f64 = -0.65;
const MIN_HORIZONTAL_SQUARED: f64 = 0.15 * 0.15;
const MAX_GLIDE_DESCENT: f64 = -0.12;

#[derive(Default)]
struct SkyGlider;

#[mod_api::horizon_mod]
impl Hooks for SkyGlider {
    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event
            .items
            .push(mod_api::Item::new("hang_glider", "minecraft:elytra"));
    }

    fn entity_move(&self, _: &dyn LoopContext, event: &mut EntityMoveEvent<'_>) -> Flow {
        if event.kind == "minecraft:player" {
            *event.delta = glide_delta(*event.delta);
        }
        Flow::Continue
    }
}

fn glide_delta(mut delta: [f64; 3]) -> [f64; 3] {
    if !delta.iter().all(|component| component.is_finite()) {
        return delta;
    }

    let horizontal_squared = delta[0] * delta[0] + delta[2] * delta[2];
    if delta[1] < FALLING_FAST_ENOUGH && horizontal_squared >= MIN_HORIZONTAL_SQUARED {
        delta[1] = delta[1].max(MAX_GLIDE_DESCENT);
    }
    delta
}

#[cfg(test)]
mod tests {
    use super::glide_delta;

    #[test]
    fn slows_a_fast_fall_when_the_player_is_moving_horizontally() {
        assert_eq!(glide_delta([0.3, -0.9, 0.4]), [0.3, -0.12, 0.4]);
    }

    #[test]
    fn leaves_shallow_falls_and_vertical_falls_unchanged() {
        assert_eq!(glide_delta([0.3, -0.4, 0.4]), [0.3, -0.4, 0.4]);
        assert_eq!(glide_delta([0.0, -0.9, 0.0]), [0.0, -0.9, 0.0]);
    }

    #[test]
    fn does_not_rewrite_non_finite_inputs() {
        let delta = [f64::NAN, -1.0, 0.2];
        let result = glide_delta(delta);
        assert!(result[0].is_nan());
        assert_eq!(result[1], delta[1]);
        assert_eq!(result[2], delta[2]);
    }
}
