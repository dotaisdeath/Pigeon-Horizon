pub type Point = [f64; 3];
// At 20 Hz the song has two 9.8 second verses. The first repeats a gesture
// on the final line, the second closes with the raised finger and release.
pub const VERSE: i32 = 196;
pub const DURATION: i32 = VERSE * 2;
pub const FRAMES: i32 = 178;
pub fn pose_frame(tick: i32) -> i32 {
    let beat = tick % VERSE;
    if tick < VERSE && beat >= 149 {
        beat - 47
    } else if beat >= FRAMES {
        2 * (FRAMES - 1) - beat
    } else {
        beat
    }
}
pub const RING: &str = "pigeon_horizon.friend.";
pub const REST: &str = "pigeon_horizon.roost";
pub const FOOD: [&str; 6] = [
    "wheat_seeds",
    "pumpkin_seeds",
    "melon_seeds",
    "beetroot_seeds",
    "torchflower_seeds",
    "pitcher_pod",
];

pub fn seed(id: &str) -> bool {
    FOOD.contains(&id.strip_prefix("minecraft:").unwrap_or(id))
}

pub fn friend(tags: &[String]) -> Option<u128> {
    tags.iter()
        .find_map(|s| u128::from_str_radix(s.strip_prefix(RING)?, 16).ok())
}

pub fn dist(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2]).hypot(a[1] - b[1])
}

// A tracking client can join a concert halfway through. The level clock is
// shared across clients, whereas entity age starts over when tracking begins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Visual {
    pub roost: bool,
    pub started: Option<i64>,
}

impl Visual {
    pub fn frame(self, now: i64) -> Option<i32> {
        let elapsed = now.saturating_sub(self.started?).max(0);
        (elapsed < DURATION as i64).then_some(elapsed as i32)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub frame: Option<i32>,
    pub roost: bool,
    pub chase: bool,
    pub next_rest: i32,
    pub age: i32,
    pub target: Option<Point>,
    pub published: Option<Visual>,
}

impl State {
    pub fn visual(&self, now: i64) -> Visual {
        Visual {
            roost: self.roost,
            started: self.frame.map(|n| {
                self.published
                    .and_then(|v| v.started)
                    .unwrap_or_else(|| now.saturating_sub(n as i64))
            }),
        }
    }
    pub fn sing(&mut self, age: i32) -> bool {
        if self.frame.is_some() {
            return false;
        }
        self.frame = Some(0);
        self.age = age;
        self.target = None;
        self.next_rest = age + DURATION + 45;
        true
    }
    pub fn advance(&mut self, age: i32, owner_distance: Option<f64>) {
        if let Some(t) = self.frame {
            let frame = t + (age - self.age).max(0);
            self.frame = (frame < DURATION).then_some(frame);
        }
        self.age = age;
        self.chase = owner_distance.is_some_and(|d| d > if self.chase { 2.15 } else { 5.0 });
        if self.chase && self.frame.is_none() {
            self.roost = false;
            self.next_rest = age + 60;
        }
    }
}

// Closest reachable fence with headroom. Keep the search local and avoid chunk loads.
pub fn roost(p: Point, mut valid: impl FnMut([i32; 3]) -> bool) -> Option<Point> {
    let [x, y, z] = p.map(|n| n.floor() as i32);
    let mut best = None;
    let mut radius = 4.75;
    for dx in -4..=4 {
        for dz in -4..=4 {
            for dy in -2..=1 {
                let b = [x + dx, y + dy, z + dz];
                let pos = [b[0] as f64 + 0.5, b[1] as f64 + 1.5, b[2] as f64 + 0.5];
                let d = dist(p, pos);
                if d < radius && valid(b) {
                    best = Some(pos);
                    radius = d;
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solo() {
        let mut s = State::default();
        assert!(s.sing(50));
        for n in 0..DURATION {
            s.advance(50 + n, None);
            assert_eq!(s.frame, Some(n));
            assert!(!s.sing(50 + n));
        }
        s.advance(50 + DURATION, None);
        assert!(s.sing(50 + DURATION));
    }
    #[test]
    fn both_verses_use_the_same_sheets() {
        let mut used = [false; FRAMES as usize];
        for tick in 0..DURATION {
            used[pose_frame(tick) as usize] = true;
        }
        assert!(used.into_iter().all(|seen| seen));
        assert_eq!(pose_frame(VERSE), 0);
        assert_eq!(pose_frame(VERSE + 177), 177);
        assert_eq!(pose_frame(DURATION - 1), 159);
    }
    #[test]
    fn late_join_and_replay() {
        let mut s = State {
            roost: true,
            ..State::default()
        };
        assert!(s.sing(114));
        s.advance(115, None);
        let pose = s.visual(2101);
        s.published = Some(pose);
        assert!(pose.roost);
        assert_eq!(pose.frame(2099), Some(0));
        assert_eq!(pose.frame(2200), Some(100));
        s.advance(290, None);
        assert_eq!(s.visual(2276), pose);
        assert_eq!(pose.frame(2277), Some(177));
        assert_eq!(pose.frame(2296), Some(VERSE));
        let finish = 2100 + DURATION as i64;
        assert_eq!(pose.frame(finish - 1), Some(DURATION - 1));
        assert_eq!(pose.frame(finish), None);
        s.advance(114 + DURATION, None);
        s.published = Some(s.visual(finish));
        assert!(s.sing(115 + DURATION));
        assert_eq!(s.visual(finish + 1).frame(finish + 3), Some(2));
    }
    #[test]
    fn follow_after_concert() {
        let mut s = State {
            roost: true,
            ..Default::default()
        };
        s.sing(4);
        s.advance(10, Some(7.0));
        assert!(s.roost);
        s.advance(4 + DURATION, Some(7.0));
        assert!(!s.roost && s.chase);
        s.advance(6 + DURATION, Some(3.0));
        assert!(s.chase);
        s.advance(8 + DURATION, Some(2.0));
        assert!(!s.chase);
    }
    #[test]
    fn fence_choice() {
        assert_eq!(
            roost([0., 1., 0.], |p| [[3, 0, 0], [1, 1, 1]].contains(&p)),
            Some([1.5, 2.5, 1.5])
        );
        assert_eq!(roost([0., 1., 0.], |p| p == [6, 1, 0]), None);
    }
    #[test]
    fn identity() {
        assert_eq!(friend(&[format!("{RING}abc")]), Some(0xabc));
        assert!(seed("minecraft:wheat_seeds") && !seed("other:wheat_seeds"));
    }
}
