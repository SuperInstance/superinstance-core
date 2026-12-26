use superinstance_core::World;

#[test]
fn a_flushed_entity_is_not_counted() {
    let mut world = World::new();
    let e = world.spawn();
    world.despawn(e);
    world.flush();
    assert_eq!(world.entity_count(), 0);
}

#[test]
fn despawning_twice_counts_once() {
    let mut world = World::new();
    world.spawn();
    let e = world.spawn();
    world.despawn(e);
    world.despawn(e);
    world.despawn(e);
    assert_eq!(world.entity_count(), 1);
}

#[test]
fn the_count_matches_a_list_under_random_operations() {
    let mut seed = 9u64;
    let mut next = move |m: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) % m) as usize
    };
    let mut world = World::new();
    let mut all = Vec::new();
    let mut live = Vec::new();
    let mut doomed = Vec::new();
    for _ in 0..5000 {
        match next(4) {
            0 | 1 => {
                let e = world.spawn();
                all.push(e);
                live.push(e);
            }
            2 if !all.is_empty() => {
                let e = all[next(all.len() as u64)];
                world.despawn(e);
                if live.contains(&e) && !doomed.contains(&e) {
                    doomed.push(e);
                }
            }
            _ => {
                world.flush();
                live.retain(|e| !doomed.contains(e));
                doomed.clear();
            }
        }
        assert_eq!(world.entity_count(), live.len() - doomed.len());
    }
}
