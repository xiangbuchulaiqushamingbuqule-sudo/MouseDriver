use super::{bezier, Panel};
use mouse_driver::glass::{mix, Surface};

// Keep only the empty track. A pulse or level update can then reuse the
// rendered glass and text without accumulating highlights on prior frames.
#[derive(Default)]
pub struct BatteryBar {
    track: Vec<u32>,
    left: usize,
    target: Option<u8>,
    from: f32,
    started: f32,
    fill: f32,
    charging_since: Option<f32>,
    pulse: f32,
    shine: f32,
    next: f32,
}

impl BatteryBar {
    pub fn tick(&mut self, p: &Panel, now: f32) -> bool {
        let level = p.battery_level();
        if self.target != level {
            self.from = self.fill;
            self.started = now;
            self.target = level;
            self.next = now;
        }
        let Some(percent) = level else {
            self.fill = 0.;
            self.charging_since = None;
            self.track.clear();
            return false;
        };
        if percent == 0 && self.fill == 0. {
            return false;
        }
        if now < self.next && self.charging_since.is_some() == p.s.charging {
            return false;
        }
        self.next = now + 1. / 30.;
        let previous = (self.fill, self.pulse, self.shine);
        let t = bezier((now - self.started) / 0.95, 0.22, 1., 0.36, 1.);
        self.fill = self.from + (percent as f32 - self.from) * t;
        self.pulse = if p.s.charging {
            let phase = (now - *self.charging_since.get_or_insert(now)) % 1.8 / 0.9;
            0.35 * bezier(1. - (phase - 1.).abs(), 0.42, 0., 0.58, 1.)
        } else {
            self.charging_since = None;
            0.
        };
        let sweep = bezier(now % 3.2 / 1.76, 0.5, 0., 0.5, 1.);
        let center = -0.7 + 4.4 * sweep;
        self.shine = if (-0.5..1.5).contains(&center) {
            center
        } else {
            -0.5
        };
        // Tooltips may cover the strip. A full draw already places them last.
        previous != (self.fill, self.pulse, self.shine)
            && p.tip_time.is_none_or(|v| v <= 0.)
            && !self.track.is_empty()
    }

    pub(super) fn capture(&mut self, buf: &mut Surface, left: i32, width: i32, level: u8) {
        self.left = left as usize;
        self.track.clear();
        let stride = buf.w as usize;
        let data = buf.pixels();
        for y in 46..57 {
            let at = y * stride + self.left;
            self.track.extend_from_slice(&data[at..at + width as usize]);
        }
        if self.target != Some(level) {
            self.target = Some(level);
            self.fill = level as f32;
            self.from = self.fill;
            self.shine = -0.5;
        }
        self.paint(buf);
    }

    pub fn paint(&self, buf: &mut Surface) {
        let Some(level) = self.target else { return };
        let warm = mix(
            0xdc7883,
            0xdfab68,
            (level.saturating_sub(10) as u32 * 256 / 20).min(256),
        );
        let end = mix(
            warm,
            0xc3ccd8,
            (level.saturating_sub(30) as u32 * 256 / 35).min(256),
        );
        let start = mix(end, 0x202631, 72);
        let width = self.track.len() / 11;
        let filled = (width as f32 * self.fill * 0.01).round() as usize;
        let radius = (filled as f32 / 2.).min(5.5);
        let stride = buf.w as usize;
        let data = buf.pixels();
        for x in 0..width {
            let color = mix(start, end, (x * 256 / filled.max(1)).min(256) as u32);
            let glow =
                (1. - 2. * ((x as f32 + 0.5) / width as f32 - self.shine).abs()).max(0.) * 0.176;
            let channel = |shift: u32| {
                let value = (((color >> shift) & 255) as f32 * (1. + self.pulse)).min(255.);
                (value + glow * value.min(255. - value)).round() as u32
            };
            let lit = channel(16) << 16 | channel(8) << 8 | channel(0);
            let dx =
                ((x as f32 + 0.5 - filled as f32 / 2.).abs() - filled as f32 / 2. + radius).max(0.);
            for y in 0..11 {
                let track = self.track[y * width + x];
                let dy = ((y as f32 - 5.).abs() - 5.5 + radius).max(0.);
                let alpha =
                    ((radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.) * 256.) as u32;
                data[(46 + y) * stride + self.left + x] = 0xff000000 | mix(track, lit, alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use windows_sys::Win32::Foundation::RECT;

    #[test]
    fn pulse_repaints_only_the_track_and_never_accumulates() {
        let (tx, _) = mpsc::channel();
        let mut p = Panel::new(
            tx,
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
        );
        p.s.pid = 193;
        p.s.battery = Some(83);
        p.s.charging = true;
        let mut bar = BatteryBar::default();
        let mut buf = Surface::new(344, 91).unwrap();
        buf.pixels().fill(0xff16181f);
        bar.tick(&p, 0.);
        bar.capture(&mut buf, 84, 229, 83);
        assert!(bar.tick(&p, 0.25));
        assert!(bar.fill > 0. && bar.fill < 83.);
        bar.paint(&mut buf);
        let before = buf.pixels().to_vec();
        assert!(bar.tick(&p, 1.));
        assert_eq!(bar.fill, 83.);
        bar.paint(&mut buf);
        let after = buf.pixels().to_vec();
        assert!(before != after);
        for (i, (&a, &b)) in before.iter().zip(&after).enumerate() {
            if a != b {
                assert!((46..57).contains(&(i / 344)) && (84..313).contains(&(i % 344)));
                assert_eq!(b >> 24, 255);
            }
        }
        bar.paint(&mut buf);
        assert!(after == buf.pixels());
        p.s.charging = false;
        bar.tick(&p, 2.);
        assert!(!bar.tick(&p, 2.5));
        p.s.battery = None;
        assert!(!bar.tick(&p, 3.));
        assert!(bar.track.is_empty());
    }
}
