//! Vehicles > Speedometer: whether it is on and the speed the game last gave (the title's thread writes it, the
//! overlay reads it). The panel is drawn by paint::draw_speedo in the menu's own style.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
/// mph as f32 bits; NaN while on foot.
static SPEED: AtomicU32 = AtomicU32::new(0x7FC0_0000);

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
    if !on {
        set_speed(None);
    }
}

/// The speed in mph, or None on foot.
pub fn set_speed(mph: Option<f32>) {
    SPEED.store(mph.unwrap_or(f32::NAN).to_bits(), Ordering::Relaxed);
}

/// What the panel shows: the speed while on and in a vehicle.
pub fn shown() -> Option<f32> {
    let v = f32::from_bits(SPEED.load(Ordering::Relaxed));
    (on() && v.is_finite()).then_some(v)
}

/// The number on the panel: whole mph, at most 999.
pub fn label(mph: f32) -> String {
    format!("{}", mph.round().clamp(0.0, 999.0) as u32)
}

/// A painted speedometer: changes whenever the number or the scale does.
#[derive(Clone)]
pub struct SpeedoFrame {
    pub number: String,
    pub scale: f32,
    pub width: u32,
    pub height: u32,
    /// Premultiplied RGBA.
    pub pixels: std::sync::Arc<Vec<u8>>,
}

static PAINTED: std::sync::Mutex<Option<(Option<crate::paint::Fonts>, Option<SpeedoFrame>)>> =
    std::sync::Mutex::new(None);

/// The panel for a picture this tall, while it shows (on, in a vehicle, the menu closed).
pub fn frame(height: u32) -> Option<SpeedoFrame> {
    let mph = shown()?;
    if crate::is_open() {
        return None;
    }
    let scale = crate::scale_for(height);
    let number = label(mph);
    let mut guard = PAINTED.lock().unwrap_or_else(|e| e.into_inner());
    let (fonts, last) = guard.get_or_insert((None, None));
    if let Some(l) = last.as_ref()
        && l.number == number
        && l.scale == scale
    {
        return Some(l.clone());
    }
    if fonts.as_ref().is_none_or(|f| f.scale != scale) {
        *fonts = Some(crate::paint::Fonts::new(&*crate::system_fonts(), scale));
    }
    let (width, height, pixels) = crate::paint::paint_speedo(fonts.as_ref()?, &number);
    let painted = SpeedoFrame { number, scale, width, height, pixels: std::sync::Arc::new(pixels) };
    *last = Some(painted.clone());
    Some(painted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_shows_only_while_on_and_driving() {
        set_on(false);
        set_speed(Some(42.0));
        assert_eq!(shown(), None);
        set_on(true);
        set_speed(Some(42.4));
        assert_eq!(shown(), Some(42.4));
        set_speed(None);
        assert_eq!(shown(), None);
        set_on(false);
    }

    #[test]
    fn the_number_is_whole_mph_and_capped() {
        assert_eq!(label(42.6), "43");
        assert_eq!(label(-1.0), "0");
        assert_eq!(label(5000.0), "999");
    }
}
