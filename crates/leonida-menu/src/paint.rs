//! The menu as pixels, painted on the CPU when it changes. Pixel's Afterimage
//! look (`design/ui-v0.3.md`): a cold blue-black glass panel, cyan accent, icon
//! tabs, a floating selection plate, and a ghost wordmark.
//!
//! Two layers are painted side by side: every row as unselected, and every row
//! as selected. The overlay blends them per row with a weight, so the selection
//! echo can fade without painting the menu again.

#![allow(clippy::too_many_arguments)]

use crate::font::{Atlas, Face, FontSource};
use crate::model::{FooterKind, HintMode, Right, View};
use crate::theme::{self, Colour, Motion, Theme, fade};

const T: Theme = Theme::CURRENT;
const WIDTH: f32 = T.width;
const HEIGHT: f32 = T.height;
const HEADER: f32 = T.header;
const TABS: f32 = T.tabs;
const SECTION: f32 = T.section;
const ROW: f32 = T.row;
const FOOTER: f32 = T.footer;
const HINT: f32 = T.hint;
const RING: f32 = 1.0;
/// The preview box under the menu (v0.5.1, `mockups/preview-vehicle.png`): the gap above it, its body (inside its
/// 1 px ring), its header, its caption strip.
const BOX_GAP: f32 = 12.0;
const BOX_H: f32 = 320.0;
const BOX_HEAD: f32 = 44.0;
const BOX_CAPTION: f32 = 44.0;

/// The faces at one scale.
pub struct Fonts {
    pub display: Atlas,
    pub body: Atlas,
    pub help: Atlas,
    pub bold: Atlas,
    pub scale: f32,
}

impl Fonts {
    pub fn new(source: &dyn FontSource, scale: f32) -> Fonts {
        // Below s = 0.73 the body (and the other faces) stop shrinking, so type stays at least 16 px.
        let font_s = scale.max(0.73);
        let px = |base: f32| (base * font_s).round().max(6.0) as u32;
        Fonts {
            display: source.atlas(Face::Display, px(T.title_px)),
            body: source.atlas(Face::Body, px(T.body_px)),
            help: source.atlas(Face::Body, px(T.help_px)),
            bold: source.atlas(Face::Bold, px(T.caption_px)),
            scale,
        }
    }
}

/// Animation clocks the painter and the overlay read. View equality does not include these.
#[derive(Clone, Debug)]
pub struct Anim {
    /// Per visible row, 0 (unselected layer) to 1 (selected layer). The row just left starts at 0.30.
    pub weights: Vec<f32>,
    /// Enter held: 0-1 pressed plate on the highlight.
    pub press: f32,
    /// Milliseconds since a typable key (a large value if none).
    pub typed_ago_ms: f32,
    pub caret_on: bool,
    pub starting_pulse: f32,
    pub opacity: f32,
    pub hint_pad: bool,
    pub motion: Motion,
    /// Wordmark ecto slice offset (3 px at rest, 10 at the start of the open animation).
    pub wordmark_slice: f32,
    pub alpha: u8,
    pub slide: i32,
}

impl Anim {
    /// No motion: the highlight is fully selected, everything else unselected.
    pub fn still(highlight: usize, rows: usize) -> Anim {
        let mut weights = vec![0.0; rows];
        if highlight < rows {
            weights[highlight] = 1.0;
        }
        Anim {
            weights,
            press: 0.0,
            typed_ago_ms: 10_000.0,
            caret_on: true,
            starting_pulse: 1.0,
            opacity: crate::knobs::MENU_OPACITY.get().clamp(0.80, 1.0),
            hint_pad: false,
            motion: crate::knobs::motion(),
            wordmark_slice: 3.0,
            alpha: 255,
            slide: 0,
        }
    }
}

/// The painted menu.
#[derive(Clone, Debug, Default)]
pub struct Layers {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub rows_top: u32,
    pub row_height: u32,
    pub rows: usize,
    pub highlight: usize,
    pub page: usize,
    pub scroll: usize,
    pub depth: usize,
    pub scale: f32,
    /// Per-row blend of the selected layer (same length as `rows`, or empty: treat highlight as 1).
    pub weights: Vec<f32>,
    /// `UpdateLayeredWindow` SourceConstantAlpha (255 = opaque window).
    pub alpha: u8,
    /// Extra horizontal offset of the window, in pixels (open/close slide).
    pub slide: i32,
}

impl Layers {
    pub fn band_top(&self) -> u32 {
        self.rows_top + self.highlight as u32 * self.row_height
    }

    pub fn weight(&self, y: usize) -> f32 {
        if self.rows == 0 || self.row_height == 0 {
            return 0.0;
        }
        let y = y as u32;
        if y < self.rows_top {
            return 0.0;
        }
        let i = ((y - self.rows_top) / self.row_height) as usize;
        if i >= self.rows {
            return 0.0;
        }
        if i + 1 < self.rows && y >= self.rows_top + (i as u32 + 1) * self.row_height {
            return 0.0;
        }
        if self.weights.len() == self.rows {
            self.weights[i].clamp(0.0, 1.0)
        } else if i == self.highlight {
            1.0
        } else {
            0.0
        }
    }

    /// The final picture as straight RGBA over `under` (for previews and tests).
    pub fn over(&self, under: Colour) -> Vec<u8> {
        let (w, h) = (self.width as usize, self.height as usize);
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            let wt = self.weight(y);
            for x in 0..w {
                let a = &self.pixels[(y * 2 * w + x) * 4..][..4];
                let b = &self.pixels[(y * 2 * w + w + x) * 4..][..4];
                let p = lerp_premult(a, b, wt);
                let alpha = u32::from(p[3]);
                for c in 0..3 {
                    out.push(
                        (u32::from(p[c]) + u32::from(under[c]) * (255 - alpha) / 255).min(255)
                            as u8,
                    );
                }
                out.push(255);
            }
        }
        out
    }
}

fn lerp_premult(a: &[u8], b: &[u8], t: f32) -> [u8; 4] {
    if t <= 0.0 {
        return [a[0], a[1], a[2], a[3]];
    }
    if t >= 1.0 {
        return [b[0], b[1], b[2], b[3]];
    }
    let u = 1.0 - t;
    [
        (a[0] as f32 * u + b[0] as f32 * t).round() as u8,
        (a[1] as f32 * u + b[1] as f32 * t).round() as u8,
        (a[2] as f32 * u + b[2] as f32 * t).round() as u8,
        (a[3] as f32 * u + b[3] as f32 * t).round() as u8,
    ]
}

/// A premultiplied RGBA picture.
pub(crate) struct Canvas {
    pub(crate) w: i32,
    pub(crate) h: i32,
    pub(crate) px: Vec<u8>,
}

impl Canvas {
    pub(crate) fn new(w: u32, h: u32) -> Canvas {
        Canvas {
            w: w as i32,
            h: h as i32,
            px: vec![0; (w * h * 4) as usize],
        }
    }

    fn blend(&mut self, x: i32, y: i32, colour: Colour, cover: u8) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || cover == 0 {
            return;
        }
        let a = u32::from(colour[3]) * u32::from(cover) / 255;
        let at = ((y * self.w + x) * 4) as usize;
        let p = &mut self.px[at..at + 4];
        for c in 0..3 {
            let src = u32::from(colour[c]) * a / 255;
            p[c] = (src + u32::from(p[c]) * (255 - a) / 255).min(255) as u8;
        }
        p[3] = (a + u32::from(p[3]) * (255 - a) / 255).min(255) as u8;
    }

    pub(crate) fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, colour: Colour) {
        for y in y0.max(0)..y1.min(self.h) {
            for x in x0.max(0)..x1.min(self.w) {
                self.blend(x, y, colour, 255);
            }
        }
    }

    fn rrect_d(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let qx = (px - cx).abs() - (w * 0.5 - r);
        let qy = (py - cy).abs() - (h * 0.5 - r);
        let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
        out + qx.max(qy).min(0.0) - r
    }

    fn rrect_fill(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, colour: Colour) {
        if w <= 0.0 || h <= 0.0 || colour[3] == 0 {
            return;
        }
        let x0 = x.floor() as i32 - 1;
        let y0 = y.floor() as i32 - 1;
        let x1 = (x + w).ceil() as i32 + 1;
        let y1 = (y + h).ceil() as i32 + 1;
        for iy in y0..y1 {
            for ix in x0..x1 {
                let d = Self::rrect_d(ix as f32 + 0.5, iy as f32 + 0.5, x, y, w, h, r);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(ix, iy, colour, (cover * 255.0) as u8);
                }
            }
        }
    }

    fn rrect_outline(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, colour: Colour) {
        if w <= 0.0 || h <= 0.0 || colour[3] == 0 {
            return;
        }
        let t = t.max(1.0);
        let x0 = x.floor() as i32 - 2;
        let y0 = y.floor() as i32 - 2;
        let x1 = (x + w).ceil() as i32 + 2;
        let y1 = (y + h).ceil() as i32 + 2;
        for iy in y0..y1 {
            for ix in x0..x1 {
                let d = Self::rrect_d(ix as f32 + 0.5, iy as f32 + 0.5, x, y, w, h, r);
                let cover = (0.5 - ((d + t / 2.0).abs() - t / 2.0)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(ix, iy, colour, (cover * 255.0) as u8);
                }
            }
        }
    }

    fn rrect_grad_v(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, top: Colour, bot: Colour) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let x0 = x.floor() as i32 - 1;
        let y0 = y.floor() as i32 - 1;
        let x1 = (x + w).ceil() as i32 + 1;
        let y1 = (y + h).ceil() as i32 + 1;
        for iy in y0..y1 {
            let ty = ((iy as f32 + 0.5 - y) / h).clamp(0.0, 1.0);
            let colour = lerp_colour(top, bot, ty);
            for ix in x0..x1 {
                let d = Self::rrect_d(ix as f32 + 0.5, iy as f32 + 0.5, x, y, w, h, r);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(ix, iy, colour, (cover * 255.0) as u8);
                }
            }
        }
    }

    fn rrect_grad_h(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        left: Colour,
        right: Colour,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let x0 = x.floor() as i32 - 1;
        let y0 = y.floor() as i32 - 1;
        let x1 = (x + w).ceil() as i32 + 1;
        let y1 = (y + h).ceil() as i32 + 1;
        for iy in y0..y1 {
            for ix in x0..x1 {
                let d = Self::rrect_d(ix as f32 + 0.5, iy as f32 + 0.5, x, y, w, h, r);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let tx = ((ix as f32 + 0.5 - x) / w).clamp(0.0, 1.0);
                self.blend(ix, iy, lerp_colour(left, right, tx), (cover * 255.0) as u8);
            }
        }
    }

    fn circle_fill(&mut self, cx: f32, cy: f32, r: f32, colour: Colour) {
        self.rrect_fill(cx - r, cy - r, r * 2.0, r * 2.0, r, colour);
    }

    fn circle_outline(&mut self, cx: f32, cy: f32, r: f32, t: f32, colour: Colour) {
        self.rrect_outline(cx - r, cy - r, r * 2.0, r * 2.0, r, t, colour);
    }

    fn tri(&mut self, p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], colour: Colour) {
        let minx = p0[0].min(p1[0]).min(p2[0]).floor() as i32 - 1;
        let miny = p0[1].min(p1[1]).min(p2[1]).floor() as i32 - 1;
        let maxx = p0[0].max(p1[0]).max(p2[0]).ceil() as i32 + 1;
        let maxy = p0[1].max(p1[1]).max(p2[1]).ceil() as i32 + 1;
        let e = |a: [f32; 2], b: [f32; 2], p: [f32; 2]| {
            (p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])
        };
        let area = e(p0, p1, p2);
        if area.abs() < 0.01 {
            return;
        }
        let sign = area.signum();
        for y in miny..maxy {
            for x in minx..maxx {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let w0 = e(p1, p2, p) * sign;
                let w1 = e(p2, p0, p) * sign;
                let w2 = e(p0, p1, p) * sign;
                let d = w0.min(w1).min(w2);
                let cover = (d + 0.5).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(x, y, colour, (cover * 255.0) as u8);
                }
            }
        }
    }

    fn line(&mut self, a: [f32; 2], b: [f32; 2], t: f32, colour: Colour) {
        let t = t.max(1.0);
        let minx = a[0].min(b[0]).floor() as i32 - t.ceil() as i32 - 1;
        let miny = a[1].min(b[1]).floor() as i32 - t.ceil() as i32 - 1;
        let maxx = a[0].max(b[0]).ceil() as i32 + t.ceil() as i32 + 1;
        let maxy = a[1].max(b[1]).ceil() as i32 + t.ceil() as i32 + 1;
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len2 = dx * dx + dy * dy;
        for y in miny..maxy {
            for x in minx..maxx {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let dist = if len2 < 0.0001 {
                    ((px - a[0]).powi(2) + (py - a[1]).powi(2)).sqrt()
                } else {
                    let u = ((px - a[0]) * dx + (py - a[1]) * dy) / len2;
                    let u = u.clamp(0.0, 1.0);
                    let sx = a[0] + u * dx;
                    let sy = a[1] + u * dy;
                    ((px - sx).powi(2) + (py - sy).powi(2)).sqrt()
                };
                let cover = (0.5 - (dist - t / 2.0)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(x, y, colour, (cover * 255.0) as u8);
                }
            }
        }
    }

    /// `pic` (premultiplied) with its top left at (`x`, `y`), its corners rounded by `r`.
    fn picture(&mut self, pic: &crate::picture::Picture, x: i32, y: i32, r: f32) {
        let (w, h) = (pic.width as f32, pic.height as f32);
        for py in 0..pic.height as i32 {
            for px in 0..pic.width as i32 {
                let (ix, iy) = (x + px, y + py);
                if ix < 0 || iy < 0 || ix >= self.w || iy >= self.h {
                    continue;
                }
                let d = Self::rrect_d(px as f32 + 0.5, py as f32 + 0.5, 0.0, 0.0, w, h, r);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let src = &pic.pixels[((py * pic.width as i32 + px) * 4) as usize..][..4];
                let at = ((iy * self.w + ix) * 4) as usize;
                let a = f32::from(src[3]) * cover;
                for (d, &v) in self.px[at..at + 4].iter_mut().zip(src) {
                    let sv = f32::from(v) * cover;
                    *d = (sv + f32::from(*d) * (1.0 - a / 255.0)).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    fn text(
        &mut self,
        atlas: &Atlas,
        mut pen: i32,
        y: i32,
        text: &str,
        colour: Colour,
        shadow: bool,
        clip: Option<(i32, i32)>,
        tracking: i32,
    ) {
        let mut first = true;
        for c in text.chars() {
            let Some(g) = atlas.glyph(c) else { continue };
            if !first {
                pen += tracking;
            }
            first = false;
            if shadow {
                self.blit_glyph(g, pen, y + 1, T.shadow, clip);
            }
            self.blit_glyph(g, pen, y, colour, clip);
            pen += g.advance;
        }
    }

    fn blit_glyph(
        &mut self,
        g: &crate::font::Glyph,
        pen: i32,
        y: i32,
        colour: Colour,
        clip: Option<(i32, i32)>,
    ) {
        for gy in 0..g.height as i32 {
            let py = y - g.top + gy;
            if let Some((y0, y1)) = clip
                && (py < y0 || py >= y1)
            {
                continue;
            }
            for gx in 0..g.width as i32 {
                let cover = g.alpha[(gy * g.width as i32 + gx) as usize];
                self.blend(pen + g.left + gx, py, colour, cover);
            }
        }
    }
}

fn lerp_colour(a: Colour, b: Colour, t: f32) -> Colour {
    let u = 1.0 - t;
    [
        (a[0] as f32 * u + b[0] as f32 * t).round() as u8,
        (a[1] as f32 * u + b[1] as f32 * t).round() as u8,
        (a[2] as f32 * u + b[2] as f32 * t).round() as u8,
        (a[3] as f32 * u + b[3] as f32 * t).round() as u8,
    ]
}

fn scale_alpha(c: Colour, factor: f32) -> Colour {
    fade(c, factor)
}

/// `text` broken into lines no wider than `width`.
fn wrap(atlas: &Atlas, text: &str, width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if atlas.measure(&candidate) > width && !line.is_empty() {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn trunc(atlas: &Atlas, text: &str, maxw: i32) -> String {
    if atlas.measure(text) <= maxw {
        return text.to_owned();
    }
    let mut t = text.to_owned();
    while !t.is_empty() && atlas.measure(&(t.clone() + "...")) > maxw {
        t.pop();
    }
    t.push_str("...");
    t
}

/// Paints `view` at `fonts.scale` (1: a 1080-line picture).
pub fn paint(view: &View, fonts: &Fonts) -> Layers {
    paint_with(view, fonts, &Anim::still(view.highlight, view.rows.len()))
}

/// Paints `view` with the current animation clocks.
pub fn paint_with(view: &View, fonts: &Fonts, anim: &Anim) -> Layers {
    let s = fonts.scale;
    let px = |v: f32| (v * s).round() as i32;
    let f = |v: f32| v * s;
    let stroke = |t: f32| (t * s).round().max(1.0);
    let opacity = anim.opacity.clamp(0.80, 1.0);
    // Tokens are authored at 0.90; scale backing alphas with the setting.
    let a_fac = opacity / 0.90;
    let ink_top = scale_alpha(T.ink_top, a_fac);
    let ink_bot = scale_alpha(T.ink_bot, a_fac);
    let head_top = scale_alpha(T.head_top, a_fac);
    let head_bot = scale_alpha(T.head_bot, a_fac);

    let ring = px(RING).max(1);
    let width = px(WIDTH) + 2 * ring;
    let menu_height = px(HEIGHT) + 2 * ring;
    // The preview box's body starts a gap below the menu's canvas and has its own 1 px ring.
    let box_top = menu_height + px(BOX_GAP);
    let height = match view.preview {
        Some(_) => box_top + px(BOX_H) + ring,
        None => menu_height,
    };
    let ox = ring as f32;
    let oy = ring as f32;
    let pw = f(WIDTH);
    let ph = f(HEIGHT);
    let head = f(HEADER);
    let tabh = f(TABS);
    let sect = f(SECTION);
    let rowh = f(ROW);
    let footh = f(FOOTER);
    let y_tabs = oy + head;
    let y_sect = y_tabs + tabh;
    let y_list = y_sect + sect;
    let y_foot = y_list + f(ROW) * 11.0;
    let y_hint = y_foot + footh;

    let search = view.search.is_some();
    let rows_top = if search { y_list + rowh } else { y_list };
    let list_rows = if search { 10usize } else { 11 };

    let mut layers: [Canvas; 2] = [
        Canvas::new(width as u32, height as u32),
        Canvas::new(width as u32, height as u32),
    ];
    for (selected, c) in layers.iter_mut().enumerate() {
        let selected = selected == 1;
        draw_chrome(
            c, fonts, view, anim, ox, oy, pw, ph, head, y_tabs, tabh, y_sect, sect, y_foot, footh,
            y_hint, ink_top, ink_bot, head_top, head_bot, s, &stroke,
        );
        if let Some(sv) = &view.search {
            draw_search(c, fonts, sv, anim, ox, y_list, rowh, pw, s, &stroke);
        }
        if search && sv_empty(view) {
            if selected {
                draw_empty(
                    c,
                    fonts,
                    view,
                    ox,
                    rows_top,
                    rowh * list_rows as f32,
                    pw,
                    s,
                    &stroke,
                );
            }
        } else {
            for (i, r) in view.rows.iter().enumerate() {
                let y = rows_top + i as f32 * rowh;
                draw_row(
                    c,
                    fonts,
                    r,
                    selected,
                    i == view.highlight,
                    anim,
                    ox,
                    y,
                    rowh,
                    pw,
                    s,
                    &stroke,
                );
            }
        }
        draw_scrollbar(c, view, ox, rows_top, rowh, list_rows, pw, s);
        // Panel outline last so nothing overhangs the rounded corners.
        c.rrect_outline(ox, oy, pw, ph, f(T.radius_panel), stroke(1.0), T.edge);
        if let Some(pv) = &view.preview {
            let colours = [ink_top, ink_bot, head_top, head_bot];
            draw_preview(c, fonts, pv, ox, box_top as f32, pw, f(BOX_H), colours, s, &stroke);
        }
    }

    let [normal, chosen] = layers;
    let row_bytes = width as usize * 4;
    let mut pixels = Vec::with_capacity(row_bytes * 2 * height as usize);
    for y in 0..height as usize {
        pixels.extend_from_slice(&normal.px[y * row_bytes..][..row_bytes]);
        pixels.extend_from_slice(&chosen.px[y * row_bytes..][..row_bytes]);
    }
    let mut weights = anim.weights.clone();
    if weights.len() != view.rows.len() {
        weights = Anim::still(view.highlight, view.rows.len()).weights;
    }
    Layers {
        width: width as u32,
        height: height as u32,
        pixels,
        rows_top: rows_top.round() as u32,
        row_height: rowh.round().max(1.0) as u32,
        rows: view.rows.len(),
        highlight: view.highlight,
        page: view.page,
        scroll: view.scroll,
        depth: view.depth,
        scale: s,
        weights,
        alpha: anim.alpha,
        slide: anim.slide,
    }
}

/// The preview box (`mockups/build_mockups.py`): header with PREVIEW, the two stars and the kind; the picture
/// fitted in its well with rounded corners, or the "No picture" state; the caption strip with the row's name.
fn draw_preview(
    c: &mut Canvas,
    fonts: &Fonts,
    pv: &crate::model::PreviewView,
    bx: f32,
    by: f32,
    bw: f32,
    bh: f32,
    [ink_top, ink_bot, head_top, head_bot]: [Colour; 4],
    s: f32,
    stroke: &dyn Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    let one = stroke(1.0);
    let radius = f(T.radius_panel);
    let head = f(BOX_HEAD);
    let cap_h = f(BOX_CAPTION);
    // Where a face's capitals start, from their top (the Dots face: 7 dots).
    let cap_top = |atlas: &Atlas| atlas.glyph('P').map_or(atlas.ascent, |g| g.top);
    c.rrect_outline(bx - one, by - one, bw + 2.0 * one, bh + 2.0 * one, radius + one, one, T.ring);
    c.rrect_grad_v(bx, by, bw, bh, radius, ink_top, ink_bot);
    c.rrect_grad_v(bx, by, bw, head, radius, head_top, head_bot);
    c.fill(
        bx as i32,
        (by + head - f(16.0)) as i32,
        (bx + bw) as i32,
        (by + head) as i32,
        head_bot,
    );
    // The ecto line under the header, fading out to the right.
    let line_y = (by + head - one) as i32;
    for x in 0..bw as i32 {
        let a = 0.85 * (1.0 - x as f32 / (bw - 1.0).max(1.0));
        c.fill(
            bx as i32 + x,
            line_y,
            bx as i32 + x + 1,
            line_y + stroke(2.0) as i32,
            fade(T.ecto, a),
        );
    }
    let label = "PREVIEW";
    let label_top = by + f(14.0);
    let lx = (bx + f(18.0)).round() as i32;
    c.text(&fonts.bold, lx, (label_top as i32) + cap_top(&fonts.bold), label, T.mist, true, None, 0);
    let lw = fonts.bold.measure(label) as f32;
    let star_x = bx + f(18.0) + lw + f(12.0);
    one_star(c, STAR_NEW, star_x, by + head / 2.0, f(5.5));
    one_star(c, STAR_TEST, star_x + f(5.5) * 2.4, by + head / 2.0, f(5.5));
    let kind = pv.kind.label();
    let kw = fonts.bold.measure(kind);
    c.text(
        &fonts.bold,
        (bx + bw - f(18.0)) as i32 - kw,
        (label_top as i32) + cap_top(&fonts.bold),
        kind,
        T.mist,
        true,
        None,
        0,
    );

    // Picture well.
    let (wx, wy) = (bx + f(8.0), by + head + f(8.0));
    let (ww, wh) = (bw - f(16.0), bh - head - f(8.0) - cap_h - f(8.0));
    match crate::picture::fitted(pv.kind, &pv.key, ww.max(1.0) as u32, wh.max(1.0) as u32) {
        Some(pic) => {
            let px0 = (wx + (ww - pic.width as f32) / 2.0).round();
            let py0 = (wy + (wh - pic.height as f32) / 2.0).round();
            c.picture(&pic, px0 as i32, py0 as i32, f(8.0));
            c.rrect_outline(
                px0,
                py0,
                pic.width as f32,
                pic.height as f32,
                f(8.0),
                one,
                fade(T.edge, 0.9),
            );
        }
        None => {
            c.rrect_fill(wx, wy, ww, wh, f(8.0), fade(T.ink_deep, 0.6));
            c.rrect_outline(wx, wy, ww, wh, f(8.0), one, fade(T.edge, 0.9));
            let title = "No picture";
            let path = trunc(&fonts.help, &crate::picture::shown_path(pv.kind, &pv.key), (ww - f(24.0)) as i32);
            let th = cap_top(&fonts.bold);
            let ph = cap_top(&fonts.help);
            let gap = f(10.0) as i32;
            let top = (wy + wh / 2.0) as i32 - (th + gap + ph) / 2;
            let cx = (wx + ww / 2.0) as i32;
            c.text(&fonts.bold, cx - fonts.bold.measure(title) / 2, top + th, title, T.mist, true, None, 0);
            c.text(
                &fonts.help,
                cx - fonts.help.measure(&path) / 2,
                top + th + gap + ph,
                &path,
                T.fog,
                true,
                None,
                0,
            );
        }
    }

    // Caption strip.
    let cy0 = by + bh - cap_h;
    c.fill(
        bx as i32,
        cy0 as i32,
        (bx + bw) as i32,
        (cy0 + cap_h - f(14.0)) as i32,
        T.ink_deep,
    );
    c.rrect_fill(bx, by + bh - f(28.0), bw, f(28.0), radius, T.ink_deep);
    c.fill(
        bx as i32,
        cy0 as i32,
        (bx + bw) as i32,
        cy0 as i32 + one as i32,
        fade(T.edge, 0.8),
    );
    c.rrect_fill(bx + f(16.0), cy0 + (cap_h - f(20.0)) / 2.0, f(3.5), f(20.0), f(1.75), T.ecto);
    let caption = trunc(&fonts.body, &pv.caption, (bw - f(30.0) - f(18.0)) as i32);
    c.text(
        &fonts.body,
        (bx + f(30.0)).round() as i32,
        (cy0 + f(14.0)) as i32 + cap_top(&fonts.body),
        &caption,
        T.white,
        true,
        None,
        0,
    );
    c.rrect_outline(bx, by, bw, bh, radius, one, T.edge);
}

fn sv_empty(view: &View) -> bool {
    view.search
        .as_ref()
        .is_some_and(|s| !s.query.is_empty() && s.shown == 0)
}

#[allow(clippy::too_many_arguments)]
fn draw_chrome(
    c: &mut Canvas,
    fonts: &Fonts,
    view: &View,
    anim: &Anim,
    ox: f32,
    oy: f32,
    pw: f32,
    ph: f32,
    head: f32,
    y_tabs: f32,
    tabh: f32,
    y_sect: f32,
    sect: f32,
    y_foot: f32,
    footh: f32,
    y_hint: f32,
    ink_top: Colour,
    ink_bot: Colour,
    head_top: Colour,
    head_bot: Colour,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    // Outer ring, then backing, then header band.
    c.rrect_outline(
        ox - s,
        oy - s,
        pw + 2.0 * s,
        ph + 2.0 * s,
        f(T.radius_panel) + s,
        stroke(1.0),
        T.ring,
    );
    c.rrect_grad_v(ox, oy, pw, ph, f(T.radius_panel), ink_top, ink_bot);
    c.rrect_grad_v(ox, oy, pw, head, f(T.radius_panel), head_top, head_bot);
    // Square off the header's bottom corners so the radius only rounds the top.
    c.fill(
        ox as i32,
        (oy + head - f(16.0)) as i32,
        (ox + pw) as i32,
        (oy + head) as i32,
        head_bot,
    );
    let _ = tabh;
    c.rrect_grad_h(
        ox,
        oy + head - f(2.0),
        pw,
        f(2.0),
        0.0,
        fade(T.ecto, 0.85),
        fade(T.ecto, 0.0),
    );

    // Ghost afterimage then the mark.
    ghost(
        c,
        ox + f(24.0),
        oy + f(17.0),
        fade(T.ecto, 0.40),
        T.head_bot,
        1.15 * s,
    );
    ghost(c, ox + f(18.0), oy + f(15.0), T.bone, T.head_bot, 1.15 * s);

    let base = (oy + f(42.0)).round() as i32;
    let mut wx = (ox + f(62.0)).round() as i32;
    let tracking = f(5.0).round() as i32;
    let slice = f(anim.wordmark_slice).round() as i32;
    let clip_cut = base - f(9.0).round() as i32;
    for (i, ch) in ['G', 'H', 'S', 'T'].into_iter().enumerate() {
        let chs = ch.to_string();
        c.text(
            &fonts.display,
            wx,
            base,
            &chs,
            T.bone,
            true,
            Some((oy as i32, clip_cut)),
            0,
        );
        c.text(
            &fonts.display,
            wx + slice,
            base,
            &chs,
            T.ecto,
            false,
            Some((clip_cut, (oy + head) as i32)),
            0,
        );
        wx += fonts.display.measure(&chs) + tracking;
        let _ = i;
    }

    // Status chip.
    let status = if view.ready { "Ready" } else { "Starting" };
    let col = if view.ready {
        T.ecto
    } else {
        fade(T.sodium, 0.45 + 0.55 * anim.starting_pulse)
    };
    let stw = fonts.bold.measure(status);
    let dotx = ox + pw - f(16.0) - stw as f32 - f(12.0);
    c.circle_fill(dotx, oy + f(32.0), f(4.0), col);
    c.text(
        &fonts.bold,
        (ox + pw - f(16.0)) as i32 - stw,
        (oy + f(38.0)).round() as i32,
        status,
        T.mist,
        true,
        None,
        0,
    );

    // Tabs.
    // 52 px a tab while nine fit (v0.4.0's look); narrower once there are more (v0.5.1: ten).
    let pitch = f(52.0).min((pw - f(12.0)) / view.tabs.len().max(1) as f32);
    let hw = (pitch - f(6.0)).min(f(46.0));
    for (i, tab) in view.tabs.iter().enumerate() {
        let cx = ox + f(6.0) + pitch * i as f32 + pitch / 2.0;
        let cur = i == view.tab;
        if cur {
            c.rrect_fill(
                cx - hw / 2.0,
                y_tabs + f(5.0),
                hw,
                f(40.0),
                f(9.0),
                fade(T.white, 0.08),
            );
            c.rrect_outline(
                cx - hw / 2.0,
                y_tabs + f(5.0),
                hw,
                f(40.0),
                f(9.0),
                stroke(1.0),
                fade(T.ecto, 0.35),
            );
            c.rrect_fill(
                cx - f(12.0),
                y_tabs + f(46.0),
                f(24.0),
                f(3.0),
                f(1.5),
                T.ecto,
            );
        }
        let col = if cur {
            T.ecto
        } else if tab.enabled {
            T.mist
        } else {
            T.fog
        };
        icon(c, tab_icon(tab.name), cx, y_tabs + f(25.0), col, s);
        star(c, tab.badge, cx + f(16.0), y_tabs + f(12.0), f(4.0));
    }

    // Section bar.
    c.rrect_fill(ox, y_sect, pw, sect, 0.0, fade(T.ink_deep, 0.55));
    c.fill(
        ox as i32,
        y_sect as i32,
        (ox + pw) as i32,
        y_sect as i32 + 1,
        fade(T.edge, 0.8),
    );
    c.fill(
        ox as i32,
        (y_sect + sect) as i32 - 1,
        (ox + pw) as i32,
        (y_sect + sect) as i32,
        fade(T.edge, 0.8),
    );
    let by = (y_sect + f(24.0)).round() as i32;
    let mut tx = (ox + f(18.0)).round() as i32;
    if let Some(crumb) = &view.crumb {
        c.text(&fonts.bold, tx, by, crumb, T.mist, true, None, 0);
        tx += fonts.bold.measure(crumb) + f(10.0).round() as i32;
        chevron(
            c,
            tx as f32,
            y_sect + f(18.0),
            'r',
            T.mist,
            f(4.0),
            stroke(1.8),
        );
        tx += f(12.0).round() as i32;
    }
    c.text(&fonts.bold, tx, by, &view.caption, T.bone, true, None, 0);
    let cw = fonts.bold.measure(&view.counter);
    c.text(
        &fonts.bold,
        (ox + pw - f(18.0)) as i32 - cw,
        by,
        &view.counter,
        T.mist,
        true,
        None,
        0,
    );

    draw_footer(c, fonts, view, ox, y_foot, footh, pw, s, stroke);
    draw_hints(c, fonts, view, anim, ox, y_hint, f(HINT), pw, s, stroke);
}

fn tab_icon(name: &str) -> &'static str {
    match name {
        "Player" => "player",
        "Character" => "character",
        "Weapons" => "weapons",
        "Vehicles" => "vehicles",
        "Motorbikes" => "motorbikes",
        "Boats" => "boats",
        "Aircraft" => "aircraft",
        "Teleport" => "teleport",
        "World" => "world",
        "Settings" => "settings",
        _ => "player",
    }
}

fn ghost(c: &mut Canvas, x: f32, y: f32, col: Colour, eye: Colour, sc: f32) {
    let w = 22.0 * sc;
    c.rrect_fill(x, y, w, 22.0 * sc, 11.0 * sc, col);
    c.fill(
        x as i32,
        (y + 11.0 * sc) as i32,
        (x + w) as i32,
        (y + 22.0 * sc) as i32,
        col,
    );
    let r = w / 6.0;
    for i in 0..3 {
        c.circle_fill(x + r + i as f32 * 2.0 * r, y + 22.0 * sc, r, col);
    }
    c.rrect_fill(
        x + 6.0 * sc,
        y + 8.0 * sc,
        3.2 * sc,
        5.6 * sc,
        1.6 * sc,
        eye,
    );
    c.rrect_fill(
        x + 12.8 * sc,
        y + 8.0 * sc,
        3.2 * sc,
        5.6 * sc,
        1.6 * sc,
        eye,
    );
}

fn chevron(c: &mut Canvas, cx: f32, cy: f32, d: char, col: Colour, sz: f32, t: f32) {
    match d {
        'r' => {
            c.line([cx - sz / 2.0, cy - sz], [cx + sz / 2.0, cy], t, col);
            c.line([cx + sz / 2.0, cy], [cx - sz / 2.0, cy + sz], t, col);
        }
        'l' => {
            c.line([cx + sz / 2.0, cy - sz], [cx - sz / 2.0, cy], t, col);
            c.line([cx - sz / 2.0, cy], [cx + sz / 2.0, cy + sz], t, col);
        }
        _ => {}
    }
}

fn bust(c: &mut Canvas, cx: f32, cy: f32, sc: f32, col: Colour, outline: bool, t: f32) {
    if outline {
        c.circle_outline(cx, cy - 5.0 * sc, 4.5 * sc, t, col);
        c.rrect_outline(
            cx - 8.0 * sc,
            cy + 1.0 * sc,
            16.0 * sc,
            10.0 * sc,
            5.0 * sc,
            t,
            col,
        );
    } else {
        c.circle_fill(cx, cy - 5.0 * sc, 4.5 * sc, col);
        c.rrect_fill(
            cx - 8.0 * sc,
            cy + 1.0 * sc,
            16.0 * sc,
            10.0 * sc,
            5.0 * sc,
            col,
        );
    }
}

fn icon(c: &mut Canvas, name: &str, cx: f32, cy: f32, col: Colour, s: f32) {
    match name {
        "player" => bust(c, cx, cy, s, col, false, 0.0),
        "character" => {
            bust(c, cx + 4.0 * s, cy, 0.8 * s, fade(col, 0.65), true, 1.4 * s);
            bust(c, cx - 3.0 * s, cy + 1.0 * s, 0.85 * s, col, false, 0.0);
        }
        "weapons" => {
            c.rrect_fill(cx - 11.0 * s, cy - 7.0 * s, 22.0 * s, 6.5 * s, 2.0 * s, col);
            c.rrect_fill(cx - 10.0 * s, cy - 2.0 * s, 7.0 * s, 12.0 * s, 1.8 * s, col);
            c.rrect_outline(
                cx - 3.0 * s,
                cy - 1.0 * s,
                8.0 * s,
                6.0 * s,
                2.4 * s,
                1.6 * s,
                col,
            );
        }
        "vehicles" => {
            c.rrect_fill(cx - 11.0 * s, cy - 1.0 * s, 22.0 * s, 8.0 * s, 3.0 * s, col);
            c.rrect_fill(cx - 6.5 * s, cy - 7.0 * s, 13.0 * s, 7.0 * s, 3.4 * s, col);
            c.circle_fill(cx - 6.5 * s, cy + 7.5 * s, 3.0 * s, col);
            c.circle_fill(cx + 6.5 * s, cy + 7.5 * s, 3.0 * s, col);
        }
        "motorbikes" => {
            c.circle_outline(cx - 7.0 * s, cy + 5.0 * s, 4.6 * s, 2.0 * s, col);
            c.circle_outline(cx + 7.0 * s, cy + 5.0 * s, 4.6 * s, 2.0 * s, col);
            c.tri(
                [cx - 7.0 * s, cy + 5.0 * s],
                [cx - 1.0 * s, cy - 3.0 * s],
                [cx + 3.5 * s, cy + 5.0 * s],
                col,
            );
            c.rrect_fill(cx - 6.0 * s, cy - 5.0 * s, 8.5 * s, 3.4 * s, 1.7 * s, col);
            c.tri(
                [cx + 2.0 * s, cy - 6.0 * s],
                [cx + 4.4 * s, cy - 7.0 * s],
                [cx + 8.4 * s, cy + 5.0 * s],
                col,
            );
            c.rrect_fill(cx + 1.5 * s, cy - 9.0 * s, 6.0 * s, 2.2 * s, 1.1 * s, col);
        }
        "boats" => {
            c.rrect_fill(cx - 1.0 * s, cy - 10.0 * s, 2.0 * s, 12.0 * s, 0.0, col);
            c.tri(
                [cx + 1.5 * s, cy - 9.0 * s],
                [cx + 1.5 * s, cy + 0.5 * s],
                [cx + 10.0 * s, cy + 0.5 * s],
                col,
            );
            c.tri(
                [cx - 1.5 * s, cy - 6.0 * s],
                [cx - 1.5 * s, cy + 0.5 * s],
                [cx - 8.0 * s, cy + 0.5 * s],
                col,
            );
            c.rrect_fill(cx - 11.0 * s, cy + 3.0 * s, 22.0 * s, 6.0 * s, 3.0 * s, col);
        }
        "aircraft" => {
            c.rrect_fill(cx - 2.6 * s, cy - 11.0 * s, 5.2 * s, 22.0 * s, 2.6 * s, col);
            c.rrect_fill(cx - 11.5 * s, cy - 2.5 * s, 23.0 * s, 5.0 * s, 2.0 * s, col);
            c.rrect_fill(cx - 6.5 * s, cy + 6.5 * s, 13.0 * s, 3.6 * s, 1.6 * s, col);
        }
        "teleport" => {
            c.circle_outline(cx, cy, 8.0 * s, 1.9 * s, col);
            c.circle_fill(cx, cy, 2.6 * s, col);
            for (dx, dy, w, h) in [
                (-1.0, -12.0, 2.0, 4.5),
                (-1.0, 7.5, 2.0, 4.5),
                (-12.0, -1.0, 4.5, 2.0),
                (7.5, -1.0, 4.5, 2.0),
            ] {
                c.rrect_fill(cx + dx * s, cy + dy * s, w * s, h * s, 1.0 * s, col);
            }
        }
        "world" => {
            c.circle_outline(cx, cy, 10.0 * s, 1.8 * s, col);
            c.rrect_fill(cx - 10.0 * s, cy - 0.9 * s, 20.0 * s, 1.8 * s, 0.0, col);
            c.rrect_outline(
                cx - 4.5 * s,
                cy - 10.0 * s,
                9.0 * s,
                20.0 * s,
                4.5 * s,
                1.5 * s,
                col,
            );
        }
        "settings" => {
            for (yy, kx) in [(-7.0, -3.0), (0.0, 4.0), (7.0, -5.0)] {
                c.rrect_fill(
                    cx - 11.0 * s,
                    cy + (yy - 1.0) * s,
                    22.0 * s,
                    2.0 * s,
                    1.0 * s,
                    col,
                );
                c.circle_fill(cx + kx * s, cy + yy * s, 3.2 * s, col);
            }
        }
        _ => {}
    }
}

fn magnifier(c: &mut Canvas, cx: f32, cy: f32, col: Colour, s: f32) {
    c.circle_outline(cx, cy, 6.0 * s, 1.8 * s, col);
    c.line(
        [cx + 4.2 * s, cy + 4.2 * s],
        [cx + 9.0 * s, cy + 9.0 * s],
        2.4 * s,
        col,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_search(
    c: &mut Canvas,
    fonts: &Fonts,
    sv: &crate::model::SearchView,
    anim: &Anim,
    ox: f32,
    y_list: f32,
    rowh: f32,
    pw: f32,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    let fx = ox + f(8.0);
    let fy = y_list + f(4.0);
    let fw = f(458.0);
    let fh = f(32.0);
    let typed = anim.typed_ago_ms <= 600.0;
    if typed {
        c.rrect_outline(
            fx - f(2.0),
            fy - f(2.0),
            fw + f(4.0),
            fh + f(4.0),
            f(12.0),
            stroke(3.0),
            fade(T.ecto, 0.22),
        );
    }
    c.rrect_fill(fx, fy, fw, fh, f(T.radius_field), T.raised);
    let ot = if typed { stroke(2.0) } else { stroke(1.5) };
    c.rrect_outline(
        fx,
        fy,
        fw,
        fh,
        f(T.radius_field),
        ot,
        if typed { T.ecto } else { fade(T.ecto, 0.60) },
    );
    magnifier(c, fx + f(20.0), fy + f(15.0), T.ecto, s);
    let tx = (fx + f(40.0)).round() as i32;
    let ty = (fy + f(23.0)).round() as i32;
    if sv.query.is_empty() {
        let hint = format!("Type to search {} {}", sv.total, sv.noun);
        c.text(
            &fonts.body,
            tx + f(4.0).round() as i32,
            ty,
            &hint,
            T.placeholder,
            true,
            None,
            0,
        );
        if anim.caret_on || typed {
            c.rrect_fill(fx + f(40.0), fy + f(7.0), f(2.0), f(19.0), f(1.0), T.ecto);
        }
    } else {
        c.text(&fonts.body, tx, ty, &sv.query, T.white, true, None, 0);
        if anim.caret_on || typed {
            let cx = tx as f32 + fonts.body.measure(&sv.query) as f32 + f(1.5);
            c.rrect_fill(cx, fy + f(7.0), f(2.0), f(19.0), f(1.0), T.ecto);
        }
        let cx = fx + fw - f(22.0);
        c.circle_fill(cx, fy + f(16.0), f(9.0), fade(T.white, 0.14));
        c.line(
            [cx - f(3.5), fy + f(12.5)],
            [cx + f(3.5), fy + f(19.5)],
            1.8 * s,
            T.bone,
        );
        c.line(
            [cx + f(3.5), fy + f(12.5)],
            [cx - f(3.5), fy + f(19.5)],
            1.8 * s,
            T.bone,
        );
    }
    let _ = (rowh, pw);
}

#[allow(clippy::too_many_arguments)]
fn draw_empty(
    c: &mut Canvas,
    fonts: &Fonts,
    view: &View,
    ox: f32,
    top: f32,
    h: f32,
    pw: f32,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    let cx = ox + pw / 2.0;
    let cy = top + h * 0.42;
    ghost(
        c,
        cx - f(22.0),
        cy - f(48.0),
        fade(T.mist, 0.55),
        T.ink_bot,
        2.0 * s,
    );
    // x-shaped eyes: overdraw the default eyes by painting after, using a slightly larger ghost then...
    // The ghost helper already draws eyes in ink-bot; fade mist body is enough.
    let q = view.search.as_ref().map(|s| s.query.as_str()).unwrap_or("");
    let noun = view.search.as_ref().map(|s| s.noun).unwrap_or("models");
    let noun = noun.trim_end_matches('s');
    let title = {
        let inner = trunc(&fonts.body, q, f(200.0) as i32);
        format!("No {noun} matches \"{inner}\"")
    };
    let tw = fonts.body.measure(&title);
    c.text(
        &fonts.body,
        (cx - tw as f32 / 2.0) as i32,
        (cy - f(4.0)) as i32,
        &title,
        T.bone,
        true,
        None,
        0,
    );
    let sub = "Check the spelling, or clear the search.";
    let sw = fonts.help.measure(sub);
    c.text(
        &fonts.help,
        (cx - sw as f32 / 2.0) as i32,
        (cy + f(26.0)) as i32,
        sub,
        T.mist,
        true,
        None,
        0,
    );
    let chip = "Clear search";
    let cw = fonts.bold.measure(chip) as f32 + f(28.0);
    c.rrect_outline(
        cx - cw / 2.0,
        cy + f(46.0),
        cw,
        f(28.0),
        f(14.0),
        stroke(1.5),
        T.ecto,
    );
    let chw = fonts.bold.measure(chip);
    c.text(
        &fonts.bold,
        (cx - chw as f32 / 2.0) as i32,
        (cy + f(66.0)) as i32,
        chip,
        T.ecto,
        false,
        None,
        0,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_row(
    c: &mut Canvas,
    fonts: &Fonts,
    r: &crate::model::Row,
    selected_layer: bool,
    is_highlight: bool,
    anim: &Anim,
    ox: f32,
    y: f32,
    rowh: f32,
    pw: f32,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    if r.group_header {
        c.text(
            &fonts.bold,
            (ox + f(20.0)) as i32,
            (y + f(28.0)) as i32,
            &r.label,
            T.mist,
            true,
            None,
            0,
        );
        let lw = fonts.bold.measure(&r.label) as f32;
        c.fill(
            (ox + f(20.0) + lw + f(8.0)) as i32,
            (y + rowh / 2.0) as i32,
            (ox + pw - f(28.0)) as i32,
            (y + rowh / 2.0) as i32 + 1,
            fade(T.stroke, 0.8),
        );
        return;
    }
    let warn = selected_layer && is_highlight && !r.enabled;
    let pressed = selected_layer && is_highlight && anim.press > 0.05;
    if selected_layer {
        let col = if warn { T.sodium } else { T.ecto };
        let a = if pressed { 0.30 } else { 0.16 };
        c.rrect_fill(
            ox + f(8.0),
            y + f(2.0),
            f(458.0),
            f(36.0),
            f(T.radius_plate),
            fade(col, a),
        );
        c.rrect_outline(
            ox + f(8.0),
            y + f(2.0),
            f(458.0),
            f(36.0),
            f(T.radius_plate),
            stroke(1.0),
            fade(col, 0.50),
        );
        let bar_w = if pressed { f(5.0) } else { f(3.5) };
        c.rrect_fill(ox + f(13.0), y + f(10.0), bar_w, f(20.0), f(1.75), col);
    }
    let fg = if !r.enabled {
        T.fog
    } else if selected_layer {
        T.white
    } else {
        T.bone
    };
    let right_w = right_width(fonts, r, s);
    // v0.5.11: a chip is fitted to the room left after the label and its stars, and shortened with "..." if needed.
    let chip_fit = r.chip.as_ref().map(|chip| {
        let (right, room) = chip_place(fonts, r, ox, pw, s);
        ChipFit {
            text: fit_chip(fonts, chip, room, s),
            right,
        }
    });
    let maxw = match &chip_fit {
        // The label keeps its full width: the chip gives way, not the label.
        Some(fit) => {
            let chip_w = if fit.text.is_empty() {
                0.0
            } else {
                fonts.bold.measure(&fit.text) as f32 + f(28.0)
            };
            let chip_left = fit.right - chip_w;
            (chip_left - f(10.0) - stars_width(r.badge, s) - (ox + f(28.0))) as i32
        }
        None => (f(424.0) - right_w - f(28.0)) as i32,
    };
    let label = trunc(&fonts.body, &r.label, maxw);
    let tx = (ox + f(28.0)).round() as i32;
    let ty = (y + f(28.0)).round() as i32;
    // Match chips behind the glyphs.
    if !r.match_ranges.is_empty() {
        let mut acc = 0i32;
        let chars: Vec<char> = r.label.chars().collect();
        let mut byte = 0usize;
        for (i, ch) in chars.iter().enumerate() {
            let start = byte;
            byte += ch.len_utf8();
            let w = fonts.body.glyph(*ch).map(|g| g.advance).unwrap_or(0);
            if r.match_ranges.iter().any(|&(a, b)| start < b && byte > a) && acc + w <= maxw {
                let hx = tx + acc;
                c.rrect_fill(
                    hx as f32,
                    y + f(8.0),
                    w as f32,
                    f(24.0),
                    f(4.0),
                    fade(T.sodium, 0.34),
                );
                c.fill(
                    hx,
                    (y + f(8.0) + f(24.0) - f(2.0)) as i32,
                    hx + w,
                    (y + f(8.0) + f(24.0)) as i32,
                    T.sodium,
                );
            }
            acc += w;
            let _ = i;
            if acc > maxw {
                break;
            }
        }
    }
    c.text(&fonts.body, tx, ty, &label, fg, true, None, 0);
    let lw = fonts.body.measure(&label) as f32;
    star(c, r.badge, tx as f32 + lw + f(10.0), y + f(19.0), f(5.5));
    if let Some(fit) = &chip_fit
        && !fit.text.is_empty()
    {
        draw_chip(c, fonts, fit.right, y, &fit.text, s, stroke);
    }
    draw_right(
        c,
        fonts,
        r,
        selected_layer,
        is_highlight,
        r.enabled,
        ox,
        y,
        rowh,
        pw,
        s,
        stroke,
        fg,
    );
}

/// Green: new and checked; orange: new or changed, test it in the game; red: broken; grey: pending.
const STAR_NEW: Colour = [120, 220, 110, 255];
const STAR_TEST: Colour = [255, 140, 50, 255];
const STAR_BROKEN: Colour = [235, 70, 70, 255];
const STAR_PENDING: Colour = [150, 150, 150, 255];

/// The stars of `badge`, side by side from (`cx`, `cy`): green, orange, red, grey.
fn star(c: &mut Canvas, badge: crate::model::Badge, cx: f32, cy: f32, r: f32) {
    use crate::model::Badge;
    let mut cx = cx;
    for (kind, col) in [
        (Badge::NEW, STAR_NEW),
        (Badge::TEST, STAR_TEST),
        (Badge::BROKEN, STAR_BROKEN),
        (Badge::PENDING, STAR_PENDING),
    ] {
        if badge.has(kind) {
            one_star(c, col, cx, cy, r);
            cx += r * 2.4;
        }
    }
}

/// A five-pointed star drawn from triangles (no glyph needed), centred at (`cx`, `cy`), `r` to its points.
fn one_star(c: &mut Canvas, col: Colour, cx: f32, cy: f32, r: f32) {
    let at = |k: usize, rad: f32| {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
        [cx + rad * a.cos(), cy + rad * a.sin()]
    };
    for k in 0..10 {
        let (r0, r1) = if k % 2 == 0 {
            (r, r * 0.45)
        } else {
            (r * 0.45, r)
        };
        c.tri([cx, cy], at(k, r0), at(k + 1, r1), col);
    }
}

/// Width the stars of `badge` take after the label, from the label's end to the last star's edge
/// (the first star is centred 10 px after the label, radius 5.5, the next every 2.4 radii).
fn stars_width(badge: crate::model::Badge, s: f32) -> f32 {
    use crate::model::Badge;
    let n = [Badge::NEW, Badge::TEST, Badge::BROKEN, Badge::PENDING]
        .iter()
        .filter(|k| badge.has(**k))
        .count();
    if n == 0 {
        0.0
    } else {
        (10.0 + 11.0 + 13.2 * (n - 1) as f32) * s
    }
}

/// A row's chip as drawn: its text (shortened with "..." when it does not fit) and its right edge.
#[derive(Clone, Debug, PartialEq)]
struct ChipFit {
    text: String,
    right: f32,
}

/// The width the row's own right-side control takes, without its chip. An action row (`Nothing`)
/// keeps 16 px for the run triangle drawn on the selected row.
fn control_width(fonts: &Fonts, r: &crate::model::Row, s: f32) -> f32 {
    let f = |v: f32| v * s;
    match &r.right {
        Right::Nothing => f(16.0),
        Right::Submenu => f(16.0),
        Right::Toggle(_) => f(48.0),
        Right::Slider { text, .. } => f(130.0).max(fonts.body.measure(text) as f32 + f(90.0)),
        Right::Value(v) => fonts.body.measure(v) as f32 + f(28.0),
        Right::Segment { .. } => f(92.0) * 2.0 + f(8.0),
    }
}

/// Where a row's chip goes and how wide it may be: its right edge sits before the row's own
/// right-side control, and its left edge stays after the label, its stars and a 10 px gap.
/// Returns (right edge, widest pill).
///
/// v0.5.11: the chip used to be drawn at `ox + pw - 28 - right_w`, and `right_w` already included
/// the chip, so `draw_chip` took the chip's width off a second time. A long chip then landed on the
/// label or past the panel's left edge (Vehicles > Driver Mod).
fn chip_place(
    fonts: &Fonts,
    r: &crate::model::Row,
    ox: f32,
    pw: f32,
    s: f32,
) -> (f32, f32) {
    let f = |v: f32| v * s;
    let right = ox + pw - f(28.0) - control_width(fonts, r, s) - f(8.0);
    let label_end =
        ox + f(28.0) + fonts.body.measure(&r.label) as f32 + stars_width(r.badge, s) + f(10.0);
    let room = (right - label_end).max(0.0);
    (right, room)
}

/// The chip text shortened with "..." so its pill is at most `room` wide.
fn fit_chip(fonts: &Fonts, chip: &str, room: f32, s: f32) -> String {
    let max_text = (room - 28.0 * s).floor() as i32;
    if fonts.bold.measure(chip) <= max_text {
        chip.to_owned()
    } else if fonts.bold.measure("...") <= max_text {
        trunc(&fonts.bold, chip, max_text)
    } else {
        // Not even "..." fits beside the label: no chip rather than one over the label.
        String::new()
    }
}

fn right_width(fonts: &Fonts, r: &crate::model::Row, s: f32) -> f32 {
    let f = |v: f32| v * s;
    let chip = r
        .chip
        .as_ref()
        .map(|t| fonts.bold.measure(t) as f32 + f(36.0))
        .unwrap_or(0.0);
    let w = match &r.right {
        Right::Nothing => 0.0,
        Right::Submenu => f(16.0),
        Right::Toggle(_) => f(48.0),
        Right::Slider { text, .. } => f(130.0).max(fonts.body.measure(text) as f32 + f(90.0)),
        Right::Value(v) => fonts.body.measure(v) as f32 + f(28.0),
        Right::Segment { .. } => f(92.0) * 2.0 + f(8.0),
    };
    w + chip
}

#[allow(clippy::too_many_arguments)]
fn draw_chip(
    c: &mut Canvas,
    fonts: &Fonts,
    right: f32,
    y: f32,
    text: &str,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    let tw = fonts.bold.measure(text) as f32;
    let w = tw + f(28.0);
    let x = right - w;
    let cy = y + f(20.0);
    c.rrect_outline(x, cy - f(11.0), w, f(22.0), f(11.0), stroke(1.5), T.ecto);
    // tick
    c.line(
        [x + f(8.0), cy],
        [x + f(11.0), cy + f(3.0)],
        1.6 * s,
        T.ecto,
    );
    c.line(
        [x + f(11.0), cy + f(3.0)],
        [x + f(16.0), cy - f(4.0)],
        1.6 * s,
        T.ecto,
    );
    c.text(
        &fonts.bold,
        (x + f(20.0)) as i32,
        (y + f(26.0)) as i32,
        text,
        T.ecto,
        true,
        None,
        0,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_right(
    c: &mut Canvas,
    fonts: &Fonts,
    r: &crate::model::Row,
    selected_layer: bool,
    is_highlight: bool,
    enabled: bool,
    ox: f32,
    y: f32,
    rowh: f32,
    pw: f32,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
    fg: Colour,
) {
    let f = |v: f32| v * s;
    let right = ox + pw - f(28.0);
    let cy = y + rowh / 2.0;
    match &r.right {
        Right::Nothing => {
            if selected_layer && is_highlight && enabled && !r.group_header {
                // run triangle
                c.tri(
                    [right - f(10.0), cy - f(7.0)],
                    [right, cy],
                    [right - f(10.0), cy + f(7.0)],
                    T.ecto,
                );
            }
            if !enabled {
                info_icon(c, right - f(10.0), cy, s);
            }
        }
        Right::Submenu => {
            let col = if !enabled {
                T.fog
            } else if selected_layer {
                T.white
            } else {
                T.mist
            };
            chevron(c, right - f(5.0), cy, 'r', col, f(5.0), stroke(2.0));
        }
        Right::Toggle(on) => {
            let x = right - f(40.0);
            let y0 = cy - f(11.0);
            if !enabled {
                c.rrect_outline(x, y0, f(40.0), f(22.0), f(11.0), stroke(1.5), T.fog);
                c.circle_fill(x + f(11.0), cy, f(6.5), T.fog);
            } else if *on {
                c.rrect_fill(x, y0, f(40.0), f(22.0), f(11.0), T.ecto);
                c.circle_fill(x + f(40.0) - f(11.0), cy, f(7.5), T.on_ecto);
                // tick inside knob
                let kx = x + f(29.0);
                c.line(
                    [kx - f(3.0), cy],
                    [kx - f(0.5), cy + f(3.0)],
                    1.8 * s,
                    T.ecto,
                );
                c.line(
                    [kx - f(0.5), cy + f(3.0)],
                    [kx + f(4.0), cy - f(3.5)],
                    1.8 * s,
                    T.ecto,
                );
            } else {
                c.rrect_fill(x, y0, f(40.0), f(22.0), f(11.0), T.off_track);
                c.rrect_outline(x, y0, f(40.0), f(22.0), f(11.0), stroke(1.5), T.stroke);
                c.circle_fill(x + f(11.0), cy, f(6.5), T.knob);
            }
        }
        Right::Slider { frac, ticks, text } => {
            let track_x0 = ox + f(280.0);
            let track_x1 = ox + f(392.0);
            let tw = track_x1 - track_x0;
            c.rrect_fill(track_x0, cy - f(3.0), tw, f(6.0), f(3.0), T.track);
            let fill_w = tw * frac.clamp(0.0, 1.0);
            c.rrect_fill(track_x0, cy - f(3.0), fill_w, f(6.0), f(3.0), T.ecto);
            if enabled {
                let tx = track_x0 + fill_w;
                let tr = f(7.0);
                if selected_layer && is_highlight {
                    c.circle_outline(tx, cy, f(9.0), stroke(2.0), T.ecto);
                }
                c.circle_fill(tx, cy, tr, T.white);
            }
            if *ticks > 0 && *ticks <= 10 {
                for i in 0..=*ticks {
                    let dx = track_x0 + tw * (i as f32 / *ticks as f32);
                    c.circle_fill(dx, cy, f(1.5), fade(T.bone, 0.55));
                }
            }
            let vw = fonts.body.measure(text);
            let vc = if selected_layer && is_highlight {
                T.ecto
            } else {
                fg
            };
            c.text(
                &fonts.body,
                (ox + pw - f(16.0)) as i32 - vw,
                (y + f(28.0)) as i32,
                text,
                vc,
                true,
                None,
                0,
            );
        }
        Right::Value(v) => {
            let col = if !enabled { T.fog } else { fg };
            if enabled {
                let tcol = if selected_layer {
                    T.ecto
                } else {
                    fade(T.mist, 0.55)
                };
                chevron(
                    c,
                    right - fonts.body.measure(v) as f32 - f(16.0),
                    cy,
                    'l',
                    tcol,
                    f(4.0),
                    stroke(2.0),
                );
                chevron(c, right - f(4.0), cy, 'r', tcol, f(4.0), stroke(2.0));
            }
            let vw = fonts.body.measure(v);
            c.text(
                &fonts.body,
                (right - f(12.0)) as i32 - vw,
                (y + f(28.0)) as i32,
                v,
                col,
                true,
                None,
                0,
            );
        }
        Right::Segment { opts, index } => {
            let seg_w = f(92.0);
            let h = f(30.0);
            let total = seg_w * opts.len() as f32;
            let x0 = right - total;
            let y0 = cy - h / 2.0;
            c.rrect_fill(x0, y0, total, h, h / 2.0, T.raised);
            c.rrect_outline(
                x0,
                y0,
                total,
                h,
                h / 2.0,
                stroke(1.5),
                if selected_layer && is_highlight {
                    T.ecto
                } else {
                    T.stroke
                },
            );
            let i = (*index).min(opts.len().saturating_sub(1));
            let ax = x0 + seg_w * i as f32 + f(3.0);
            c.rrect_fill(ax, y0 + f(3.0), seg_w - f(6.0), f(24.0), f(12.0), T.ecto);
            for (k, lab) in opts.iter().enumerate() {
                let col = if k == i { T.on_ecto } else { T.mist };
                let lw = fonts.bold.measure(lab);
                let cx = x0 + seg_w * k as f32 + seg_w / 2.0 - lw as f32 / 2.0;
                c.text(
                    &fonts.bold,
                    cx as i32,
                    (y + f(26.0)) as i32,
                    lab,
                    col,
                    k != i,
                    None,
                    0,
                );
            }
        }
    }
}

fn info_icon(c: &mut Canvas, cx: f32, cy: f32, s: f32) {
    c.circle_outline(cx, cy, 10.0 * s, 1.6 * s, T.fog);
    c.rrect_fill(cx - 1.2 * s, cy - 3.5 * s, 2.4 * s, 8.0 * s, 1.0 * s, T.fog);
    // The "i" is a bar; a dot above would need another circle. Place a short cap.
    c.circle_fill(cx, cy - 6.0 * s, 1.3 * s, T.fog);
}

fn draw_scrollbar(
    c: &mut Canvas,
    view: &View,
    ox: f32,
    rows_top: f32,
    rowh: f32,
    shown: usize,
    pw: f32,
    s: f32,
) {
    if !view.more_above && !view.more_below {
        return;
    }
    let f = |v: f32| v * s;
    let track_h = rowh * shown as f32 - f(16.0);
    if track_h <= 0.0 {
        return;
    }
    let x = ox + pw - f(10.0);
    let y = rows_top + f(8.0);
    c.rrect_fill(x, y, f(4.0), track_h, f(2.0), fade(T.white, 0.14));
    // Approximate total from more flags: we only know the visible slice. Thumb size min 24.
    let n_vis = view.rows.len().max(1);
    let extra = usize::from(view.more_above) * view.scroll + usize::from(view.more_below) * n_vis;
    let n = (n_vis + extra).max(n_vis);
    let frac = n_vis as f32 / n as f32;
    let th = (track_h * frac).max(f(24.0)).min(track_h);
    let max_off = (track_h - th).max(0.0);
    let t = if n <= n_vis {
        0.0
    } else {
        view.scroll as f32 / (n - n_vis) as f32
    };
    c.rrect_fill(
        x,
        y + max_off * t.clamp(0.0, 1.0),
        f(4.0),
        th,
        f(2.0),
        fade(T.ecto, 0.90),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_footer(
    c: &mut Canvas,
    fonts: &Fonts,
    view: &View,
    ox: f32,
    y: f32,
    h: f32,
    pw: f32,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    c.rrect_fill(
        ox,
        y,
        pw,
        h,
        0.0,
        fade(
            T.ink_deep,
            0.94 * (view.footer_fade).clamp(0.0, 1.0).max(0.5),
        ),
    );
    let kind = view.footer_kind;
    let tint = match kind {
        FooterKind::Help | FooterKind::Working => None,
        FooterKind::Success => Some(T.ecto),
        FooterKind::Warn => Some(T.sodium),
        FooterKind::Error => Some(T.signal),
    };
    let fade_a = view.footer_fade.clamp(0.0, 1.0);
    if let Some(col) = tint {
        c.rrect_fill(ox, y, pw, h, 0.0, fade(col, 0.14 * fade_a));
        c.fill(
            ox as i32,
            y as i32,
            ox as i32 + f(4.0) as i32,
            (y + h) as i32,
            fade(col, fade_a),
        );
        status_icon(c, kind, ox + f(30.0), y + h / 2.0, col, s);
    }
    let text_x = if tint.is_some() {
        ox + f(54.0)
    } else {
        ox + f(16.0)
    };
    let width = if tint.is_some() {
        f(412.0)
    } else {
        pw - f(32.0)
    };
    let mut lines = wrap(&fonts.help, &view.footer, width as i32);
    if lines.len() > 2 {
        if let Some(last) = lines.get_mut(1) {
            *last = trunc(&fonts.help, last, width as i32);
        }
        lines.truncate(2);
    }
    let col = T.bone;
    match lines.len() {
        0 => {}
        1 => {
            c.text(
                &fonts.help,
                text_x as i32,
                (y + f(36.0)) as i32,
                &lines[0],
                fade(col, fade_a),
                true,
                None,
                0,
            );
        }
        _ => {
            c.text(
                &fonts.help,
                text_x as i32,
                (y + f(28.0)) as i32,
                &lines[0],
                fade(col, fade_a),
                true,
                None,
                0,
            );
            c.text(
                &fonts.help,
                text_x as i32,
                (y + f(52.0)) as i32,
                &lines[1],
                fade(col, fade_a),
                true,
                None,
                0,
            );
        }
    }
    if matches!(kind, FooterKind::Error | FooterKind::Warn)
        && let Some(p) = view.footer_progress
    {
        c.rrect_fill(
            ox,
            y + h - f(3.0),
            pw * p.clamp(0.0, 1.0),
            f(3.0),
            0.0,
            fade(tint.unwrap_or(T.signal), fade_a),
        );
    }
    let _ = stroke;
}

fn status_icon(c: &mut Canvas, kind: FooterKind, cx: f32, cy: f32, col: Colour, s: f32) {
    match kind {
        FooterKind::Error => {
            c.circle_fill(cx, cy, 10.0 * s, col);
            c.line(
                [cx - 4.0 * s, cy - 4.0 * s],
                [cx + 4.0 * s, cy + 4.0 * s],
                2.2 * s,
                T.on_ecto,
            );
            c.line(
                [cx + 4.0 * s, cy - 4.0 * s],
                [cx - 4.0 * s, cy + 4.0 * s],
                2.2 * s,
                T.on_ecto,
            );
        }
        FooterKind::Warn => {
            c.tri(
                [cx, cy - 10.0 * s],
                [cx + 11.0 * s, cy + 8.0 * s],
                [cx - 11.0 * s, cy + 8.0 * s],
                col,
            );
            c.rrect_fill(
                cx - 1.1 * s,
                cy - 3.5 * s,
                2.2 * s,
                7.0 * s,
                1.0 * s,
                T.on_ecto,
            );
            c.circle_fill(cx, cy + 5.4 * s, 1.3 * s, T.on_ecto);
        }
        FooterKind::Success => {
            c.circle_fill(cx, cy, 10.0 * s, col);
            c.line(
                [cx - 4.5 * s, cy],
                [cx - 1.0 * s, cy + 4.0 * s],
                2.2 * s,
                T.on_ecto,
            );
            c.line(
                [cx - 1.0 * s, cy + 4.0 * s],
                [cx + 5.0 * s, cy - 4.0 * s],
                2.2 * s,
                T.on_ecto,
            );
        }
        FooterKind::Working => {
            for i in 0..3 {
                c.circle_fill(
                    cx - 8.0 * s + i as f32 * 8.0 * s,
                    cy,
                    2.2 * s,
                    fade(T.mist, 0.6),
                );
            }
        }
        FooterKind::Help => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_hints(
    c: &mut Canvas,
    fonts: &Fonts,
    view: &View,
    anim: &Anim,
    ox: f32,
    y: f32,
    h: f32,
    pw: f32,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) {
    let f = |v: f32| v * s;
    c.rrect_fill(ox, y, pw, h, 0.0, fade(T.ink_deep, 0.94));
    let cy = y + h / 2.0;
    let mut x = ox + f(12.0);
    let mode = if anim.hint_pad { "pad" } else { "kb" };
    let kind = if anim.hint_pad && view.hint == HintMode::Search {
        HintMode::List
    } else {
        view.hint
    };
    if mode == "kb" {
        match kind {
            HintMode::Search => {
                x = keycap(c, fonts, x, cy, "A-Z", None, s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Type", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "", Some('u'), s, &stroke);
                x = keycap(c, fonts, x, cy, "", Some('d'), s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Move", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Enter", None, s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Select", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Bksp", None, s, &stroke) + f(6.0);
                label_hint(c, fonts, x, cy, "Erase", s);
            }
            HintMode::Slider => {
                x = keycap(c, fonts, x, cy, "", Some('l'), s, &stroke);
                x = keycap(c, fonts, x, cy, "", Some('r'), s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Adjust", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Bksp", None, s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Back", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Tab", None, s, &stroke) + f(6.0);
                label_hint(c, fonts, x, cy, "Tabs", s);
            }
            HintMode::List => {
                x = keycap(c, fonts, x, cy, "", Some('u'), s, &stroke);
                x = keycap(c, fonts, x, cy, "", Some('d'), s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Move", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Enter", None, s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Select", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Bksp", None, s, &stroke) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Back", s) + f(10.0);
                x = keycap(c, fonts, x, cy, "Tab", None, s, &stroke) + f(6.0);
                label_hint(c, fonts, x, cy, "Tabs", s);
            }
        }
    } else {
        match kind {
            HintMode::Slider => {
                x = dpad(c, x, cy, true, s) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Adjust", s) + f(10.0);
                x = padbtn(c, fonts, x, cy, 'B', s) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Back", s) + f(10.0);
                x = pill(c, fonts, x, cy, "LB", s) + f(3.0);
                x = pill(c, fonts, x, cy, "RB", s) + f(6.0);
                label_hint(c, fonts, x, cy, "Tabs", s);
            }
            _ => {
                x = dpad(c, x, cy, false, s) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Move", s) + f(10.0);
                x = padbtn(c, fonts, x, cy, 'A', s) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Select", s) + f(10.0);
                x = padbtn(c, fonts, x, cy, 'B', s) + f(6.0);
                x = label_hint(c, fonts, x, cy, "Back", s) + f(10.0);
                x = pill(c, fonts, x, cy, "LB", s) + f(3.0);
                x = pill(c, fonts, x, cy, "RB", s) + f(6.0);
                label_hint(c, fonts, x, cy, "Tabs", s);
            }
        }
    }
}

fn label_hint(c: &mut Canvas, fonts: &Fonts, x: f32, cy: f32, text: &str, s: f32) -> f32 {
    let w = fonts.bold.measure(text);
    c.text(
        &fonts.bold,
        x as i32,
        (cy + 6.0 * s / 2.0) as i32,
        text,
        T.mist,
        true,
        None,
        0,
    );
    x + w as f32
}

fn keycap(
    c: &mut Canvas,
    fonts: &Fonts,
    x: f32,
    cy: f32,
    text: &str,
    arrow: Option<char>,
    s: f32,
    stroke: &impl Fn(f32) -> f32,
) -> f32 {
    let h = 24.0 * s;
    let w = if arrow.is_some() {
        h
    } else {
        (fonts.bold.measure(text) as f32 + 14.0 * s).max(h)
    };
    let y = cy - h / 2.0;
    c.rrect_fill(x, y, w, h, 6.0 * s, T.raised);
    c.rrect_outline(x, y, w, h, 6.0 * s, stroke(1.4), T.stroke);
    if let Some(d) = arrow {
        let (p0, p1, p2) = match d {
            'u' => (
                [x + w / 2.0, cy - 5.0 * s],
                [x + w / 2.0 + 5.0 * s, cy + 4.0 * s],
                [x + w / 2.0 - 5.0 * s, cy + 4.0 * s],
            ),
            'd' => (
                [x + w / 2.0, cy + 5.0 * s],
                [x + w / 2.0 + 5.0 * s, cy - 4.0 * s],
                [x + w / 2.0 - 5.0 * s, cy - 4.0 * s],
            ),
            'l' => (
                [x + w / 2.0 - 5.0 * s, cy],
                [x + w / 2.0 + 4.0 * s, cy - 5.0 * s],
                [x + w / 2.0 + 4.0 * s, cy + 5.0 * s],
            ),
            _ => (
                [x + w / 2.0 + 5.0 * s, cy],
                [x + w / 2.0 - 4.0 * s, cy - 5.0 * s],
                [x + w / 2.0 - 4.0 * s, cy + 5.0 * s],
            ),
        };
        c.tri(p0, p1, p2, T.bone);
    } else {
        let tw = fonts.bold.measure(text);
        c.text(
            &fonts.bold,
            (x + (w - tw as f32) / 2.0) as i32,
            (cy + 5.0 * s) as i32,
            text,
            T.bone,
            true,
            None,
            0,
        );
    }
    x + w + 2.0 * s
}

fn padbtn(c: &mut Canvas, fonts: &Fonts, x: f32, cy: f32, letter: char, s: f32) -> f32 {
    let r = 12.0 * s;
    let col = match letter {
        'A' => theme::PAD_A,
        'B' => theme::PAD_B,
        'X' => theme::PAD_X,
        _ => theme::PAD_Y,
    };
    c.circle_fill(x + r, cy, r, col);
    let t = letter.to_string();
    let tw = fonts.bold.measure(&t);
    c.text(
        &fonts.bold,
        (x + r - tw as f32 / 2.0) as i32,
        (cy + 5.0 * s) as i32,
        &t,
        T.on_ecto,
        false,
        None,
        0,
    );
    x + r * 2.0
}

fn pill(c: &mut Canvas, fonts: &Fonts, x: f32, cy: f32, text: &str, s: f32) -> f32 {
    let h = 20.0 * s;
    let w = fonts.bold.measure(text) as f32 + 14.0 * s;
    c.rrect_fill(x, cy - h / 2.0, w, h, h / 2.0, T.raised);
    c.rrect_outline(x, cy - h / 2.0, w, h, h / 2.0, 1.2 * s, T.stroke);
    let tw = fonts.bold.measure(text);
    c.text(
        &fonts.bold,
        (x + (w - tw as f32) / 2.0) as i32,
        (cy + 5.0 * s) as i32,
        text,
        T.bone,
        true,
        None,
        0,
    );
    x + w
}

fn dpad(c: &mut Canvas, x: f32, cy: f32, adjust: bool, s: f32) -> f32 {
    let size = 24.0 * s;
    let arm = 8.0 * s;
    let cx = x + size / 2.0;
    c.rrect_fill(
        cx - arm / 2.0,
        cy - size / 2.0,
        arm,
        size,
        2.0 * s,
        T.raised,
    );
    c.rrect_fill(
        cx - size / 2.0,
        cy - arm / 2.0,
        size,
        arm,
        2.0 * s,
        T.raised,
    );
    let lit = T.ecto;
    if adjust {
        c.rrect_fill(cx - size / 2.0, cy - arm / 2.0, size, arm, 2.0 * s, lit);
    } else {
        c.rrect_fill(cx - arm / 2.0, cy - size / 2.0, arm, size, 2.0 * s, lit);
    }
    x + size
}

/// Straight RGBA to a PNG file (for previews on the box).
pub fn write_png(
    path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::File::create(path)?;
    let mut raw = Vec::with_capacity((width as usize + 1) * height as usize + rgba.len());
    for y in 0..height as usize {
        raw.push(0);
        let row = &rgba[y * width as usize * 4..(y + 1) * width as usize * 4];
        raw.extend_from_slice(row);
    }
    let z = deflate_store(&raw);
    f.write_all(b"\x89PNG\r\n\x1a\n")?;
    write_chunk(&mut f, b"IHDR", &{
        let mut d = Vec::new();
        d.extend(width.to_be_bytes());
        d.extend(height.to_be_bytes());
        d.extend([8u8, 6, 0, 0, 0]);
        d
    })?;
    write_chunk(&mut f, b"IDAT", &z)?;
    write_chunk(&mut f, b"IEND", &[])?;
    let _ = z;
    Ok(())
}

fn write_chunk(f: &mut std::fs::File, typ: &[u8; 4], data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    f.write_all(&(data.len() as u32).to_be_bytes())?;
    f.write_all(typ)?;
    f.write_all(data)?;
    let mut crc = crc32();
    crc.update(typ);
    crc.update(data);
    f.write_all(&crc.finish().to_be_bytes())
}

/// zlib stored (no compression) blocks, valid for PNG IDAT.
fn deflate_store(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut i = 0;
    while i < data.len() {
        let n = (data.len() - i).min(65535);
        let last = i + n >= data.len();
        out.push(if last { 0x01 } else { 0x00 });
        let n16 = n as u16;
        out.extend(n16.to_le_bytes());
        out.extend((!n16).to_le_bytes());
        out.extend_from_slice(&data[i..i + n]);
        i += n;
    }
    let mut adler = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        adler = (adler + u32::from(b)) % 65521;
        s2 = (s2 + adler) % 65521;
    }
    out.extend((s2 << 16 | adler).to_be_bytes());
    out
}

fn crc32() -> Crc32 {
    Crc32 { v: 0xffff_ffff }
}

struct Crc32 {
    v: u32,
}
impl Crc32 {
    fn update(&mut self, data: &[u8]) {
        let mut v = self.v;
        for &b in data {
            v ^= u32::from(b);
            for _ in 0..8 {
                v = if v & 1 != 0 {
                    (v >> 1) ^ 0xEDB8_8320
                } else {
                    v >> 1
                };
            }
        }
        self.v = v;
    }
    fn finish(self) -> u32 {
        !self.v
    }
}


/// The speedometer panel (v0.5.4): the preview box's look made small, at scale 1.
pub const SPEEDO_W: f32 = 168.0;
pub const SPEEDO_H: f32 = 108.0;
const SPEEDO_HEAD: f32 = 34.0;

/// Paints the speedometer: the ring, the ink, the header with SPEED and MPH and its ecto line, the number in the
/// display face. Premultiplied RGBA, (width, height, pixels).
pub fn paint_speedo(fonts: &Fonts, number: &str) -> (u32, u32, Vec<u8>) {
    let s = fonts.scale;
    let f = |v: f32| v * s;
    let stroke = |t: f32| (t * s).round().max(1.0);
    let a_fac = crate::knobs::MENU_OPACITY.get().clamp(0.80, 1.0) / 0.90;
    let ring = stroke(RING);
    let (bw, bh) = (f(SPEEDO_W).round(), f(SPEEDO_H).round());
    let (w, h) = ((bw + 2.0 * ring) as u32, (bh + 2.0 * ring) as u32);
    let mut c = Canvas::new(w, h);
    let (bx, by) = (ring, ring);
    let one = stroke(1.0);
    let radius = f(T.radius_panel);
    let head = f(SPEEDO_HEAD);
    let head_bot = scale_alpha(T.head_bot, a_fac);
    c.rrect_outline(bx - one, by - one, bw + 2.0 * one, bh + 2.0 * one, radius + one, one, T.ring);
    c.rrect_grad_v(bx, by, bw, bh, radius, scale_alpha(T.ink_top, a_fac), scale_alpha(T.ink_bot, a_fac));
    c.rrect_grad_v(bx, by, bw, head, radius, scale_alpha(T.head_top, a_fac), head_bot);
    c.fill(bx as i32, (by + head - f(12.0)) as i32, (bx + bw) as i32, (by + head) as i32, head_bot);
    let line_y = (by + head - one) as i32;
    for x in 0..bw as i32 {
        let a = 0.85 * (1.0 - x as f32 / (bw - 1.0).max(1.0));
        c.fill(bx as i32 + x, line_y, bx as i32 + x + 1, line_y + stroke(2.0) as i32, fade(T.ecto, a));
    }
    let cap_top = |atlas: &Atlas| atlas.glyph('P').map_or(atlas.ascent, |g| g.top);
    let label_y = (by + (head - f(T.caption_px)) / 2.0) as i32 + cap_top(&fonts.bold) - one as i32;
    c.text(&fonts.bold, (bx + f(16.0)) as i32, label_y, "SPEED", T.mist, true, None, 0);
    let unit = "MPH";
    let uw = fonts.bold.measure(unit);
    c.text(&fonts.bold, (bx + bw - f(16.0)) as i32 - uw, label_y, unit, T.mist, true, None, 0);
    let nw = fonts.display.measure(number);
    let body_mid = by + head + (bh - head) / 2.0;
    let ny = (body_mid - f(T.title_px) / 2.0) as i32 + cap_top(&fonts.display) / 2;
    c.text(&fonts.display, (bx + (bw - nw as f32) / 2.0) as i32, ny, number, T.bone, true, None, 0);
    (w, h, c.px)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::Dots;
    use crate::model::{FooterKind, HintMode, Row};

    fn view() -> View {
        View {
            caption: "Player".into(),
            crumb: None,
            counter: "2 / 16".into(),
            rows: vec![
                Row {
                    label: "Heal".into(),
                    right: Right::Nothing,
                    enabled: true,
                    group_header: false,
                    chip: None,
                    match_ranges: vec![],
                    badge: Default::default(),
                },
                Row {
                    label: "God mode".into(),
                    right: Right::Toggle(true),
                    enabled: true,
                    group_header: false,
                    chip: None,
                    match_ranges: vec![],
                    badge: Default::default(),
                },
                Row {
                    label: "Wanted level".into(),
                    right: Right::Slider {
                        frac: 0.4,
                        ticks: 5,
                        text: "2".into(),
                    },
                    enabled: true,
                    group_header: false,
                    chip: None,
                    match_ranges: vec![],
                    badge: Default::default(),
                },
            ],
            highlight: 1,
            more_above: false,
            more_below: true,
            footer: "Some help that is long enough to be wrapped onto a second line of the box"
                .into(),
            footer_kind: FooterKind::Help,
            footer_warns: false,
            depth: 0,
            page: 0,
            scroll: 0,
            search: None,
            tabs: [
                "Player",
                "Character",
                "Weapons",
                "Vehicles",
                "Boats",
                "Aircraft",
                "Teleport",
                "World",
                "Settings",
            ]
            .into_iter()
            .map(|name| crate::model::TabView {
                name,
                enabled: true,
                badge: Default::default(),
            })
            .collect(),
            tab: 0,
            hint: HintMode::List,
            ready: true,
            footer_progress: None,
            footer_fade: 1.0,
            preview: None,
        }
    }

    fn at(l: &Layers, layer: usize, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * 2 * l.width + layer as u32 * l.width + x) * 4) as usize;
        l.pixels[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn layout_is_the_afterimage_panel() {
        let v = view();
        let one = paint(&v, &Fonts::new(&Dots, 1.0));
        let two = paint(&v, &Fonts::new(&Dots, 2.0));
        assert_eq!((one.width, one.height), (482, 694));
        assert_eq!((two.width, two.height), (964, 1388));
        assert_eq!(one.row_height, 40);
        assert_eq!(one.rows, 3);
        assert_eq!(one.highlight, 1);
        assert!(
            one.rows_top > 140 && one.rows_top < 200,
            "rows_top {}",
            one.rows_top
        );
        assert_eq!(one.pixels.len(), (one.width * 2 * one.height * 4) as usize);
    }

    #[test]
    fn selected_plate_is_ecto_not_purple() {
        let l = paint(&view(), &Fonts::new(&Dots, 1.0));
        // Inside the selected plate, away from text.
        let (x, y) = (200, l.rows_top + l.row_height + 8);
        let dark = at(&l, 0, x, y);
        let plate = at(&l, 1, x, y);
        assert!(dark[3] > 100, "unselected backing {dark:?}");
        // Selected plate is ecto-tinted: green/blue up, little red, alpha visible.
        assert!(
            plate[1] > plate[0] && plate[2] > 40 && plate[3] > 40,
            "selected plate {plate:?}"
        );
        // No purple banner: a pixel in the header is cold (blue-black), not purple.
        let h = at(&l, 0, 10, 10);
        assert!(h[2] >= h[0] || h[3] < 40, "header {h:?}");
    }

    #[test]
    fn the_preview_shows_the_band_on_the_selected_row() {
        let l = paint(&view(), &Fonts::new(&Dots, 1.0));
        let rgb = l.over([20, 20, 20, 255]);
        let g = |x: u32, y: u32| rgb[((y * l.width + x) * 4 + 1) as usize];
        let y_sel = l.band_top() + 8;
        let y_un = l.rows_top + 8;
        assert!(
            g(200, y_sel) > g(200, y_un),
            "selected row should be greener than an unselected one"
        );
    }

    /// v0.5.1: the box sits 12 px under the menu's canvas, 320 px tall inside its ring (`mockups/build_mockups.py`).
    #[test]
    fn the_preview_box_sits_under_the_menu_and_shows_its_picture_or_no_picture() {
        use crate::model::PreviewView;
        use crate::picture::{self, Kind, Picture};
        let _one = picture::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let plain = paint(&view(), &Fonts::new(&Dots, 1.0));
        let mut v = view();
        v.preview = Some(PreviewView {
            kind: Kind::Vehicle,
            caption: "Bravado Banshee".into(),
            key: "banshee".into(),
        });
        let dir = std::env::temp_dir().join(format!("ghst-box-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(picture::FOLDER).join("vehicles")).unwrap();
        let file = dir.join(picture::FOLDER).join("vehicles").join("banshee.png");
        // A file named by GHST_BOX_PICTURE (8 bytes of width and height, then premultiplied RGBA) or solid red.
        let raw = std::env::var_os("GHST_BOX_PICTURE").and_then(|p| std::fs::read(p).ok());
        std::fs::write(&file, raw.as_deref().unwrap_or(b"red")).unwrap();
        fn decode(p: &std::path::Path) -> Option<Picture> {
            let b = std::fs::read(p).ok()?;
            if b == b"red" {
                return Some(Picture { width: 928, height: 432, pixels: [220, 20, 20, 255].repeat(928 * 432) });
            }
            let w = u32::from_le_bytes(b[0..4].try_into().ok()?);
            let h = u32::from_le_bytes(b[4..8].try_into().ok()?);
            Some(Picture { width: w, height: h, pixels: b[8..].to_vec() })
        }
        picture::set_source(&dir, decode);
        let l = paint(&v, &Fonts::new(&Dots, 1.0));
        assert_eq!((l.width, l.height), (plain.width, plain.height + 12 + 320 + 1));
        assert_eq!(plain.height, 694);
        let rgb = l.over([0, 0, 0, 255]);
        let at = |x: u32, y: u32| &rgb[((y * l.width + x) * 4) as usize..][..3];
        assert_eq!(at(240, 700), [0, 0, 0], "the gap is clear");
        // The well is 464 x 216 from (9, 706 + 52): its centre is the picture.
        let mid = at(241, 706 + 52 + 108);
        if std::env::var_os("GHST_BOX_PICTURE").is_none() {
            assert!(mid[0] > 200 && mid[1] < 40, "{mid:?}");
        }
        if let Some(out) = std::env::var_os("GHST_BOX_PNG") {
            write_png(std::path::Path::new(&out), l.width, l.height, &rgb).unwrap();
        }
        // A missing picture: the well is the dark "No picture" plate, not red.
        v.preview.as_mut().unwrap().key = "missing".into();
        let l = paint(&v, &Fonts::new(&Dots, 1.0));
        let rgb = l.over([0, 0, 0, 255]);
        let p = &rgb[((((706 + 60) * l.width) + 30) * 4) as usize..][..3];
        assert!(p[0] < 60, "{p:?}");
        if let Some(out) = std::env::var_os("GHST_BOX_PNG_MISSING") {
            write_png(std::path::Path::new(&out), l.width, l.height, &rgb).unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_speedometer_is_a_small_panel_in_the_menus_look() {
        let fonts = Fonts::new(&Dots, 1.0);
        let (w, h, px) = paint_speedo(&fonts, "88");
        assert_eq!((w, h), (SPEEDO_W as u32 + 2, SPEEDO_H as u32 + 2));
        assert_eq!(px.len(), (w * h * 4) as usize);
        // The corner outside the rounded ring is clear; the middle of the body is inked.
        assert_eq!(px[3], 0);
        let mid = ((h / 2 * w + 8) * 4) as usize;
        assert!(px[mid + 3] > 100, "{:?}", &px[mid..mid + 4]);
        if let Some(out) = std::env::var_os("GHST_SPEEDO_PNG") {
            let mut rgb = Vec::with_capacity(px.len());
            for p in px.chunks(4) {
                let a = u32::from(p[3]);
                for (c, under) in p[..3].iter().zip([40u32, 52, 60]) {
                    rgb.push((u32::from(*c) + under * (255 - a) / 255).min(255) as u8);
                }
                rgb.push(255);
            }
            write_png(std::path::Path::new(&out), w, h, &rgb).unwrap();
        }
        let (w2, _, _) = paint_speedo(&Fonts::new(&Dots, 2.0), "88");
        assert_eq!(w2, (SPEEDO_W * 2.0) as u32 + 4);
    }

    fn chip_row(label: &str, chip: &str, badge: crate::model::Badge) -> Row {
        Row {
            label: label.into(),
            right: Right::Nothing,
            enabled: true,
            group_header: false,
            chip: Some(chip.into()),
            match_ranges: vec![],
            badge,
        }
    }

    /// v0.5.11: a chip is right-aligned before the row's right-side control, stays inside the panel,
    /// and never runs into the label or its stars, however long the chip and the label are.
    #[test]
    fn a_long_chip_stays_right_aligned_inside_the_panel_and_clear_of_the_label() {
        use crate::model::Badge;
        let (ox, pw) = (1.0, 480.0);
        let stars = Badge::NEW.with(Badge::TEST);
        for scale in [1.0, 2.0] {
            let fonts = Fonts::new(&Dots, scale);
            let f = |v: f32| v * scale;
            for (label, chip) in [
                ("Driver Mod status", "Driver Mod not installed, ViceHook not found"),
                ("Manual / automatic", "Driver Mod not installed"),
                ("Drivetrain Layout", "set in Driver Mod's own menu"),
                (
                    "A very long row label that goes on and on across the row",
                    "and a very long chip text that goes on too",
                ),
                ("Yourself", "Current"),
            ] {
                let r = chip_row(label, chip, stars);
                let (right, room) = chip_place(&fonts, &r, f(ox), f(pw), scale);
                let text = fit_chip(&fonts, chip, room, scale);
                // Right-aligned before the run triangle's 16 px and the 8 px gap.
                assert_eq!(right, f(ox) + f(pw) - f(28.0) - f(16.0) - f(8.0), "{chip}");
                assert!(right <= f(ox) + f(pw), "{chip}: pill ends outside the panel");
                if text.is_empty() {
                    continue;
                }
                let w = fonts.bold.measure(&text) as f32 + f(28.0);
                let left = right - w;
                let label_end = f(ox) + f(28.0) + fonts.body.measure(label) as f32;
                let stars_end = label_end + stars_width(stars, scale);
                assert!(
                    left >= f(ox),
                    "{chip}: pill starts at {left}, outside the panel"
                );
                assert!(
                    left >= stars_end,
                    "{label} / {chip}: pill left {left} overlaps the label and stars ending at {stars_end}"
                );
            }
            // The short Driver Mod chips are drawn whole when they fit (the dot font is wider than
            // Segoe UI, so at scale 1 a shortened chip is allowed, but never an overlapping one).
            for chip in ["Not installed", "Not loaded", "Detected", "Set in its menu"] {
                let r = chip_row("Manual / automatic", chip, stars);
                let (right, room) = chip_place(&fonts, &r, f(ox), f(pw), scale);
                let text = fit_chip(&fonts, chip, room, scale);
                assert!(!text.is_empty(), "{chip} vanished");
                if text != chip {
                    assert!(text.ends_with("..."), "{chip} became {text}");
                }
                let left = right - (fonts.bold.measure(&text) as f32 + f(28.0));
                let stars_end = f(ox)
                    + f(28.0)
                    + fonts.body.measure("Manual / automatic") as f32
                    + stars_width(stars, scale);
                assert!(left >= stars_end, "{chip}: {left} < {stars_end}");
            }
            // A short chip that fits is not shortened.
            let r = chip_row("Yourself", "Current", stars);
            let (_, room) = chip_place(&fonts, &r, f(ox), f(pw), scale);
            assert_eq!(fit_chip(&fonts, "Current", room, scale), "Current");
        }
    }

    /// v0.5.11: the Driver Mod page as drawn, for a look at the chips (GHST_DRIVERMOD_PNG=<file>).
    #[test]
    fn the_driver_mod_page_chips_sit_at_the_right_of_their_rows() {
        use crate::model::Badge;
        let stars = Badge::NEW.with(Badge::TEST);
        let mut v = view();
        v.caption = "Driver Mod".into();
        v.crumb = Some("Vehicles".into());
        v.counter = "7 / 32".into();
        let header = |label: &str| Row {
            label: label.into(),
            right: Right::Nothing,
            enabled: true,
            group_header: true,
            chip: None,
            match_ranges: vec![],
            badge: stars,
        };
        let plain = |label: &str| Row {
            chip: None,
            ..chip_row(label, "", stars)
        };
        v.rows = vec![
            chip_row("Driver Mod status", "Not installed", stars),
            plain("Open Driver Mod menu"),
            plain("Get Driver Mod"),
            header("Manual gearbox"),
            chip_row("Manual / automatic", "Not installed", stars),
            chip_row("Clutch kick", "Not installed", stars),
            chip_row("Manual shifts", "Not installed", stars),
            chip_row("Clutch key", "Not installed", stars),
            header("Drivetrain swap"),
            chip_row("Drivetrain Layout", "Not installed", stars),
        ];
        v.highlight = 6;
        let l = paint(&v, &Fonts::new(&Dots, 1.0));
        if let Some(out) = std::env::var_os("GHST_DRIVERMOD_PNG") {
            let rgb = l.over([20, 20, 30, 255]);
            write_png(std::path::Path::new(&out), l.width, l.height, &rgb).unwrap();
        }
    }

    #[test]
    fn help_wraps_into_lines() {
        let f = Fonts::new(&Dots, 1.0);
        let lines = wrap(&f.help, &view().footer, 400);
        assert!(lines.len() >= 2);
        assert!(lines.iter().all(|l| f.help.measure(l) <= 400));
    }
}
