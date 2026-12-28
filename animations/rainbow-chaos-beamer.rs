use flickerbug::*;

const LOOP_MS: u32 = 30000;
const BACKDROP_BRIGHTNESS: f32 = 0.9;
const VORTEX_BRIGHTNESS: f32 = 1.0;
const SHOCK_BRIGHTNESS: f32 = 1.4;
const CONFETTI_DENSITY: f32 = 0.12;
const SPARKLE_DENSITY: f32 = 0.35;
const WHITE_FUR: Color = hex(0xf0f0ff);
const GOLD_FUR: Color = hex(0xff9800);
const TEXT_SPEED: f32 = 3.0;
const TEXT_COLOR: Color = hex(0x60ffb0);

fn main() {
    let mut leds = panel!(640, 360);
    let width = leds.width as f32;
    let height = leds.height as f32;
    loop {
        let ms = millis() % LOOP_MS;
        let progress = ms as f32 / LOOP_MS as f32;
        let chaos = keyed(
            ms,
            &[
                (0, 0.5, Ease::Smooth),
                (14000, 1.0, Ease::Smooth),
                (19000, 0.6, Ease::Smooth),
                (27000, 1.0, Ease::Smooth),
                (30000, 0.5, Ease::Linear),
            ],
        );
        let camera_turn = keyed(
            ms,
            &[
                (0, 0.0, Ease::Smooth),
                (2500, 0.03, Ease::Smooth),
                (5000, -0.03, Ease::Smooth),
                (7500, 1.0, Ease::Smooth),
                (12000, 1.04, Ease::Smooth),
                (17000, 0.96, Ease::Smooth),
                (20500, -1.0, Ease::Smooth),
                (25000, -0.95, Ease::Smooth),
                (28000, 0.0, Ease::Linear),
            ],
        );
        let camera_zoom = keyed(
            ms,
            &[
                (0, 1.0, Ease::Smooth),
                (5000, 1.0, Ease::Smooth),
                (6300, 0.55, Ease::Smooth),
                (7500, 1.0, Ease::Smooth),
                (12500, 0.8, Ease::Smooth),
                (16500, 1.3, Ease::Smooth),
                (18800, 0.5, Ease::Smooth),
                (20500, 1.0, Ease::Smooth),
                (25000, 1.0, Ease::Smooth),
                (26500, 1.8, Ease::Smooth),
                (28500, 1.0, Ease::Linear),
            ],
        );
        let wobble = keyed(
            ms,
            &[
                (0, 2.0, Ease::Smooth),
                (3500, 14.0, Ease::Smooth),
                (5500, 2.0, Ease::Smooth),
                (11000, 2.0, Ease::Smooth),
                (15000, 18.0, Ease::Smooth),
                (18000, 3.0, Ease::Smooth),
                (26500, 16.0, Ease::Smooth),
                (30000, 2.0, Ease::Linear),
            ],
        );
        let mirror = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (12500, 1.0, Ease::Hold),
                (16000, 0.0, Ease::Hold),
                (25500, 1.0, Ease::Hold),
                (28000, 0.0, Ease::Linear),
            ],
        );
        let excellent_size = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (8000, 30.0, Ease::Smooth),
                (8500, 3.7, Ease::Linear),
                (11000, 4.0, Ease::Smooth),
                (11400, 0.0, Ease::Linear),
            ],
        );
        let belong_size = keyed(
            ms,
            &[
                (0, 0.0, Ease::Hold),
                (21000, 30.0, Ease::Smooth),
                (21500, 3.2, Ease::Linear),
                (24500, 3.45, Ease::Smooth),
                (24900, 0.0, Ease::Linear),
            ],
        );

        for row in 0..leds.height {
            for column in 0..leds.width {
                let x = column as f32;
                let y = row as f32;
                let color = {
                    // This is rainbow-chaos for a projector: 16:9, 28 times the LEDs and no regard for the chip.
                    // Whole numbers of turns, tiles and waves per loop keep the end of the loop equal to its start.
                    let turn = 6.283185;
                    let center_x = width * 0.5;
                    let center_y = height * 0.5;

                    // Layer: tv glitch, first part. A tear rolls down and drags the lines around it sideways, and
                    // blocks of lines jump.
                    let second = progress * 30.0;
                    let slip = fract(second) * 1.4;
                    let is_slipping = slip < 1.0 && random(floor(second), 1.0, 136.0) < chaos * 0.7;
                    let tear = if is_slipping { slip * (height + 120.0) - 60.0 } else { -1000.0 };
                    let torn = max(0.0, 1.0 - abs(y - tear) / 50.0);
                    let tick = floor(progress * 900.0);
                    let jump = floor(progress * 180.0);
                    let block = floor(y / 20.0);
                    let is_jumping =
                        random(floor(jump / 6.0), 4.0, 21.0) < chaos * 0.6 && random(block, jump, 22.0) < 0.2;
                    let jumped = if is_jumping { floor((random(block, jump, 23.0) - 0.5) * 200.0) } else { 0.0 };
                    let column = x
                        + jumped
                        + floor(torn * torn * torn * 150.0 + (random(floor(y / 2.0), tick, 2.0) - 0.5) * 36.0 * torn);

                    // Layer: camera. It rolls, zooms, wobbles and sometimes shows everything four times, as in a
                    // mirror.
                    let is_mirrored = mirror > 0.5;
                    let lens_x = if is_mirrored { abs(column - center_x) - width * 0.25 } else { column - center_x };
                    let lens_y = if is_mirrored { abs(y - center_y) - height * 0.25 } else { y - center_y };
                    let wobbled_x = lens_x + wobble * sin(lens_y * 0.03 + progress * 24.0 * turn);
                    let wobbled_y = lens_y + wobble * sin(lens_x * 0.02 - progress * 18.0 * turn);
                    let roll_cos = cos(camera_turn * turn) / camera_zoom;
                    let roll_sin = sin(camera_turn * turn) / camera_zoom;
                    let world_x = wobbled_x * roll_cos - wobbled_y * roll_sin + center_x;
                    let world_y = wobbled_x * roll_sin + wobbled_y * roll_cos + center_y;

                    // Layer: backdrop, five scenes that melt into each other
                    let backdrop = {
                        let from_x = world_x - center_x - 110.0 * sin(progress * 3.0 * turn);
                        let from_y = world_y - center_y - 60.0 * sin(progress * 4.0 * turn);
                        let radius = hypot(from_x, from_y);
                        let angle = atan2(from_y, from_x) / turn;
                        let clock = progress * 10.0;
                        let melted = smoothstep(0.7, 1.0, fract(clock));
                        let is_next = noise(world_x * 0.03, world_y * 0.03, floor(clock)) < melted;
                        let scene = (floor(clock) + if is_next { 1.0 } else { 0.0 }) % 5.0;
                        let there = abs(2.0 * progress - 1.0);
                        let across = abs(2.0 * fract(progress + 0.25) - 1.0);
                        let picture = if scene == 0.0 {
                            // Tunnel
                            let depth = 160.0 / (radius + 12.0);
                            let rings = sin((depth * 1.5 + progress * 36.0) * turn);
                            let spokes = sin((angle * 8.0 + depth * 0.5 - progress * 9.0) * turn);
                            let checker = smoothstep(-0.25, 0.25, rings * spokes);
                            hsv(
                                depth * 0.35 + angle + progress * 8.0,
                                1.0,
                                (0.12 + 0.88 * checker) * min(1.0, radius / 110.0),
                            )
                        } else if scene == 1.0 {
                            // Plasma
                            let cloud = noise(world_x * 0.014 + 9.0 * there, world_y * 0.018, 9.0 * across);
                            let bend = cloud * (0.8 + 1.8 * chaos);
                            let slanted = sin((world_x * 0.006 + bend - progress * 12.0) * turn);
                            let crossing = sin((world_y * 0.009 - world_x * 0.003 + bend + progress * 9.0) * turn);
                            let crest = 0.6 + 0.2 * (slanted + crossing);
                            hsv(cloud * 2.0 + slanted * 0.15 + progress * 6.0, 1.0, crest * crest)
                        } else if scene == 2.0 {
                            // Kaleidoscope
                            let folded = abs(fract(angle * 8.0 + progress * 6.0) - 0.5) / 8.0 * turn;
                            let glass_x = radius * cos(folded);
                            let glass_y = radius * sin(folded);
                            let shard = sin(glass_x * 0.06 - progress * 20.0 * turn)
                                + sin(glass_y * 0.13 + progress * 14.0 * turn)
                                + sin((glass_x + glass_y) * 0.045 + progress * 10.0 * turn);
                            hsv(
                                shard * 0.22 + radius * 0.002 - progress * 7.0,
                                1.0,
                                0.2 + 0.8 * smoothstep(-0.4, 0.6, sin(shard * 3.5)),
                            )
                        } else if scene == 3.0 {
                            // Wallpaper of Chaosknoten that spins and zooms
                            let zoom = 0.38 + 0.2 * sin(progress * 7.0 * turn);
                            let spin_x =
                                (from_x * cos(progress * 4.0 * turn) - from_y * sin(progress * 4.0 * turn)) * zoom;
                            let spin_y =
                                (from_x * sin(progress * 4.0 * turn) + from_y * cos(progress * 4.0 * turn)) * zoom;
                            let tile_x = floor(spin_x / 36.0);
                            let tile_y = floor(spin_y / 28.0);
                            let wire = bitmap_at(KNOT_WIRE, spin_x - tile_x * 36.0, spin_y - tile_y * 28.0);
                            let hue = random(tile_x, tile_y, 30.0) + progress * 10.0;
                            hsv(hue + 0.5 * wire, 1.0, 0.3 + 0.7 * wire)
                        } else {
                            // Sunburst with twisted rays
                            let ray =
                                angle * 14.0 + sin(radius * 0.018 - progress * 16.0 * turn) * 0.8 + progress * 20.0;
                            let ripple = 0.65 + 0.35 * sin(radius * 0.07 - progress * 40.0 * turn);
                            let is_lit = fract(ray) < 0.5;
                            hsv(
                                floor(ray) / 14.0 + radius * 0.001 + progress * 5.0,
                                1.0,
                                if is_lit { ripple } else { 0.15 },
                            )
                        };
                        picture * BACKDROP_BRIGHTNESS
                    };

                    // Layer: vortices, spinning stars of rainbow arms
                    let vortices = {
                        let cell_x = floor(world_x / 213.0);
                        let cell_y = floor(world_y / 180.0);
                        let phase = random(cell_x, cell_y, 31.0);
                        let from_x = world_x - (cell_x + 0.5) * 213.0 - 40.0 * sin((progress * 7.0 + phase) * turn);
                        let from_y =
                            world_y - (cell_y + 0.5) * 180.0 - 25.0 * sin((progress * 9.0 + phase * 3.0) * turn);
                        let distance = hypot(from_x, from_y);
                        if distance < 65.0 {
                            let angle = atan2(from_y, from_x) / turn;
                            let way = if phase < 0.5 { -1.0 } else { 1.0 };
                            let arms = 0.5 + 0.5 * sin((angle * 4.0 * way + distance * 0.03 - progress * 40.0) * turn);
                            let fade = 1.0 - distance / 65.0;
                            backdrop * (1.0 - fade)
                                + hsv(angle + distance * 0.012 - progress * 15.0, 1.0, arms * fade * VORTEX_BRIGHTNESS)
                        } else {
                            backdrop
                        }
                    };

                    // Layer: shock waves, two at a time from random places
                    let shock = {
                        let clock_a = progress * 24.0;
                        let clock_b = progress * 17.0 + 0.5;
                        let wave_a = floor(clock_a) % 24.0;
                        let wave_b = floor(clock_b) % 17.0;
                        let age_a = fract(clock_a);
                        let age_b = fract(clock_b);
                        let far_a = hypot(
                            world_x - width * random(wave_a, 1.0, 8.0),
                            world_y - height * random(wave_a, 2.0, 8.0),
                        );
                        let far_b = hypot(
                            world_x - width * random(wave_b, 3.0, 8.0),
                            world_y - height * random(wave_b, 4.0, 8.0),
                        );
                        let off_a = (far_a - age_a * 420.0) / 14.0;
                        let off_b = (far_b - age_b * 420.0) / 14.0;
                        vortices
                            + hsv(
                                age_a * 2.0 + wave_a * 0.3,
                                0.7,
                                exp(-off_a * off_a) * (1.0 - age_a) * SHOCK_BRIGHTNESS,
                            )
                            + hsv(
                                age_b * 2.0 + wave_b * 0.4,
                                0.7,
                                exp(-off_b * off_b) * (1.0 - age_b) * SHOCK_BRIGHTNESS,
                            )
                    };

                    // Layer: big knot, the Chaosknoten of the Chaos Computer Club tumbling through the middle
                    let big_knot = {
                        let from_x = world_x - center_x - 170.0 * sin(progress * 5.0 * turn);
                        let from_y = world_y - center_y - 70.0 * sin(progress * 7.0 * turn + 1.0);
                        let tilt = 0.6 * sin(progress * 11.0 * turn);
                        let size = 7.0 + 2.5 * sin(progress * 13.0 * turn);
                        let knot_x = (from_x * cos(tilt) - from_y * sin(tilt)) / size + 16.0;
                        let knot_y = (from_x * sin(tilt) + from_y * cos(tilt)) / size + 12.0;
                        if bitmap_at(KNOT_WIRE, knot_x, knot_y) > 0.5 {
                            hsv(knot_x * 0.03 - progress * 20.0, 0.35, 1.0)
                        } else if bitmap_at(KNOT_WIRE, knot_x - 0.8, knot_y - 0.8) > 0.5 {
                            rgb(0.0, 0.0, 0.0)
                        } else {
                            shock
                        }
                    };

                    // Layer: critters, unicorns, nyan cats and winkekatzen in four sizes. Each size is a grid of tiles
                    // with one critter each, and every other lane runs the other way. First find the closest one that
                    // covers this LED, then colour only that.
                    let step = floor(progress * 240.0);
                    let small_lane = floor(world_y / 40.0);
                    let small_ahead = if small_lane % 2.0 == 0.0 { world_x } else { width - world_x };
                    let small_along = small_ahead / 1.0 - progress * 24.0 * 100.0 + 37.0 * small_lane;
                    let small_tile = floor(small_along / 100.0);
                    let small_who = small_tile - 12.0 * floor(small_tile / 12.0);
                    let small_kind = (small_who + abs(small_lane)) % 3.0;
                    let small_phase = random(small_who, small_lane, 60.0);
                    let small_stride = fract(progress * 45.0 + small_phase);
                    let small_pose = if small_kind == 1.0 {
                        (step + small_who) % 4.0
                    } else if small_stride < 0.5 {
                        0.0
                    } else {
                        2.0
                    };
                    let small_x = floor(small_along - small_tile * 100.0) - 56.0;
                    let small_hop = floor(32.0 * small_stride * (1.0 - small_stride));
                    let small_y = floor(world_y / 1.0 - small_lane * 40.0) - 8.0 + small_hop;
                    let small_covers = if small_kind == 0.0 {
                        if small_pose < 2.0 {
                            bitmap_at(UNICORN_GATHERED, small_x, small_y)
                        } else {
                            bitmap_at(UNICORN_STRETCHED, small_x, small_y)
                        }
                    } else if small_kind == 1.0 {
                        let ripple = (floor(small_x / 6.0) + 30.0 + small_pose) % 2.0;
                        let is_trail = small_x < 12.0 && small_y >= 1.0 - ripple && small_y < 16.0 - ripple;
                        let head_x = small_x - 21.0 - floor(small_pose / 2.0);
                        let head = bitmap_at(NYAN_HEAD, head_x, small_y - 5.0 + floor((small_pose + 1.0) / 2.0) % 2.0);
                        let body = if small_pose < 2.0 {
                            bitmap_at(NYAN_TAIL_UP, small_x, small_y)
                        } else {
                            bitmap_at(NYAN_TAIL_DOWN, small_x, small_y)
                        };
                        if is_trail { 1.0 } else { max(head, body) }
                    } else if small_kind == 2.0 {
                        if small_pose < 2.0 {
                            bitmap_at(KATZE_PAW_UP, small_x, small_y)
                        } else {
                            bitmap_at(KATZE_PAW_DOWN, small_x, small_y)
                        }
                    } else {
                        0.0
                    };
                    let middle_lane = floor(world_y / 72.0);
                    let middle_ahead = if middle_lane % 2.0 == 0.0 { world_x } else { width - world_x };
                    let middle_along = middle_ahead / 2.0 - progress * 24.0 * 100.0 + 37.0 * middle_lane;
                    let middle_tile = floor(middle_along / 100.0);
                    let middle_who = middle_tile - 12.0 * floor(middle_tile / 12.0);
                    let middle_kind = (middle_who + abs(middle_lane)) % 3.0;
                    let middle_phase = random(middle_who, middle_lane, 61.0);
                    let middle_stride = fract(progress * 45.0 + middle_phase);
                    let middle_pose = if middle_kind == 1.0 {
                        (step + middle_who) % 4.0
                    } else if middle_stride < 0.5 {
                        0.0
                    } else {
                        2.0
                    };
                    let middle_x = floor(middle_along - middle_tile * 100.0) - 56.0;
                    let middle_hop = floor(32.0 * middle_stride * (1.0 - middle_stride));
                    let middle_y = floor(world_y / 2.0 - middle_lane * 36.0) - 8.0 + middle_hop;
                    let middle_covers = if middle_kind == 0.0 {
                        if middle_pose < 2.0 {
                            bitmap_at(UNICORN_GATHERED, middle_x, middle_y)
                        } else {
                            bitmap_at(UNICORN_STRETCHED, middle_x, middle_y)
                        }
                    } else if middle_kind == 1.0 {
                        let ripple = (floor(middle_x / 6.0) + 30.0 + middle_pose) % 2.0;
                        let is_trail = middle_x < 12.0 && middle_y >= 1.0 - ripple && middle_y < 16.0 - ripple;
                        let head_x = middle_x - 21.0 - floor(middle_pose / 2.0);
                        let head =
                            bitmap_at(NYAN_HEAD, head_x, middle_y - 5.0 + floor((middle_pose + 1.0) / 2.0) % 2.0);
                        let body = if middle_pose < 2.0 {
                            bitmap_at(NYAN_TAIL_UP, middle_x, middle_y)
                        } else {
                            bitmap_at(NYAN_TAIL_DOWN, middle_x, middle_y)
                        };
                        if is_trail { 1.0 } else { max(head, body) }
                    } else if middle_kind == 2.0 {
                        if middle_pose < 2.0 {
                            bitmap_at(KATZE_PAW_UP, middle_x, middle_y)
                        } else {
                            bitmap_at(KATZE_PAW_DOWN, middle_x, middle_y)
                        }
                    } else {
                        0.0
                    };
                    let large_lane = floor(world_y / 180.0);
                    let large_ahead = if large_lane % 2.0 == 0.0 { world_x } else { width - world_x };
                    let large_along = large_ahead / 4.0 - progress * 12.0 * 100.0 + 37.0 * large_lane;
                    let large_tile = floor(large_along / 100.0);
                    let large_who = large_tile - 12.0 * floor(large_tile / 12.0);
                    let large_kind = if large_who % 2.0 == 0.0 { large_who / 2.0 % 3.0 } else { 3.0 };
                    let large_phase = random(large_who, large_lane, 62.0);
                    let large_stride = fract(progress * 45.0 + large_phase);
                    let large_pose = if large_kind == 1.0 {
                        (step + large_who) % 4.0
                    } else if large_stride < 0.5 {
                        0.0
                    } else {
                        2.0
                    };
                    let large_x = floor(large_along - large_tile * 100.0) - 56.0;
                    let large_hop = floor(32.0 * large_stride * (1.0 - large_stride));
                    let large_y = floor(world_y / 4.0 - large_lane * 45.0) - 8.0 + large_hop;
                    let large_covers = if large_kind == 0.0 {
                        if large_pose < 2.0 {
                            bitmap_at(UNICORN_GATHERED, large_x, large_y)
                        } else {
                            bitmap_at(UNICORN_STRETCHED, large_x, large_y)
                        }
                    } else if large_kind == 1.0 {
                        let ripple = (floor(large_x / 6.0) + 30.0 + large_pose) % 2.0;
                        let is_trail = large_x < 12.0 && large_y >= 1.0 - ripple && large_y < 16.0 - ripple;
                        let head_x = large_x - 21.0 - floor(large_pose / 2.0);
                        let head = bitmap_at(NYAN_HEAD, head_x, large_y - 5.0 + floor((large_pose + 1.0) / 2.0) % 2.0);
                        let body = if large_pose < 2.0 {
                            bitmap_at(NYAN_TAIL_UP, large_x, large_y)
                        } else {
                            bitmap_at(NYAN_TAIL_DOWN, large_x, large_y)
                        };
                        if is_trail { 1.0 } else { max(head, body) }
                    } else if large_kind == 2.0 {
                        if large_pose < 2.0 {
                            bitmap_at(KATZE_PAW_UP, large_x, large_y)
                        } else {
                            bitmap_at(KATZE_PAW_DOWN, large_x, large_y)
                        }
                    } else {
                        0.0
                    };
                    let giant_lane = floor(world_y / 360.0);
                    let giant_ahead = if giant_lane % 2.0 == 0.0 { world_x } else { width - world_x };
                    let giant_along = giant_ahead / 8.0 - progress * 12.0 * 100.0 + 37.0 * giant_lane;
                    let giant_tile = floor(giant_along / 100.0);
                    let giant_who = giant_tile - 12.0 * floor(giant_tile / 12.0);
                    let giant_kind = if giant_who % 4.0 == 0.0 { giant_who / 4.0 } else { 3.0 };
                    let giant_phase = random(giant_who, giant_lane, 63.0);
                    let giant_stride = fract(progress * 45.0 + giant_phase);
                    let giant_pose = if giant_kind == 1.0 {
                        (step + giant_who) % 4.0
                    } else if giant_stride < 0.5 {
                        0.0
                    } else {
                        2.0
                    };
                    let giant_x = floor(giant_along - giant_tile * 100.0) - 56.0;
                    let giant_hop = floor(32.0 * giant_stride * (1.0 - giant_stride));
                    let giant_y = floor(world_y / 8.0 - giant_lane * 45.0) - 8.0 + giant_hop;
                    let giant_covers = if giant_kind == 0.0 {
                        if giant_pose < 2.0 {
                            bitmap_at(UNICORN_GATHERED, giant_x, giant_y)
                        } else {
                            bitmap_at(UNICORN_STRETCHED, giant_x, giant_y)
                        }
                    } else if giant_kind == 1.0 {
                        let ripple = (floor(giant_x / 6.0) + 30.0 + giant_pose) % 2.0;
                        let is_trail = giant_x < 12.0 && giant_y >= 1.0 - ripple && giant_y < 16.0 - ripple;
                        let head_x = giant_x - 21.0 - floor(giant_pose / 2.0);
                        let head = bitmap_at(NYAN_HEAD, head_x, giant_y - 5.0 + floor((giant_pose + 1.0) / 2.0) % 2.0);
                        let body = if giant_pose < 2.0 {
                            bitmap_at(NYAN_TAIL_UP, giant_x, giant_y)
                        } else {
                            bitmap_at(NYAN_TAIL_DOWN, giant_x, giant_y)
                        };
                        if is_trail { 1.0 } else { max(head, body) }
                    } else if giant_kind == 2.0 {
                        if giant_pose < 2.0 {
                            bitmap_at(KATZE_PAW_UP, giant_x, giant_y)
                        } else {
                            bitmap_at(KATZE_PAW_DOWN, giant_x, giant_y)
                        }
                    } else {
                        0.0
                    };
                    let is_giant = giant_covers > 0.5;
                    let is_large = !is_giant && large_covers > 0.5;
                    let is_middle = !is_giant && !is_large && middle_covers > 0.5;
                    let is_small = !is_giant && !is_large && !is_middle && small_covers > 0.5;
                    let critters = if is_giant || is_large || is_middle || is_small {
                        let kind = if is_giant {
                            giant_kind
                        } else if is_large {
                            large_kind
                        } else if is_middle {
                            middle_kind
                        } else {
                            small_kind
                        };
                        let left = if is_giant {
                            giant_x
                        } else if is_large {
                            large_x
                        } else if is_middle {
                            middle_x
                        } else {
                            small_x
                        };
                        let top = if is_giant {
                            giant_y
                        } else if is_large {
                            large_y
                        } else if is_middle {
                            middle_y
                        } else {
                            small_y
                        };
                        let pose = if is_giant {
                            giant_pose
                        } else if is_large {
                            large_pose
                        } else if is_middle {
                            middle_pose
                        } else {
                            small_pose
                        };
                        let who = if is_giant {
                            giant_who
                        } else if is_large {
                            large_who
                        } else if is_middle {
                            middle_who
                        } else {
                            small_who
                        };
                        let light = if is_small {
                            0.6
                        } else if is_middle {
                            0.85
                        } else {
                            1.0
                        };
                        let is_first_pose = pose < 2.0;
                        let color = if kind == 0.0 {
                            let coat = if is_first_pose {
                                bitmap_at(UNICORN_GATHERED_COAT, left, top)
                            } else {
                                bitmap_at(UNICORN_STRETCHED_COAT, left, top)
                            };
                            let pink = if is_first_pose {
                                bitmap_at(UNICORN_GATHERED_PINK, left, top)
                            } else {
                                bitmap_at(UNICORN_STRETCHED_PINK, left, top)
                            };
                            if bitmap_at(UNICORN_MANE, left, top) > 0.5 {
                                hsv(top * 0.07 - left * 0.03 - progress * 60.0, 1.0, 1.0)
                            } else if bitmap_at(UNICORN_HORN, left, top) > 0.5 {
                                rgb(1.0, 0.7, 0.0)
                            } else {
                                rgb(0.95, 0.95, 1.0) * coat + rgb(1.0, 0.3, 0.55) * pink
                            }
                        } else if kind == 1.0 {
                            let head_x = left - 21.0 - floor(pose / 2.0);
                            let head_y = top - 5.0 + floor((pose + 1.0) / 2.0) % 2.0;
                            let body = if is_first_pose {
                                bitmap_at(NYAN_TAIL_UP, left, top)
                            } else {
                                bitmap_at(NYAN_TAIL_DOWN, left, top)
                            };
                            let gray = rgb(0.52, 0.52, 0.58);
                            if bitmap_at(NYAN_HEAD, head_x, head_y) > 0.5 {
                                gray * bitmap_at(NYAN_FACE, head_x, head_y)
                                    + rgb(1.0, 0.25, 0.25) * bitmap_at(NYAN_CHEEKS, head_x, head_y)
                                    + rgb(1.0, 1.0, 1.0) * bitmap_at(NYAN_EYES, head_x, head_y)
                            } else if body > 0.5 {
                                if bitmap_at(NYAN_FROSTING, left, top) > 0.5 {
                                    rgb(1.0, 0.42, 0.75)
                                } else if bitmap_at(NYAN_SPRINKLES, left, top) > 0.5 {
                                    rgb(0.75, 0.0, 0.25)
                                } else if bitmap_at(NYAN_CRUST, left, top) > 0.5 {
                                    rgb(1.0, 0.62, 0.25)
                                } else {
                                    gray * if is_first_pose {
                                        bitmap_at(NYAN_UP_FUR, left, top)
                                    } else {
                                        bitmap_at(NYAN_DOWN_FUR, left, top)
                                    }
                                }
                            } else {
                                let ripple = (floor(left / 6.0) + 30.0 + pose) % 2.0;
                                let stripe = floor((top - 1.0 + ripple) / 2.5);
                                hsv(if stripe < 4.0 { stripe * 0.09 } else { stripe * 0.13 + 0.08 }, 1.0, 1.0)
                            }
                        } else if bitmap_at(KATZE_RED, left, top) > 0.5 {
                            rgb(0.9, 0.0, 0.05)
                        } else if bitmap_at(KATZE_GOLD, left, top) > 0.5 {
                            rgb(1.0, 0.68, 0.0) * (0.75 + 0.25 * sin((progress * 60.0 - (left + top) * 0.06) * turn))
                        } else {
                            let fur = if is_first_pose {
                                bitmap_at(KATZE_UP_FUR, left, top)
                            } else {
                                bitmap_at(KATZE_DOWN_FUR, left, top)
                            };
                            let coat = if who % 2.0 == 0.0 { WHITE_FUR } else { GOLD_FUR };
                            coat * fur + rgb(1.0, 0.35, 0.45) * bitmap_at(KATZE_BLUSH, left, top)
                        };
                        color * light
                    } else {
                        big_knot
                    };

                    // Layer: confetti, tumbling down in front of the critters
                    let confetti = {
                        let strip = floor(column / 16.0);
                        let fall = y - progress * (3.0 + floor(random(strip, 1.0, 40.0) * 5.0)) * height;
                        let row = floor(fall / 20.0);
                        let piece = row - 18.0 * floor(row / 18.0);
                        if random(strip, piece, 41.0) < CONFETTI_DENSITY {
                            let sway = 4.0 * sin((progress * 30.0 + random(strip, piece, 42.0)) * turn);
                            let from_x = column - strip * 16.0 - 8.0 - sway;
                            let from_y = fall - row * 20.0 - 10.0;
                            let flip = abs(sin((progress * 45.0 + random(strip, piece, 43.0)) * turn));
                            if abs(from_x) < 3.5 && abs(from_y) < 0.6 + 3.0 * flip {
                                hsv(random(strip, piece, 44.0), 0.85, 0.5 + 0.5 * flip)
                            } else {
                                critters
                            }
                        } else {
                            critters
                        }
                    };

                    // Layer: slogans, a ribbon of hopping letters along the bottom that dims what is behind it
                    let slogans = {
                        let ribbon = 420.0;
                        let along = column / 5.0 + progress * floor(TEXT_SPEED) * ribbon;
                        let text_x = floor(along - ribbon * floor(along / ribbon));
                        let letter = floor(text_x / 6.0);
                        let on_all_your = text_x < 180.0;
                        let text_y = (y - height + 48.0 + 7.0 * sin((letter * 0.15 + progress * 30.0) * turn)) / 5.0;
                        if y >= height - 60.0 && (on_all_your || text_x >= 220.0 && text_x < 376.0) {
                            let lit = if on_all_your {
                                bitmap_at(ALL_YOUR_LEDS, text_x, text_y)
                            } else {
                                bitmap_at(BE_EXCELLENT, text_x - 220.0, text_y)
                            };
                            mix(confetti * 0.3, TEXT_COLOR, lit)
                        } else {
                            confetti
                        }
                    };

                    // Layer: winke winke, rainbow letters that fly the other way along the top
                    let winke = {
                        let ribbon = 100.0;
                        let along = column / 5.0 - progress * floor(TEXT_SPEED + 4.0) * ribbon;
                        let text_x = floor(along - ribbon * floor(along / ribbon));
                        if text_x < 66.0 && y < 60.0 {
                            let text_y =
                                (y - 12.0 - 7.0 * sin((floor(text_x / 6.0) * 0.18 - progress * 45.0) * turn)) / 5.0;
                            mix(
                                slogans * 0.3,
                                hsv(text_x * 0.03 - progress * 30.0, 0.55, 1.0),
                                bitmap_at(WINKE_WINKE, text_x, text_y),
                            )
                        } else {
                            slogans
                        }
                    };

                    // Layer: slam, a slogan that crashes onto the screen. The sizes are those of its letters, 0
                    // hides it.
                    let slam = {
                        let is_excellent = excellent_size > 0.0;
                        let size = max(0.01, max(excellent_size, belong_size));
                        let half = if is_excellent { 77.5 } else { 90.0 };
                        let shake = random(tick, 1.0, 50.0) * 4.0 - 2.0;
                        let text_x = (column - center_x + shake) / size + half;
                        let text_y = (y - center_y + 12.0 * sin((x * 0.003 + progress * 30.0) * turn)) / size + 3.5;
                        let far = max(abs(text_x - half) - half, abs(text_y - 3.5) - 3.5);
                        if max(excellent_size, belong_size) > 0.0 && far < 3.0 {
                            let lit = if is_excellent {
                                bitmap_at(BE_EXCELLENT, text_x, text_y)
                            } else {
                                bitmap_at(ALL_YOUR_LEDS, text_x, text_y)
                            };
                            let shadow = if is_excellent {
                                bitmap_at(BE_EXCELLENT, text_x - 0.7, text_y - 0.7)
                            } else {
                                bitmap_at(ALL_YOUR_LEDS, text_x - 0.7, text_y - 0.7)
                            };
                            if lit > 0.5 {
                                hsv(text_x * 0.012 - progress * 30.0, 0.45, 1.0)
                            } else {
                                winke * (0.2 * (1.0 - shadow))
                            }
                        } else {
                            winke
                        }
                    };

                    // Layer: sparkles, small strobing crosses in front of everything
                    let sparkles = {
                        let cell_x = floor(column / 40.0);
                        let cell_y = floor(y / 40.0);
                        let flash = progress * 90.0 + random(cell_x, cell_y, 10.0);
                        let burst = floor(flash) % 90.0;
                        if random(cell_x, cell_y, burst) < SPARKLE_DENSITY * chaos {
                            let away_x = abs(column - cell_x * 40.0 - 12.0 - floor(random(cell_x, burst, 11.0) * 16.0));
                            let away_y = abs(y - cell_y * 40.0 - 12.0 - floor(random(cell_y, burst, 12.0) * 16.0));
                            let cross = max(0.0, 1.0 - away_x * away_y * 0.12 - (away_x + away_y) * 0.08);
                            slam + hsv(
                                random(cell_x, cell_y, burst + 50.0),
                                0.4,
                                1.5 * cross * exp(-fract(flash) * 3.0),
                            )
                        } else {
                            slam
                        }
                    };

                    // Layer: tv glitch, second part. Static and phosphor stripes around the tear, and some blocks that
                    // jump are negatives.
                    if torn > 0.0 {
                        let grain = random(floor((x + 15.0 * random(y, tick, 3.0)) / 6.0), floor(y / 2.0), tick);
                        let snow = if grain < torn * 0.5 { torn * (0.3 + grain) } else { 0.0 };
                        let stripe = floor(x / 2.0) % 3.0;
                        let phosphor = if stripe == 0.0 {
                            rgb(1.0, 0.1, 0.2)
                        } else if stripe == 1.0 {
                            rgb(0.1, 1.0, 0.3)
                        } else {
                            rgb(0.2, 0.3, 1.0)
                        };
                        let line = if floor(y / 2.0) % 2.0 == 0.0 { 1.0 } else { 0.35 };
                        sparkles * (1.0 - torn * (1.0 - line))
                            + phosphor * (torn * line * 0.35)
                            + rgb(0.9, 1.0, 1.0) * snow
                    } else if is_jumping && random(block, jump, 24.0) < 0.3 {
                        rgb(1.0, 1.0, 1.0) - sparkles
                    } else {
                        sparkles
                    }
                };
                leds.set(column, row, color);
            }
        }
        leds.show();
    }
}

const ALL_YOUR_LEDS: &[&str] = &[
    ".###..#.....#...........#...#..###..#...#.####........#.....#####.####...####........###..####..#####.......####..#####.#......###..#...#..####.......#####..###........#...#..####",
    "#...#.#.....#...........#...#.#...#.#...#.#...#.......#.....#.....#...#.#...........#...#.#...#.#...........#...#.#.....#.....#...#.##..#.#.............#...#...#.......#...#.#....",
    "#...#.#.....#............#.#..#...#.#...#.#...#.......#.....#.....#...#.#...........#...#.#...#.#...........#...#.#.....#.....#...#.##..#.#.............#...#...#.......#...#.#....",
    "#####.#.....#.............#...#...#.#...#.####........#.....####..#...#..###........#####.####..####........####..####..#.....#...#.#.#.#.#.###.........#...#...#.......#...#..###.",
    "#...#.#.....#.............#...#...#.#...#.#.#.........#.....#.....#...#.....#.......#...#.#.#...#...........#...#.#.....#.....#...#.#..##.#...#.........#...#...#.......#...#.....#",
    "#...#.#.....#.............#...#...#.#...#.#..#........#.....#.....#...#.....#.......#...#.#..#..#...........#...#.#.....#.....#...#.#..##.#...#.........#...#...#.......#...#.....#",
    "#...#.#####.#####.........#....###...###..#...#.......#####.#####.####..####........#...#.#...#.#####.......####..#####.#####..###..#...#..###..........#....###.........###..####.",
];

const BE_EXCELLENT: &[&str] = &[
    "####..#####.......#####.#...#..####.#####.#.....#.....#####.#...#.#####.......#####..###........#####..###...####.#...#........###..#####.#...#.#####.####.",
    "#...#.#...........#.....#...#.#.....#.....#.....#.....#.....##..#...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#...#",
    "#...#.#...........#......#.#..#.....#.....#.....#.....#.....##..#...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#...#",
    "####..####........####....#...#.....####..#.....#.....####..#.#.#...#...........#...#...#.......####..#####.#.....#####.......#...#...#...#####.####..####.",
    "#...#.#...........#......#.#..#.....#.....#.....#.....#.....#..##...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#.#..",
    "#...#.#...........#.....#...#.#.....#.....#.....#.....#.....#..##...#...........#...#...#.......#.....#...#.#.....#...#.......#...#...#...#...#.#.....#..#.",
    "####..#####.......#####.#...#..####.#####.#####.#####.#####.#...#...#...........#....###........#####.#...#..####.#...#........###....#...#...#.#####.#...#",
];

const KATZE_BLUSH: &[&str] = &[
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "..##............##..........",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
];

const KATZE_DOWN_FUR: &[&str] = &[
    "............................",
    "..##............##..........",
    "..#.#..........#.#..........",
    "..#..#........#..#..........",
    "..#..##########..#..........",
    "..################..........",
    ".##################.........",
    ".####..######..####.........",
    ".###.##.####.##.###...####..",
    ".##################..######.",
    ".#..#####..#####..#..####.#.",
    ".#..###.#..#.###..#..######.",
    "..######.##.######..#####.#.",
    "...##############..#######..",
    "..................#######...",
    "...##..........#########....",
    "..#######..###########......",
    "..####......########........",
    ".####........######.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".####........######.........",
    "..#.#.......##.#.#..........",
    "............................",
];

const KATZE_GOLD: &[&str] = &[
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    ".........##.................",
    ".........##.................",
    "............................",
    "......######................",
    ".....########...............",
    ".....###..###...............",
    ".....###..###...............",
    ".....###..###...............",
    ".....########...............",
    "......######................",
    "............................",
    "............................",
];

const KATZE_PAW_DOWN: &[&str] = &[
    "..##............##..........",
    ".####..........####.........",
    ".#####........#####.........",
    ".##################.........",
    ".##################.........",
    ".##################.........",
    "####################..####..",
    "####################.######.",
    "############################",
    "############################",
    "############################",
    "############################",
    ".###########################",
    "..##########################",
    "...########################.",
    "..#######################...",
    ".#######################....",
    ".#####################......",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    ".##################.........",
    "..################..........",
];

const KATZE_PAW_UP: &[&str] = &[
    "..##............##..###.....",
    ".####..........#########....",
    ".#####........###########...",
    ".#########################..",
    ".#########################..",
    ".#########################..",
    "##########################..",
    "##########################..",
    "#########################...",
    "#########################...",
    "#########################...",
    "#########################...",
    ".########################...",
    "..#######################...",
    "...#####################....",
    "..#####################.....",
    ".#####################......",
    ".####################.......",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    "####################........",
    ".##################.........",
    "..################..........",
];

const KATZE_RED: &[&str] = &[
    "............................",
    "............................",
    "...#............#...........",
    "...##..........##...........",
    "...##..........##...........",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    ".........##.................",
    "............................",
    "............................",
    "............................",
    "....############............",
    ".....####..####.............",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
    "............................",
];

const KATZE_UP_FUR: &[&str] = &[
    "............................",
    "..##............##..........",
    "..#.#..........#.#..###.....",
    "..#..#........#..#.#####....",
    "..#..##########..#.#.#.#....",
    "..################.#####....",
    ".#################.#####....",
    ".####..######..###.#####....",
    ".###.##.####.##.###.###.....",
    ".##################.###.....",
    ".#..#####..#####..#.###.....",
    ".#..###.#..#.###...####.....",
    "..######.##.######.####.....",
    "...##############.#####.....",
    ".................#####......",
    "...##..........#######......",
    "..#######..##########.......",
    "..####......########........",
    ".####........######.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".###..........#####.........",
    ".####........######.........",
    "..#.#.......##.#.#..........",
    "............................",
];

const KNOT_WIRE: &[&str] = &[
    "................................",
    "..###############...............",
    ".##.............##..............",
    ".#..#....#.......#....#..#......",
    ".#...#...#............##..##....",
    ".#....#..##############.#..##...",
    ".#.....#...............#.#..##..",
    ".#......###############.##.###..",
    ".#.....................#.###.#..",
    ".#......###############.##..##..",
    ".#.....#...............#.###.#..",
    ".#....#..##############.##..##..",
    ".#...#...#...........##..###....",
    ".#..#....#.......#...#.##.......",
    ".##.............##....##..#.....",
    "..###############.....#..#......",
    "....................##...##.....",
    "...................##..#..##..#.",
    "...................#...##..####.",
    "..................##...##..#....",
    "..................#...##..##....",
    ".....................##..##.....",
    ".....................#..........",
    "................................",
];

const NYAN_CHEEKS: &[&str] = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..##.........##.",
    "..##.........##.",
    "................",
    "................",
    "................",
];

const NYAN_CRUST: &[&str] = &[
    ".......................................",
    "...........#################...........",
    "..........###.............###..........",
    ".........###...............###.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........##.................##.........",
    ".........###...............###.........",
    "..........###.............###..........",
    "...........#################...........",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
];

const NYAN_DOWN_FUR: &[&str] = &[
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".....###...............................",
    "...#####...............................",
    "..####.................................",
    "..##...................................",
    ".......................................",
    ".......................................",
    "..........#............................",
    "..........###...###.......###..###.....",
    "..........##....##........##...##......",
    ".......................................",
];

const NYAN_EYES: &[&str] = &[
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...#......#.....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const NYAN_FACE: &[&str] = &[
    "................",
    "..##........##..",
    "..###......###..",
    "..####....####..",
    "..############..",
    ".##############.",
    ".##..#####..###.",
    ".##..###.#..###.",
    ".#..#########...",
    ".#..#.##.##.#...",
    "..###.......##..",
    "...##########...",
    "................",
];

const NYAN_FROSTING: &[&str] = &[
    ".......................................",
    ".......................................",
    ".............#############.............",
    "............######.##.#####............",
    "...........##.##############...........",
    "...........###############.#...........",
    "...........#######.#########...........",
    "...........####.############...........",
    "...........###########.#####...........",
    "...........#################...........",
    "...........#.#####.#########...........",
    "...........#################...........",
    "...........####.############...........",
    "............#.######.######............",
    ".............#############.............",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
];

const NYAN_HEAD: &[&str] = &[
    "..##........##..",
    ".####......####.",
    ".#####....#####.",
    ".##############.",
    ".##############.",
    "################",
    "################",
    "################",
    "################",
    "################",
    ".##############.",
    "..############..",
    "...##########...",
];

const NYAN_SPRINKLES: &[&str] = &[
    ".......................................",
    ".......................................",
    ".......................................",
    "..................#..#.................",
    ".............#.........................",
    "..........................#............",
    "..................#....................",
    "...............#.......................",
    "......................#................",
    ".......................................",
    "............#.....#....................",
    ".......................................",
    "...............#.......................",
    ".............#......#..................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
];

const NYAN_TAIL_DOWN: &[&str] = &[
    "...........#################.............",
    "..........###################............",
    ".........#####################...........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    "........#######################..........",
    ".....##########################..........",
    "...############################..........",
    "..#############################..........",
    ".##############################..........",
    ".#####..#######################..........",
    "..##.....#####################...........",
    "..........###################............",
    ".........####################..###.......",
    ".........#####.#####.....##########......",
    ".........####..####......####.####.......",
    "..........##....##........##...##........",
];

const NYAN_TAIL_UP: &[&str] = &[
    "...........#################.............",
    "..........###################............",
    ".........#####################...........",
    "........#######################..........",
    "........#######################..........",
    "..##....#######################..........",
    ".####...#######################..........",
    ".#####..#######################..........",
    "..#####.#######################..........",
    "...############################..........",
    "....###########################..........",
    ".....##########################..........",
    "......#########################..........",
    "........#######################..........",
    ".........#####################...........",
    ".........####################............",
    "........####################.###.........",
    ".......#####.#####.....##########........",
    ".......####..####.......####.####........",
    "........##....##.........##...##.........",
];

const NYAN_UP_FUR: &[&str] = &[
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    "..##...................................",
    "..###..................................",
    "...###.................................",
    "....###................................",
    ".....###...............................",
    "......##...............................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".......................................",
    ".........##............................",
    "........###...###.......###..###.......",
    "........##....##.........##...##.......",
    ".......................................",
];

const UNICORN_GATHERED: &[&str] = &[
    "................................#.",
    "..............................####",
    "......................##..#..####.",
    "....................############..",
    "...................############...",
    "..................############....",
    ".................#############....",
    "...###...........##############...",
    "..######........################..",
    ".########.......#################.",
    "#################################.",
    "#################################.",
    "#####.##########################..",
    "#####.####################.####...",
    "##########################........",
    ".#########################........",
    "..#######################.........",
    "...######################.........",
    "...#######################........",
    "....#..#########.#########........",
    "........#################.........",
    ".........###############..........",
    ".........##############...........",
    "..........############............",
    "...........##########.............",
    "............###..###..............",
];

const UNICORN_GATHERED_COAT: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..........................#.......",
    ".........................##.......",
    "........................####......",
    ".......................######.....",
    "......................####.###....",
    "......................####.####...",
    ".....................###########..",
    ".....................########.....",
    ".........#######....#########.....",
    ".......##########...#####..####...",
    ".......###########..#####.........",
    ".......##################.........",
    ".......##################.........",
    ".......#################..........",
    ".......################...........",
    ".......######....########.........",
    "........#######...#######.........",
    ".........#######.#######..........",
    "..........###.##.######...........",
    "..........###.....####............",
    "...........##.....##..............",
    "..................................",
    "..................................",
];

const UNICORN_GATHERED_PINK: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    ".............................###..",
    ".............................###..",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "................#.................",
    "...............###................",
    ".............##.##................",
    "............###..###..............",
    "..................................",
];

const UNICORN_HORN: &[&str] = &[
    "..................................",
    "................................#.",
    "..............................##..",
    ".............................##...",
    "............................##....",
    "............................#.....",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
];

const UNICORN_MANE: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "......................##..........",
    "....................#####.........",
    "...................#####..........",
    "..................#####...........",
    "..................####............",
    "...###...........#####............",
    "..######.........####.............",
    ".########.......#####.............",
    ".####.###.......####..............",
    ".###.............###..............",
    ".###..............##..............",
    ".####.............................",
    "..####............................",
    "...###............................",
    "....##............................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
];

const UNICORN_STRETCHED: &[&str] = &[
    "................................#.",
    "..............................####",
    "......................##..#..####.",
    "....................############..",
    "...................############...",
    "..................############....",
    ".................#############....",
    "...###...........##############...",
    "..######........################..",
    ".########.......#################.",
    "#################################.",
    "#################################.",
    "#####.##########################..",
    "#####.####################.####...",
    "##########################........",
    ".#########################........",
    "..#######################.........",
    "...########################.......",
    "...##########################.....",
    "..###########....##############...",
    ".##########...........##########..",
    "##########.............#########..",
    "########.................######...",
    ".######..................#####....",
    "..####....................###.....",
    "...##.............................",
];

const UNICORN_STRETCHED_COAT: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..........................#.......",
    ".........................##.......",
    "........................####......",
    ".......................######.....",
    "......................####.###....",
    "......................####.####...",
    ".....................###########..",
    ".....................########.....",
    ".........#######....#########.....",
    ".......##########...#####..####...",
    ".......###########..#####.........",
    ".......##################.........",
    ".......##################.........",
    ".......#################..........",
    ".......################...........",
    "....##.######....##########.......",
    "...###.####...........#######.....",
    "..###.####.............####.##....",
    "..##.###.................###......",
    "....###...................##......",
    ".....#............................",
    "..................................",
    "..................................",
];

const UNICORN_STRETCHED_PINK: &[&str] = &[
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    ".............................###..",
    ".............................###..",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..................................",
    "..............................#...",
    ".#...........................##...",
    ".##.........................#.....",
    "...##.....................###.....",
    "...##.............................",
    "..................................",
];

const WINKE_WINKE: &[&str] = &[
    "#...#.#####.#...#.#...#.#####.......#...#.#####.#...#.#...#.#####",
    "#...#...#...##..#.#..#..#...........#...#...#...##..#.#..#..#....",
    "#...#...#...##..#.#.#...#...........#...#...#...##..#.#.#...#....",
    "#.#.#...#...#.#.#.##....####........#.#.#...#...#.#.#.##....####.",
    "#.#.#...#...#..##.#.#...#...........#.#.#...#...#..##.#.#...#....",
    "##.##...#...#..##.#..#..#...........##.##...#...#..##.#..#..#....",
    "#...#.#####.#...#.#...#.#####.......#...#.#####.#...#.#...#.#####",
];
