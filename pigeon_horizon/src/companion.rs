use super::*;

pub struct Companion;
#[mod_api::horizon_part]
impl EntityPart for Companion {
    fn register_goals(&self, g: &mut GoalRegistrar<'_>) {
        g.add_goal(0, Stroll::default());
        g.add_target_goal(0, Peaceful);
    }
}

// Suppress the ground template's prey selector.
struct Peaceful;
impl Goal for Peaceful {
    fn flags(&self) -> GoalFlags {
        GoalFlags::TARGET
    }
    fn can_use(&mut self, _: &mut GoalContext<'_>) -> bool {
        true
    }
}

#[derive(Default)]
struct Stroll {
    next: i32,
    tracking: bool,
}
impl Goal for Stroll {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }
    fn can_use(&mut self, _: &mut GoalContext<'_>) -> bool {
        true
    }
    fn requires_update_every_tick(&self) -> bool {
        true
    }
    fn tick(&mut self, c: &mut GoalContext<'_>) {
        let bird = c.mob().entity();
        let Some(s) = active().get(&bird.id()).copied() else {
            return;
        };
        if s.frame.is_some() || s.roost {
            c.stop_navigation();
            self.tracking = false;
            self.next = s.age + 35;
            return;
        }
        if let Some([x, y, z]) = s.target {
            c.look_at([x, y + 1.35, z]);
            if !self.tracking || s.age % 6 == 0 {
                c.move_to([x, y, z], 1.2);
            }
            self.tracking = true;
            self.next = s.age + 65;
        } else if self.tracking {
            c.stop_navigation();
            self.tracking = false;
        } else if s.age >= self.next {
            let Some([x, y, z]) = bird.position(c.host()) else {
                return;
            };
            let dx = c.random().next_int_bound(7).unwrap_or(3) as f64 - 3.;
            let dz = c.random().next_int_bound(7).unwrap_or(3) as f64 - 3.;
            c.look_at([x + dx, y + 0.55, z + dz]);
            c.move_to([x + dx, y, z + dz], 0.68);
            self.next = s.age + 55 + c.random().next_int_bound(100).unwrap_or(30);
        }
    }
}

fn fence(h: &dyn Host, l: LevelRef, pos: [i32; 3]) -> bool {
    l.block(h, pos)
        .is_some_and(|k| h.block_in_tag(k, "minecraft:fences") == Some(true))
}
fn free(h: &dyn Host, l: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    (0..2).all(|dy| {
        l.block(h, [x, y + dy, z])
            .is_some_and(|k| k.id(h) == "minecraft:air")
    })
}
fn open_post(h: &dyn Host, l: LevelRef, q: [i32; 3], home: Option<Point>) -> bool {
    if !fence(h, l, q) || !free(h, l, [q[0], q[1] + 1, q[2]]) {
        return false;
    }
    let [x, y, z] = q.map(|n| n as f64);
    if home.is_some_and(|p| dist(p, [x + 0.5, y + 1.5, z + 0.5]) > 5.) {
        return false;
    }
    l.entities_in(
        h,
        [x + 0.15, y + 1.1, z + 0.15],
        [x + 0.85, y + 2.25, z + 0.85],
    )
    .is_some_and(|v| v.into_iter().all(|other| h.living(other).is_none()))
}

fn lure(h: &dyn Host, l: LevelRef, p: Point) -> Option<Point> {
    l.online_players(h)?
        .into_iter()
        .filter_map(|v| {
            let dest = v.entity().position(h)?;
            let d = dist(p, dest);
            if d > 9. || d < 2.1 || v.is_spectator(h) == Some(true) {
                return None;
            }
            let player = h.living(v.entity())?;
            Hand::BOTH
                .into_iter()
                .any(|hand| {
                    player
                        .hand_item(h, hand)
                        .is_some_and(|s| seed(&s.item().id(h)))
                })
                .then_some((d, dest))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, dest)| dest)
}

fn catch_up(h: &mut dyn ServerHost, l: LevelRef, b: EntityRef, dest: Point) {
    let [x, y, z] = dest.map(|n| n.floor() as i32);
    for (dx, dz) in [(2, 1), (-2, -1), (1, -2), (-1, 2)] {
        let q = [x + dx, y, z + dz];
        if free(h, l, q)
            && h.block_collision([q[0], y - 1, q[2]])
                .iter()
                .any(|a| a[4] == 1.)
        {
            b.teleport_to(h, [q[0] as f64 + 0.5, y as f64, q[2] as f64 + 0.5], None);
            return;
        }
    }
}

pub fn step(h: &mut dyn ServerHost, l: LevelRef, b: EntityRef) {
    let (Some(now), Some(pos)) = (b.tick_count(h), b.position(h)) else {
        return;
    };
    let Some(mut s) = active().get(&b.id()).copied() else {
        return;
    };
    if s.age == now {
        return;
    }
    let tags = b.tags(h).unwrap_or_default();
    let master = friend(&tags);
    let home = master
        .and_then(|id| h.player(id))
        .filter(|p| p.level(h) == Some(l))
        .and_then(|p| p.entity().position(h));
    let before = tags.iter().any(|t| t == REST);
    let [x, y, z] = pos.map(|n| n.floor() as i32);
    s.roost = before && fence(h, l, [x, y - 1, z]);
    s.advance(now, home.map(|p| dist(pos, p)));
    if s.frame.is_none() {
        if master.is_none() {
            if now % 6 == 0 {
                s.target = lure(h, l, pos);
            }
        } else {
            s.target = home.filter(|_| s.chase);
            if let Some(dest) = s.target {
                if dist(dest, pos) > 13. && now % 10 == 0 {
                    catch_up(h, l, b, dest);
                }
            }
        }
        if s.target.is_none() && !s.roost && now >= s.next_rest && b.on_ground(h) == Some(true) {
            s.next_rest = now + 80 + (b.id() % 30) as i32;
            if let Some(dest) = roost(pos, |q| open_post(h, l, q, home)) {
                if b.teleport_to(h, dest, None) {
                    b.set_velocity(h, [0.; 3]);
                    s.roost = true;
                }
            }
        }
    }
    if before != s.roost {
        if s.roost {
            b.add_tag(h, REST);
        } else {
            b.remove_tag(h, REST);
        }
    }
    if let Some(time) = l.game_time(h) {
        sync::publish(h, b.id(), &mut s, time);
    }
    active().insert(b.id(), s);
}
