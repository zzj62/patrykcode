//! Decorative weather on the compositor clock, without per-frame app updates.
use super::{App, Cx, El};
use opencode_feature_settings::Particles;
use rune::{Beat, Color, Easing, LoopSpec, Sequence, el};

const COUNT: usize = 112;
const STEPS: usize = 40;
type Tracks = [[Beat; STEPS + 1]; COUNT];

// Stagger the start heights and wrap each track only while fully transparent.
const fn paths(mode: Particles) -> Tracks {
    let mut tracks = [[Beat::new(0.0); STEPS + 1]; COUNT];
    let sway = [0.0, 0.72, 1.0, 0.72, 0.0, -0.72, -1.0, -0.72];
    let mut i = 0;
    while i < COUNT {
        let pace = 1.0 + (i * 3 % 7) as f64 * 0.085;
        let mut j = 0;
        while j <= STEPS {
            let k = (j + i * 17) % STEPS;
            let wave = sway[(k + i) % 8];
            let turn = sway[(k * 2 + i) % 8];
            let y = k as f32 * 58.0 - 44.0;
            let (step, x, angle, scale, opacity) = match mode {
                Particles::Petals => (0.72, wave * 23.0, 0.8 * wave + k as f32 * 0.42,
                    0.84 + 0.22 * turn, 0.54 + 0.16 * turn),
                Particles::Rain => (0.075, 0.0, 0.0, 1.0, 0.48),
                Particles::Snow => (0.91, wave * (16 + i % 20) as f32, 0.0, 1.0, 0.58 + 0.16 * wave),
                Particles::Autumn => (0.56, wave * 52.0, wave * 1.4 + k as f32 * 0.6,
                    0.87 + 0.18 * turn, 0.73),
                Particles::Off => unreachable!(),
            };
            tracks[i][j] = Beat::new(j as f64 * step * pace)
                .translate(x, y).rotate(angle).scale(scale)
                .opacity(if k == 0 || k == STEPS - 1 { 0.0 } else { opacity })
                .easing(Easing::LINEAR);
            j += 1;
        }
        i += 1;
    }
    tracks
}

static PETALS: Tracks = paths(Particles::Petals);
static RAIN: Tracks = paths(Particles::Rain);
static SNOW: Tracks = paths(Particles::Snow);
static LEAVES: Tracks = paths(Particles::Autumn);

pub(super) fn layer(s: &App, cx: &Cx<App>) -> Option<El> {
    if !crate::flag("--patrykcode") || !cx.window_focused() || s.settings_open()
        || s.effective_reduced_motion(false)
    {
        return None;
    }
    let mode = s.settings.particles;
    let (key, tracks, spacing) = match mode {
        Particles::Petals => ("petals", &PETALS, 60.0),
        Particles::Rain => ("rain", &RAIN, 32.0),
        Particles::Snow => ("snow", &SNOW, 40.0),
        Particles::Autumn => ("leaves", &LEAVES, 72.0),
        Particles::Off => return None,
    };
    let [_, _, width, height] = cx.layout_with("window-body", |r| r)?;
    let tuning = s.settings.particle_tuning[mode as usize];
    if tuning.amount == 0 { return None; }
    // Rotate the emission plane, projecting both window dimensions onto it.
    // The paths stay static and only their clock rate changes with speed.
    let angle = -(tuning.direction as f32).to_radians();
    let (sin, cos) = angle.abs().sin_cos();
    let span = width * cos + height * sin;
    let depth = height * cos + width * sin;
    let count = ((span / spacing * tuning.amount as f32 / 100.0).round() as usize).clamp(1, COUNT);
    let mut layer = el().key(key).absolute((width - span) * 0.5, (height - depth) * 0.5)
        .size(span, depth).rotate(angle).inert().a11y_hidden().unmirrored();
    for (i, track) in tracks[..count].iter().enumerate() {
        let x = span * (i as f32 + 0.5) / count as f32;
        let size = 8.0 + (i * 5 % 7) as f32;
        let shape = match mode {
            Particles::Petals => {
                let tint = [0xff86ac, 0xffb3c7, 0xf793b9][i % 3];
                el().size(size, size * 0.62).corners([size, size * 0.12, size, size * 0.45])
                    .linear_gradient(1.1, [(0.0, Color::srgb(0xffe6ec)), (1.0, Color::srgb(tint))])
            }
            Particles::Rain => el().size(1.2, size * 2.8).radius(0.6)
                .gradient(Color::srgb(0x9ecfff).alpha(0.0), Color::srgb(0xbcdfff)),
            Particles::Snow => {
                let diameter = 2.0 + (i % 5) as f32;
                el().size(diameter, diameter).radius(diameter / 2.0).fill(Color::srgb(0xe4f3ff))
            }
            Particles::Autumn => {
                let (light, dark) = [(0xffcd6c, 0xd86927), (0xff9260, 0xbb3b25), (0xffdb70, 0xd69424)][i % 3];
                el().size(size * 1.32, size * 0.8).corners([size, 0.0, size, 0.0])
                    .gradient(Color::srgb(light), Color::srgb(dark))
                    .child(el().absolute(-2.0, size * 0.76).size(size * 1.48, 0.9)
                        .origin(0.0, 0.5).rotate(-0.49).fill(Color::srgb(dark)))
            }
            Particles::Off => unreachable!(),
        };
        let mut motion = LoopSpec::sequence(Sequence::new(track).repeating().fps(24.0)).essential(true);
        motion.period *= 100.0 / f64::from(tuning.speed);
        layer = layer.child(shape.absolute(x, 0.0).looping(motion));
    }
    Some(layer)
}
