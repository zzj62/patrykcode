//! Per-window video background for the chat and new-session pages.
use super::*;
use crate::popup::{self, Item, Menu, MenuButton as _};

const KEY: &str = "chat-background";

struct Clip {
    id: &'static str,
    label: &'static str,
    ratio: f32,
}

impl Clip {
    fn path(&self) -> std::path::PathBuf {
        let exe = std::env::current_exe().unwrap_or_default();
        let base = exe.parent().unwrap_or_else(|| std::path::Path::new("."));
        let assets = base.join("assets/backgrounds");
        if assets.is_dir() { return assets.join(self.id); }
        base.join("../../apps/desktop/assets/backgrounds").join(self.id)
    }

    fn cover(&self, width: f32, height: f32) -> (f32, f32) {
        let w = width.max(height * self.ratio).max(1.0);
        (w, w / self.ratio)
    }
}

static CLIPS: [Clip; 6] = [
    Clip { id: "mtb", label: "Vídeo 1 · MTB", ratio: 1.0 },
    Clip { id: "retratos", label: "Vídeo 2 · Retratos", ratio: 1.0 },
    Clip { id: "focus", label: "Vídeo 3 · Enfoque", ratio: 7.0 / 4.0 },
    Clip { id: "night", label: "Vídeo 4 · Noche", ratio: 16.0 / 9.0 },
    Clip { id: "clip5", label: "Vídeo 5", ratio: 1.0 },
    Clip { id: "clip6", label: "Vídeo 6", ratio: 1.0 },
];

#[derive(Default)]
pub(crate) struct Backdrop {
    active: Option<(&'static Clip, rune::Player)>,
    muted: bool,
    audio: Option<rune::AudioClipPlayer>,
}

pub(super) fn enabled(s: &App) -> bool {
    s.backdrop.active.is_some()
}

pub(super) fn button(p: &Pal) -> El {
    row().key(KEY).role("button").label("Fondo del chat").h(28.0)
        .center_y().px(8.0).gap(4.0).radius(8.0).hover(p.hover).focus_inset(p)
        .no_window_drag().menu_button(KEY, open)
        .child(el().size(8.0, 8.0).radius(4.0).fill(p.accent))
        .child(text("Fondo").font(UI).color(p.muted))
        .child(icon(&ic::CHEVRON_DOWN, 14.0).color(p.icon_muted))
}

fn open(s: &mut App, tx: &mut Tx) {
    let current = s.backdrop.active.as_ref().map(|(clip, _)| clip.id);
    let mut menu = Menu::new("Fondo del chat").min_width(208.0).gap(6.0)
        .item(Item::new("default", "Predeterminado").checked(current.is_none()));
    for clip in &CLIPS {
        menu = menu.item(Item::new(clip.id, clip.label).enabled(clip.path().with_extension("glass.mp4").is_file()).checked(current == Some(clip.id)));
    }
    menu = menu.separator().item(Item::new("mute", "Silenciar vídeo")
        .checked(s.backdrop.muted).enabled(current.is_some()));
    popup::open_drawn(s, menu, KEY, tx, |app: &mut App, picked, tx| {
        let Some(key) = picked else { return };
        select(app, key, tx);
    });
}

fn select(app: &mut App, key: &str, tx: &mut Tx) {
    apply(app, key);
    let muted = app.backdrop.muted;
    let id = app.backdrop.active.as_ref().map_or("", |(clip, _)| clip.id);
    app.change_settings(|settings| {
        settings.wallpaper = id.into();
        settings.wallpaper_muted = muted;
    });
    tx.settle();
}

pub(crate) fn restore(app: &mut App) -> bool {
    if !app.persists() || !crate::flag("--patrykcode") { return false; }
    app.backdrop.muted = app.settings.wallpaper_muted;
    let Some(clip) = CLIPS.iter().find(|c| c.id == app.settings.wallpaper) else { return false };
    apply(app, clip.id);
    true
}

fn apply(app: &mut App, key: &str) {
    let bg = &mut *app.backdrop;
    if key == "mute" {
        bg.muted = !bg.muted;
        if let Some(audio) = &bg.audio {
            audio.set_muted(bg.muted);
        } else if let Some((_, player)) = &bg.active {
            player.set_muted(bg.muted);
        }
    } else {
        if let Some(audio) = bg.audio.take() {
            #[cfg(debug_assertions)]
            if std::env::var_os("PATRYKCODE_AUDIO_TRACE").is_some() {
                eprintln!("Backdrop audio: {:?}, loops={}, frame={}", audio.state(), audio.loop_count(), audio.frame_position());
            }
            audio.stop();
        }
        if let Some((_, player)) = bg.active.take() {
            player.pause();
        }
        if let Some(clip) = CLIPS.iter().find(|c| c.id == key && c.path().with_extension("glass.mp4").is_file()) {
            let path = clip.path();
            // The audio device drives the loop even when Windows stops painting the window.
            // Fall back to the MP4 audio if the separate track or output is unavailable.
            let audio = rune::AudioClip::from_file(path.with_extension("wav")).ok()
                .and_then(|clip| {
                    // Allow for coarse Windows timer ticks when the window is occluded.
                    let spec = rune::AudioOutputSpec::new(rune::SampleFormat::F32, clip.sample_rate(), clip.channels())
                        .target_latency(std::time::Duration::from_millis(60));
                    rune::AudioClipPlayer::open_with_spec(clip, spec).ok()
                });
            let path = path.with_extension("glass.mp4");
            let player = if audio.is_some() {
                rune::Player::video_only(rune::MediaSource::File(path))
            } else {
                let player = rune::Player::file(path);
                player.set_muted(bg.muted);
                player.set_volume(0.5);
                player
            };
            player.set_looping(true);
            player.play();
            if let Some(track) = &audio {
                track.set_looping(true);
                track.set_volume(0.5);
                track.set_muted(bg.muted);
                track.play();
            }
            bg.audio = audio;
            bg.active = Some((clip, player));
        }
    }
}

pub(crate) fn shortcut(s: &mut App, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    let mods = ev.mods;
    if !(mods.ctrl || mods.cmd) || mods.alt || mods.shift || mods.logo
        || s.settings_open() || !matches!(&*s.route, Route::Draft(_) | Route::Session { .. })
    {
        return false;
    }
    let forward = match &ev.key {
        Key::Command('.') => true,
        Key::Command(',') => false,
        Key::Text(t) if t == "." => true,
        Key::Text(t) if t == "," => false,
        _ => return false,
    };
    // Index zero is the static background. Both directions wrap around.
    let current = s.backdrop.active.as_ref()
        .and_then(|(active, _)| CLIPS.iter().position(|clip| clip.id == active.id))
        .map_or(0, |i| i + 1);
    let step = if forward { 1 } else { CLIPS.len() };
    let next = (1..=CLIPS.len() + 1).map(|i| (current + i * step) % (CLIPS.len() + 1))
        .find(|&i| i == 0 || CLIPS[i - 1].path().with_extension("glass.mp4").is_file()).unwrap_or(0);
    let key = if next == 0 { "default" } else { CLIPS[next - 1].id };
    select(s, key, tx);
    true
}

fn visible_player(s: &App) -> Option<&(&'static Clip, rune::Player)> {
    if s.settings_open() || !matches!(&*s.route, Route::Draft(_) | Route::Session { .. }) {
        return None;
    }
    s.backdrop.active.as_ref()
}

// Outside the clipped chat panel, project the blurred half of the same frame
// onto four non-overlapping strips. The two side strips also cover the corners.
pub(super) fn ambient(s: &App, p: &Pal, cx: &Cx<App>) -> Option<El> {
    let (clip, player) = visible_player(s)?;
    let [left, top, w, h] = cx.layout_with("chat-wallpaper", |r| r)?;
    let [ox, oy, width, height] = cx.layout_with("window-body", |r| r)?;
    if w <= 0.0 || h <= 0.0 { return None; }
    let (x, y) = (left - ox, top - oy);
    let reach = (w.min(h) * 0.24).clamp(88.0, 190.0);
    // Stretch just the outer 5% of the visible crop across the glow.
    let (vw, vh) = clip.cover(w, h);
    let sample = w.min(h) * 0.05;
    let strip = |key: &'static str, [a, b]: [f32; 2], [u, v, sw, sh]: [f32; 4]| {
        let (sx, sy) = (a / sw, b / sh);
        let dx = ((w - vw * 3.0) * 0.5 - u) * sx;
        let dy = ((h - vh) * 0.5 - v) * sy;
        el().key(key).size(a, b).clip_rounded(0.0)
            .transition(rune::Transition::none())
            .opacity(if p.dark { 0.35 } else { 0.24 }).saturate(1.9)
            .child(el().absolute(dx, dy).size(2.0 * vw * sx, vh * sy)
                .video(player, rune::SurfaceFit::Stretch).transition(rune::Transition::none()))
    };
    let mut halo = el().key("video-ambient").absolute(0.0, 0.0).size(width, height)
        .inert().a11y_hidden().unmirrored().transition(rune::Transition::none());
    let up = y.clamp(0.0, reach);
    let down = (height - y - h).clamp(0.0, reach);
    let span = h + up + down;
    for (key, u, start, end) in [("ambient-left", -reach, 1.0, 0.0), ("ambient-right", w, 0.0, 1.0)] {
        if x + u + reach <= 0.0 || x + u >= width { continue; }
        let source_x = if u < 0.0 { 0.0 } else { w - sample };
        let edge = strip(key, [reach, span], [source_x, 0.0, sample, h])
            .absolute(0.0, 0.0).mask_fade_x(start, end);
        halo = halo.child(el().absolute(x + u, y - up).size(reach, span)
            .mask_fade_y(up / span, down / span).child(edge));
    }
    if up > 0.0 {
        halo = halo.child(strip("ambient-top", [w, up], [0.0, 0.0, w, sample])
            .absolute(x, y - up).mask_fade_y(1.0, 0.0));
    }
    if down > 0.0 {
        halo = halo.child(strip("ambient-bottom", [w, down], [0.0, h - sample, w, sample])
            .absolute(x, y + h).mask_fade_y(0.0, 1.0));
    }
    Some(halo)
}

pub(super) fn layer(s: &App, p: &Pal, cx: &Cx<App>) -> Option<El> {
    let (clip, player) = visible_player(s)?;
    let full = || el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().a11y_hidden();
    // Each frame holds two equal views side by side: original and Gaussian blur.
    // Share one decoder and crop the second view to the editor, independently of
    // the Windows transparency preference and native backdrop support.
    let [left, top, width, height] = cx.layout_with("chat-wallpaper", |r| r).unwrap_or_default();
    let (vw, vh) = clip.cover(width, height);
    let dx = (width - vw) * 0.5;
    let dy = (height - vh) * 0.5;
    let video = |x, y| el().absolute(x, y).size(2.0 * vw, vh)
        .video(player, rune::SurfaceFit::Stretch).transition(rune::Transition::none()).inert();
    let frost = cx.layout_with("composer", |r| r).and_then(|[x, y, w, h]| {
        if w <= 0.0 || h <= 0.0 { return None; }
        let (x, y) = (x - left, y - top);
        Some(el().key("prompt-frost").absolute(x, y).size(w, h)
            .clip_rounded(session_view::composer::RADIUS)
            .transition(rune::Transition::none()).inert().a11y_hidden()
            .child(video(dx - vw - x, dy - y).key("frost-video")))
    });
    Some(full().key("chat-wallpaper").paint_order(-2).clip_rounded(10.0)
        .child(video(dx, dy).key("wallpaper-video"))
        .children(frost)
        .child(full().key("wallpaper-shade").fill(if p.dark { Color::BLACK.alpha(0.60) } else { Color::WHITE.alpha(0.70) })))
}
