use super::*;

// Horizon snapshots this attachment when a player starts tracking the bird,
// then sends only changes. All frames and audio remain in the local package.
static DISPLAY: AttachmentType<Visual> = AttachmentType {
    namespace: "pigeon_horizon",
    name: "display",
    default: Visual::default,
    codec: Some(AttachmentCodec {
        encode: |v| {
            let mut data = Compound::default();
            data.insert("rest".into(), Tag::Byte(v.roost as i8));
            if let Some(tick) = v.started {
                data.insert("start".into(), Tag::Long(tick));
            }
            Ok(data)
        },
        decode: |data| {
            let Some(Tag::Byte(rest)) = data.get(&"rest".into()) else {
                return Err(AttachmentError::Decode);
            };
            let started = match data.get(&"start".into()) {
                Some(Tag::Long(tick)) => Some(*tick),
                None => None,
                _ => return Err(AttachmentError::Decode),
            };
            Ok(Visual {
                roost: *rest != 0,
                started,
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

pub fn publish(h: &mut dyn ServerHost, id: u32, state: &mut State, now: i64) {
    let pose = state.visual(now);
    if state.published == Some(pose) {
        return;
    }
    let entity = Holder::Entity(id);
    // Clear stale songs on world load and keep walking birds out of the index.
    let result = if pose == Visual::default() {
        DISPLAY.remove(h.attachments(), entity).map(drop)
    } else {
        DISPLAY.set(h.attachments(), entity, pose)
    };
    if result.is_ok() {
        state.published = Some(pose);
    }
}

// Renderers have no host. Refresh once per client tick, dropping birds that
// left tracking range or the current world, including after a reconnect.
static VISIBLE: Mutex<BTreeMap<u32, Visual>> = Mutex::new(BTreeMap::new());

pub fn receive(h: &dyn ClientHost) {
    let mut next = BTreeMap::new();
    if let Ok(rows) = h.query(&DISPLAY) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Entity(bird) = row.holder {
                next.insert(bird.id(), *row.value);
            }
        }
    }
    *VISIBLE.lock().unwrap_or_else(|e| e.into_inner()) = next;
}

pub fn visual(id: u32) -> Visual {
    VISIBLE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&id)
        .copied()
        .unwrap_or_default()
}
