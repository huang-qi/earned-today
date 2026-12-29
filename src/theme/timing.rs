//! Map the animation clock to a frame and the next idle wake time.
use crate::{gfx::rect, pack};

impl pack::Clip {
    pub(super) fn duration(self) -> f64 {
        f64::from(self.count) / f64::from(self.fps)
    }

    pub(super) fn idle_wait(self, t: f64, next_read: f64) -> f64 {
        // Wake on the next distinct pose or salary sample, whichever comes first.
        let fps = f64::from(self.fps);
        let wait = if self.count == 1 {
            next_read - t
        } else if fps >= 20. {
            0.05
        } else {
            (1. - (t * fps).fract()) / fps
        };
        wait.min(next_read - t).max(0.001)
    }
}

impl pack::Manifest {
    pub(super) fn animation(
        &self,
        t: f32,
        age: f32,
        active: bool,
        show_bonus: bool,
    ) -> crate::gfx::Rect {
        let c = &self.clips;
        let tail = age - c.earn.duration() as f32;
        let (clip, time) = if tail < 0. {
            (c.earn, age)
        } else if let Some(extra) = c
            .bonus
            .filter(|clip| show_bonus && tail < clip.duration() as f32)
        {
            (extra, tail)
        } else if active {
            (c.idle, t)
        } else {
            (c.rest, t)
        };
        let index = clip.start + (time * clip.fps as f32) as u32 % clip.count;
        let w = (148 * self.sheet.scale) as f32;
        let h = (76 * self.sheet.scale) as f32;
        rect(
            (index % self.sheet.columns) as f32 * w,
            (index / self.sheet.columns) as f32 * h,
            w,
            h,
        )
    }
}

#[cfg(test)]
mod custom_frames {
    #[test]
    fn idle_wakes_for_salary_or_pose_and_respects_the_frame_limit() {
        let mut clip = crate::pack::Clip {
            start: 0,
            count: 5,
            fps: 3,
        };
        assert_eq!(clip.idle_wait(0., 0.249), 0.249);
        assert!((clip.idle_wait(0.25, 0.499) - 1. / 12.).abs() < 1e-8);
        clip.fps = 30;
        assert_eq!(clip.idle_wait(0., 0.249), 0.05);
        clip.count = 1;
        assert_eq!(clip.idle_wait(0.25, 0.5), 0.25);
    }
    #[test]
    fn optional_tail_only_runs_after_earn_and_can_play_on_a_break() {
        let mut m =
            crate::pack::parse_manifest(include_bytes!("../../examples/rabbit/manifest.json"))
                .unwrap();
        m.clips.bonus = Some(crate::pack::Clip {
            start: 28,
            count: 4,
            fps: 4,
        });
        let cell = |age, active, carry| {
            let r = m.animation(0., age, active, carry);
            (r.y / r.h) as u32 * m.sheet.columns + (r.x / r.w) as u32
        };
        let end = m.clips.earn.duration() as f32;
        let tail = m.clips.bonus.unwrap();
        assert_eq!(cell(end - 0.01, true, true), cell(end - 0.01, true, false));
        assert_eq!(cell(end, true, false), m.clips.idle.start);
        assert_eq!(cell(end, false, true), tail.start);
        assert_eq!(
            cell(end + tail.duration() as f32 - 0.01, true, true),
            tail.start + tail.count - 1
        );
        assert_eq!(
            cell(end + tail.duration() as f32, false, true),
            m.clips.rest.start
        );
    }
    #[test]
    fn sheet_coordinates_and_drop_cue() {
        let p = crate::pack::parse(include_bytes!("../../examples/rabbit-v1.zip")).unwrap();
        let m = p.manifest;
        let hit = m.animation(
            0.,
            m.drop.frame as f32 / m.clips.earn.fps as f32,
            true,
            false,
        );
        assert_eq!((hit.x, hit.y, hit.w, hit.h), (592., 76., 148., 76.));
        let idle = m.animation(0., f32::INFINITY, true, true);
        let rest = m.animation(0., f32::INFINITY, false, true);
        assert_eq!((idle.x, idle.y), (0., 0.));
        assert_eq!((rest.x, rest.y), (592., 152.));
    }
}
