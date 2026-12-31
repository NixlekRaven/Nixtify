//! Subtle, zero-overhead seasonal UI accents (December 1 – January 6).
//!
//! Styled like Minecraft's holiday chests: small, tasteful nods that use only
//! existing vector icons and GPU primitives, never load extra textures, and
//! never request extra animation frames on their own.

use super::*;
use rust_glass::paint::Painter;
use std::sync::{Mutex, OnceLock};

/// Pure calendar check: active throughout December and January 1–6 (inclusive).
pub fn is_holiday_date(month: i64, day: i64) -> bool {
    month == 12 || (month == 1 && (1..=6).contains(&day))
}

/// Cached local holiday check (re-evaluated at most every 5 minutes).
/// Honors `MYSTIFY_HOLIDAY=1` or `MYSTIFY_HOLIDAY=0` for quick manual previews.
pub fn is_holiday_now() -> bool {
    static ENV_OVERRIDE: OnceLock<Option<bool>> = OnceLock::new();
    if let Some(forced) = *ENV_OVERRIDE.get_or_init(|| {
        let v = std::env::var("MYSTIFY_HOLIDAY").ok()?;
        if v == "1" || v.eq_ignore_ascii_case("true") {
            Some(true)
        } else if v == "0" || v.eq_ignore_ascii_case("false") {
            Some(false)
        } else {
            None
        }
    }) {
        return forced;
    }
    static CACHE: OnceLock<Mutex<(Instant, bool)>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        let active = compute_holiday_today();
        Mutex::new((Instant::now(), active))
    });
    if let Ok(mut guard) = cache.lock() {
        if guard.0.elapsed() >= Duration::from_secs(300) {
            guard.1 = compute_holiday_today();
            guard.0 = Instant::now();
        }
        return guard.1;
    }
    false
}

fn compute_holiday_today() -> bool {
    let (_year, month, day) = civil_from_days(listening::today());
    is_holiday_date(month, day)
}

/// Returns `true` when holiday accents should be drawn for the current user prefs and date.
pub fn christmas_active(extra: &Extras) -> bool {
    !extra.hide_seasonal_details && is_holiday_now()
}

/// Tiny Santa hat perched neatly on the upper-right slope of the `Home` icon.
pub fn paint_santa_hat(p: &mut Painter, center: Vec2, icon_size: f32) {
    let s = icon_size / 24.0;
    let red = Color::hex(0xd9383c);
    let dark_red = Color::hex(0xb8282c);
    let white = Color::hex(0xf5f5f7);
    // Slightly tilted crown sitting on the top-right edge of the roof.
    let bx = center.x + 3.2 * s;
    let by = center.y - 7.6 * s;
    p.fill(Rect::from_center_size(vec2(bx, by - 1.1 * s), vec2(9.2 * s, 2.8 * s)), Corner::Capsule, red);
    p.fill(Rect::from_center_size(vec2(bx + 0.8 * s, by - 2.9 * s), vec2(7.0 * s, 2.6 * s)), Corner::Capsule, red);
    p.fill(Rect::from_center_size(vec2(bx + 2.0 * s, by - 4.4 * s), vec2(4.6 * s, 2.3 * s)), Corner::Capsule, dark_red);
    p.fill(Rect::from_center_size(vec2(bx + 3.5 * s, by - 4.8 * s), vec2(2.6 * s, 2.0 * s)), Corner::Capsule, dark_red);
    // White fluffy brim and pom-pom tip.
    p.fill(Rect::from_center_size(vec2(bx, by + 0.2 * s), vec2(10.8 * s, 2.6 * s)), Corner::Capsule, white);
    p.fill(Rect::from_center_size(vec2(bx + 5.1 * s, by - 3.9 * s), Vec2::splat(2.8 * s)), Corner::Capsule, white);
}

/// Ultra-subtle frost specks and corner snowflake glyphs drawn on the background layer.
/// Purely static unless `phase` is already driven by `moving_background`, so this adds
/// zero extra frames or repaint timers.
pub fn paint_winter_backdrop(ctx: &mut Context, phase: f32) {
    let s = ctx.screen;
    let w = s.width();
    let h = s.height();
    if w < 100.0 || h < 100.0 {
        return;
    }
    let mut p = ctx.background();
    // Deterministic corner/edge frost specks with very low alpha so content stays crisp.
    const SPECKS: [(f32, f32, f32, f32, f32); 12] = [
        (0.06, 0.05, 1.8, 0.11, 0.7),
        (0.14, 0.11, 1.3, 0.07, 1.1),
        (0.24, 0.04, 1.5, 0.08, 0.5),
        (0.38, 0.07, 1.2, 0.06, 0.9),
        (0.62, 0.05, 1.4, 0.07, 0.6),
        (0.76, 0.09, 1.7, 0.10, 1.0),
        (0.86, 0.04, 1.3, 0.08, 0.8),
        (0.94, 0.12, 1.9, 0.11, 1.2),
        (0.04, 0.24, 1.2, 0.06, 0.9),
        (0.96, 0.28, 1.3, 0.06, 0.7),
        (0.10, 0.88, 1.3, 0.05, 0.6),
        (0.91, 0.84, 1.4, 0.05, 0.8),
    ];
    for (i, (fx, fy, r, alpha, speed)) in SPECKS.into_iter().enumerate() {
        let sway = if phase != 0.0 { (phase * 0.35 * speed + i as f32 * 1.7).sin() * 6.0 } else { 0.0 };
        let drop = if phase != 0.0 { (phase * 4.0 * speed + i as f32 * 19.0) % 24.0 } else { 0.0 };
        let pos = vec2(s.left() + w * fx + sway, s.top() + h * fy + drop);
        p.fill(Rect::from_center_size(pos, Vec2::splat(r * 2.0)), Corner::Capsule, Color::white(alpha));
    }
    // Delicate translucent snowflake silhouettes tucked near the top corners.
    p.icon(vec2(s.left() + 34.0, s.top() + 58.0), 18.0, Icon::Snowflake, Color::white(0.075));
    p.icon(vec2(s.right() - 36.0, s.top() + 62.0), 16.0, Icon::Snowflake, Color::white(0.07));
    p.icon(vec2(s.right() - 78.0, s.top() + 40.0), 11.0, Icon::Snowflake, Color::white(0.055));
}

/// Tiny festive snowflake glint drawn right above the hovered seek position.
pub fn paint_seek_glint(p: &mut Painter, pos: Vec2) {
    p.icon(vec2(pos.x, pos.y - 3.0), 10.0, Icon::Snowflake, Color::white(0.75));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holiday_window_covers_december_and_early_january() {
        assert!(!is_holiday_date(11, 30));
        assert!(is_holiday_date(12, 1));
        assert!(is_holiday_date(12, 24));
        assert!(is_holiday_date(12, 25));
        assert!(is_holiday_date(12, 31));
        assert!(is_holiday_date(1, 1));
        assert!(is_holiday_date(1, 6));
        assert!(!is_holiday_date(1, 7));
        assert!(!is_holiday_date(6, 15));
    }

    #[test]
    fn seasonal_setting_defaults_on_and_persists_opt_out() {
        let mut extra: Extras = serde_json::from_str("{}").unwrap();
        assert!(!extra.hide_seasonal_details);
        extra.hide_seasonal_details = true;
        let saved = serde_json::to_vec(&extra).unwrap();
        assert!(serde_json::from_slice::<Extras>(&saved).unwrap().hide_seasonal_details);
    }
}
