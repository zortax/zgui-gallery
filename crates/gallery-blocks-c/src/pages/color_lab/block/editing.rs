use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::channel::Channel;
use super::color::{Hsv, Oklch, Rgb};
use super::lab::Lab;
use super::paint::{Format, Paint};

/// Changing the colour: one channel at a time in any model, or all of it at once.
impl Lab {
    /// Sets one channel, given in its display units.
    pub fn set_channel(self, channel: Channel, value: f64) {
        let value = value.clamp(0.0, channel.max());
        let Paint { hsv, .. } = self.paint.get_untracked();
        let rgb = hsv.to_rgb();
        let ok = self
            .intent
            .get_untracked()
            .unwrap_or_else(|| self.ok_untracked());
        match channel {
            Channel::Hue => self.set_hsv(Hsv { h: value, ..hsv }),
            Channel::Saturation => self.set_hsv(Hsv {
                s: value / 100.0,
                ..hsv
            }),
            Channel::Value => self.set_hsv(Hsv {
                v: value / 100.0,
                ..hsv
            }),
            Channel::Red => self.set_rgb(Rgb {
                r: value / 255.0,
                ..rgb
            }),
            Channel::Green => self.set_rgb(Rgb {
                g: value / 255.0,
                ..rgb
            }),
            Channel::Blue => self.set_rgb(Rgb {
                b: value / 255.0,
                ..rgb
            }),
            Channel::Lightness => self.set_oklch(Oklch {
                l: value / 100.0,
                ..ok
            }),
            Channel::Chroma => self.set_oklch(Oklch { c: value, ..ok }),
            Channel::OkHue => self.set_oklch(Oklch { h: value, ..ok }),
            Channel::Alpha => self.paint.set(Paint {
                hsv,
                alpha: value / 100.0,
            }),
        }
    }

    pub fn set_hsv(self, hsv: Hsv) {
        self.intent.set(None);
        self.remember_hue(hsv.to_rgb());
        self.paint.update(|p| p.hsv = hsv);
    }

    pub fn set_rgb(self, rgb: Rgb) {
        self.intent.set(None);
        self.remember_hue(rgb);
        self.paint.update(|p| p.hsv = Hsv::from_rgb(rgb, p.hsv));
    }

    fn set_oklch(self, ok: Oklch) {
        self.grey_hue.set(ok.h);
        self.intent.set(Some(ok));
        self.paint
            .update(|p| p.hsv = Hsv::from_rgb(ok.to_rgb(), p.hsv));
    }

    /// Replaces the whole colour, for a swatch, a hex code or a step of the scale.
    pub fn set_paint(self, paint: Paint) {
        self.intent.set(None);
        self.remember_hue(paint.rgb());
        self.paint.set(paint);
    }

    fn remember_hue(self, rgb: Rgb) {
        let ok = rgb.to_oklch();
        if ok.c >= 0.002 {
            self.grey_hue.set(ok.h);
        }
    }

    /// Replaces the colour and records it, as one step of the history.
    pub fn pick(self, paint: Paint) {
        self.set_paint(paint);
        self.commit();
    }

    /// Writes `paint` to the clipboard in `format` and says so.
    pub fn copy(self, paint: Paint, format: Format) {
        let text = paint.format(format);
        if let Some(clipboard) = self.clipboard.get_value() {
            clipboard.set_text(ClipboardKind::Standard, text.clone());
        }
        if let Some(toasts) = self.toasts {
            toasts.push(
                Toast::new(format!("Copied {text}"))
                    .description(format!("{} is on the clipboard.", format.label()))
                    .kind(ToastKind::Success),
            );
        }
    }

    /// Swaps the colour being edited with the contrast background.
    pub fn swap_contrast(self) {
        let current = self.paint.get_untracked();
        let background = self.background.get_untracked();
        self.background.set(Paint {
            alpha: 1.0,
            ..current
        });
        self.pick(background);
    }
}
