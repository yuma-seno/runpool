//! Tray icons, drawn in code: a filled disc whose colour is the state.

use super::model::IconState;

pub const SIZE: u32 = 32;

fn colour(s: IconState) -> [u8; 3] {
    match s {
        IconState::Running => [0x2e, 0xa0, 0x44],
        IconState::Degraded => [0xe3, 0xb3, 0x41],
        IconState::Paused => [0x8b, 0x94, 0x9e],
        IconState::Error => [0xd1, 0x24, 0x2f],
    }
}

/// RGBA pixels, `SIZE` x `SIZE`: an anti-aliased disc with a darker rim, transparent around it.
pub fn render(s: IconState) -> Vec<u8> {
    let [r, g, b] = colour(s);
    let c = (SIZE as f32 - 1.0) / 2.0;
    let radius = SIZE as f32 / 2.0 - 1.0;
    let rim = 2.5;
    let mut px = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt();
            // Coverage of the outer edge, one pixel of anti-aliasing.
            let alpha = (radius + 0.5 - d).clamp(0.0, 1.0);
            let shade = if d > radius - rim { 0.65 } else { 1.0 };
            let ch = |v: u8| (v as f32 * shade) as u8;
            px.extend_from_slice(&[ch(r), ch(g), ch(b), (alpha * 255.0) as u8]);
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(px: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * SIZE + x) * 4) as usize;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    }

    #[test]
    fn the_centre_has_the_state_colour_and_the_corner_is_transparent() {
        for s in [
            IconState::Running,
            IconState::Degraded,
            IconState::Paused,
            IconState::Error,
        ] {
            let px = render(s);
            assert_eq!(px.len(), (SIZE * SIZE * 4) as usize);
            let [r, g, b] = colour(s);
            assert_eq!(at(&px, SIZE / 2, SIZE / 2), [r, g, b, 255]);
            assert_eq!(at(&px, 0, 0)[3], 0);
        }
    }

    #[test]
    fn the_four_states_look_different() {
        let centres: Vec<[u8; 4]> = [
            IconState::Running,
            IconState::Degraded,
            IconState::Paused,
            IconState::Error,
        ]
        .into_iter()
        .map(|s| at(&render(s), SIZE / 2, SIZE / 2))
        .collect();
        for (i, a) in centres.iter().enumerate() {
            for b in &centres[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
