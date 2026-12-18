mod appearance;
mod companion;
mod flock;
mod sync;
use flock::*;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

const SPECIES: &str = "pigeon_horizon:pigeon";
// Only the authoritative server runs movement and accepts food.
static ACTIVE: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());
fn active() -> std::sync::MutexGuard<'static, BTreeMap<u32, State>> {
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
struct PigeonHorizon {
    heart: OnceLock<ParticleKey>,
    egg: OnceLock<ItemKey>,
    kind: OnceLock<EntityTypeKey>,
}

// Resolve the actual hand again on the server, including off-hand clicks.
fn pay(h: &mut dyn ServerHost, p: PlayerRef, hand: Hand, key: ItemKey) -> bool {
    if p.is_creative(h) == Some(true) {
        return true;
    }
    let Some(player) = h.living(p.entity()) else {
        return false;
    };
    let Some(held) = player.hand_item(h, hand).filter(|s| s.item() == key) else {
        return false;
    };
    matches!(player.set_hand_item(h, hand, held.shrink(1)), Ok(true))
}

struct Spawn;
#[mod_api::horizon_part]
impl ItemPart for Spawn {
    fn use_on(&self, side: HostSide, e: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(h) = side {
            let p = h.player(e.player)?;
            let l = p.level(h)?;
            let [x, y, z] = std::array::from_fn(|i| e.pos[i] + e.face[i]);
            let feet = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
            let bird = l.spawn_mob(h, SPECIES, feet, SpawnReason::SpawnItemUse)?;
            if !pay(h, p, e.hand, e.stack.item()) {
                bird.discard(h);
                return Some(InteractionResult::Fail);
            }
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_mod]
impl Hooks for PigeonHorizon {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let egg = r.item_key("pigeon_horizon:pigeon_spawn_egg");
        let _ = self.egg.set(egg);
        let _ = self.kind.set(r.entity_type_key(SPECIES));
        let _ = self.heart.set(r.particle_key("minecraft:heart"));
        r.item_part(egg, Spawn);
        r.entity_part(SPECIES, companion::Companion);
        r.declare_spawn_placement(
            "pigeon",
            SpawnPlacementRule {
                placement: SpawnPlacementType::OnGround,
                heightmap: Heightmap::MotionBlockingNoLeaves,
                spawnable_on: Some("minecraft:animals_spawnable_on".into()),
                light: SpawnLight::Bright,
                biome_tag: None,
            },
        )
        .expect("Pigeon (Horizon) ground placement");
    }
    fn build_creative_mode_tab_contents(
        &self,
        _: &mut dyn ClientHost,
        e: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if e.tab == "minecraft:spawn_eggs" {
            if let Some(&key) = self.egg.get() {
                e.items.push(ItemStack::of(key));
            }
        }
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        e.renderers
            .register(SPECIES.into(), Arc::new(appearance::Pigeon));
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        sync::receive(h);
    }
    fn render_living_pre(&self, h: &dyn ClientHost, e: &mut RenderLivingPreEvent<'_>) -> Flow {
        if e.entity.kind == SPECIES {
            if let Some(cam) = h.camera() {
                appearance::view(cam.yaw);
            }
        }
        Flow::Continue
    }
    fn entity_interact(
        &self,
        side: HostSide,
        e: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if e.kind != SPECIES {
            return None;
        }
        let key = e.stack?.item();
        let item = match &side {
            HostSide::Client(h) => key.id(*h),
            HostSide::Server(h) => key.id(*h),
        };
        if matches!(item.as_str(), "minecraft:cod" | "minecraft:salmon") {
            return Some(InteractionResult::Fail);
        }
        if !seed(&item) {
            return None;
        }
        if let HostSide::Server(h) = side {
            let bird = h.entity(e.entity as u32)?;
            let level = bird.level(h)?;
            let p = h.players().acting_player().or_else(|| {
                let v = level.online_players(h)?;
                (v.len() == 1).then(|| v[0])
            })?;
            let age = bird.tick_count(h)?;
            let tags = bird.tags(h)?;
            let id = bird.id();
            if active().get(&id).is_some_and(|s| s.frame.is_some()) {
                return Some(InteractionResult::Consume);
            }
            if !pay(h, p, e.hand, key) {
                return Some(InteractionResult::Fail);
            }
            if friend(&tags).is_none() && bird.add_tag(h, &format!("{RING}{:032x}", p.uuid())) {
                if let (Some(&heart), Some([x, y, z])) = (self.heart.get(), bird.position(h)) {
                    level.send_particles(
                        h,
                        &ParticleOptions::simple(heart),
                        None,
                        [x, y + 1.04, z],
                        [0.2, 0.12, 0.2],
                        0.01,
                        6,
                    );
                }
            }
            active().entry(id).or_default().sing(age);
            bird.set_velocity(h, [0.; 3]);
            bird.play_sound(h, "pigeon_horizon:solo", 1., 1.);
        }
        Some(InteractionResult::Success)
    }
    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if e.kind == SPECIES {
            active().insert(e.entity, State::default());
        }
        Flow::Continue
    }
    fn level_tick_post(&self, side: HostSide, e: &mut LevelTickPostEvent) {
        let HostSide::Server(h) = side else { return };
        if e.level.game_time(h).unwrap_or(1) % 80 == 0 {
            for b in e.level.all_entities(h).unwrap_or_default() {
                if b.kind(h).is_some_and(|k| Some(&k) == self.kind.get()) {
                    active().entry(b.id()).or_default();
                }
            }
        }
        let ids: Vec<_> = active().keys().copied().collect();
        for id in ids {
            let Some(b) = h.entity(id) else { continue };
            if b.level(h) == Some(e.level) {
                companion::step(h, e.level, b);
            }
        }
    }
    fn mob_despawn(&self, _: &dyn Host, e: &mut MobDespawnEvent<'_>) {
        if e.kind == SPECIES {
            *e.result = Despawn::Deny;
        }
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, e: &mut EntityLeaveLevelEvent<'_>) {
        if e.kind == SPECIES {
            active().remove(&e.entity);
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        active().clear();
    }
}
