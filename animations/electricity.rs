//! Lightning that creeps through the panel, branches and flashes when it reaches the other side.
//!
//! Shows how to
//! - grow a random shape without storing it,
//! - build branches with a function that calls itself,
//! - fake heat: the brighter something is, the whiter it gets.

use flickerbug::*;

const SIZE: i32 = 33;
const LOOP_MS: u32 = 24000;
const STRIKE_EVERY_MS: u32 = 500;
const STRIKES: u32 = LOOP_MS / STRIKE_EVERY_MS;
/// `STRIKES` is a multiple of this, so the colours fit together where the loop starts again.
const STRIKES_PER_RAINBOW: f32 = 16.0;
/// How long a bolt needs to the other side.
const CREEP_SECONDS: f32 = 0.6;
/// Almost white, for what is hottest.
const CORE_COLOR: Color = hex(0xe0e8ff);

fn main() {
    let mut leds = panel!(SIZE, SIZE);
    loop {
        let ms = millis() % LOOP_MS;
        leds.clear();

        // A strike takes 1.5 seconds until it is dark again, but every half second a new one starts.
        // So there are always three at once: the latest one and the two before it.
        for before in 0..3 {
            // `+ STRIKES` keeps the number positive: at the start of the loop, the ones before are those from its end.
            let number = (ms / STRIKE_EVERY_MS + STRIKES - before) % STRIKES;
            let age_ms = ms % STRIKE_EVERY_MS + before * STRIKE_EVERY_MS;
            let strike = Strike::new(number, age_ms as f32 / 1000.0);
            strike.draw(&mut leds);
        }
        leds.show();
    }
}

/// Everything about a strike that is the same for all of its LEDs, so it is computed only once per frame.
struct Strike {
    number: f32,
    color: Color,
    /// How many steps the bolt has grown until now. It needs `SIZE` of them to the other side.
    grown: f32,
    /// The light while it creeps. It trembles, which makes it look alive.
    flicker: f32,
    /// The light once it has reached the other side, before that `None`.
    flash: Option<f32>,
}

impl Strike {
    fn new(number: u32, age: f32) -> Self {
        let progress = age / CREEP_SECONDS;
        let number = number as f32;
        Strike {
            number,
            color: hsv(number / STRIKES_PER_RAINBOW, 0.85, 1.0),
            // Starts slowly and gets faster, because the pull gets stronger the closer it is to the other side.
            grown: SIZE as f32 * progress * (0.5 + 0.5 * progress),
            // `floor` keeps the same random number for 1/30 of a second.
            flicker: 0.6 + 0.2 * random(floor(age * 30.0), number, 0.0),
            flash: (progress >= 1.0).then(|| flash(age - CREEP_SECONDS)),
        }
    }

    fn draw(&self, leds: &mut Leds) {
        // It starts somewhere on one edge, but not close to a corner, and aims at a place on the opposite edge.
        let across = SIZE as f32 * (0.3 + 0.4 * random(self.number, 0.0, 1.0));
        let target = SIZE as f32 * (0.1 + 0.8 * random(self.number, 0.0, 2.0));
        let lean = (target - across) / SIZE as f32;
        self.grow(leds, Bolt { id: 1.0, across, ahead: 0.0, born: 0, steps: SIZE, lean, speed: 1.0, light: 1.0 });
    }

    /// Follows a bolt from its start to its tip and lights up one LED per step.
    ///
    /// The shape is not stored anywhere: `random` returns the same number for the same input, so each frame walks the
    /// same way again and only gets a bit further. That needs no memory, and works at any time without what was before.
    fn grow(&self, leds: &mut Leds, mut bolt: Bolt) {
        let mut wobble = 0.0;
        for step in 0..bolt.steps {
            // How long ago it was here, in steps. The rest of the bolt does not exist yet.
            let passed = self.grown - (bolt.born + step) as f32;
            if passed < 0.0 {
                return;
            }
            self.light_up(leds, &bolt, passed);

            // Lightning is not a curve, it has sharp bends: go straight for two steps, then turn at random.
            let luck = |seed: f32| random(self.number, bolt.id + step as f32, seed);
            if step % 2 == 0 {
                wobble = 3.0 * luck(3.0) - 1.5;
            }

            // At any step it can split. A branch is a bolt as well, just shorter, darker and more to the side.
            // Branches of branches of branches would be too dark to see.
            if bolt.light > 0.3 && luck(4.0) < 0.17 {
                let side = if luck(5.0) < 0.5 { -1.0 } else { 1.0 };
                self.grow(
                    leds,
                    Bolt {
                        // Far enough apart that two bolts never use the same random numbers.
                        id: (bolt.id + step as f32) * 64.0,
                        born: bolt.born + step,
                        steps: 3 + (luck(6.0) * 0.5 * bolt.steps as f32) as i32,
                        lean: bolt.lean + side * 0.8,
                        speed: 0.6,
                        light: bolt.light * 0.55,
                        ..bolt
                    },
                );
            }

            // Never more than one LED to the side per step, otherwise there would be gaps.
            bolt.across += clamp(bolt.lean + wobble, -1.0, 1.0);
            bolt.ahead += bolt.speed;
        }
    }

    fn light_up(&self, leds: &mut Leds, bolt: &Bolt, passed: f32) {
        // Bolts only know "across" and "ahead". Turning the panel here lets them come from all four edges.
        let (across, ahead) = (bolt.across as i32, bolt.ahead as i32);
        let last = SIZE - 1;
        let (x, y) = match self.number as i32 % 4 {
            0 => (across, ahead),               // from the top
            1 => (last - across, last - ahead), // from the bottom
            2 => (last - ahead, across),        // from the right
            _ => (ahead, last - across),        // from the left
        };

        // `add` instead of `set`: where bolts cross, their light adds up.
        match self.flash {
            None => {
                // The tip is hot and cools down within 6 steps.
                let tip = max(0.0, 1.0 - passed / 6.0);
                let hot = bolt.light * tip * tip;
                leds.add(x, y, self.color * (bolt.light * self.flicker + hot) + CORE_COLOR * (hot * 0.5));
            }
            Some(flash) => {
                // Now the current takes the direct way, and the branches go dark.
                let light = flash * if bolt.light == 1.0 { 1.0 } else { bolt.light * 0.4 };
                leds.add(x, y, self.color * (light * 1.6) + CORE_COLOR * (light * light * 0.25));
            }
        }
    }
}

/// The main bolt or one of its branches.
#[derive(Clone, Copy)]
struct Bolt {
    id: f32,
    across: f32,
    ahead: f32,
    /// The step at which it split off.
    born: i32,
    steps: i32,
    /// How far it goes to the side per step on average.
    lean: f32,
    /// How far it gets towards the other side per step. Only the main bolt has to arrive there in time.
    speed: f32,
    light: f32,
}

/// Flashes twice and cools down, like real lightning: a second discharge follows on the same hot way.
fn flash(age: f32) -> f32 {
    let light = if age < 0.2 { 1.0 - age * 2.0 } else { max(0.0, 1.18 - age * 1.3) };
    // To the power of three it drops quickly at first and then fades out slowly.
    min(1.0, light * light * light * 1.4)
}
