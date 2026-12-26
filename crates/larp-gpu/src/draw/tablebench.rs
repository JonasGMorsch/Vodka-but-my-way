//! What standing a table's list costs, with tables of the proportions of a
//! fast drive (12/26: 8 entries a table, two of five by place, one of four
//! carried), on a real device and no title. `cargo run --release -p larp-gpu
//! --features replay --example tablebench`.

use super::*;

pub fn run() {
    const TABLES: usize = 4000;
    const EACH: usize = 9;
    const POOL: usize = 900;
    const A_LIST: usize = 150;
    const SLOTS: usize = 3;
    // The fed heap, and the descriptor heap's memory with the tables.
    let mut fed = vec![0u8; (8 << 20) + 65536];
    let start = (fed.as_mut_ptr() as u64).next_multiple_of(65536);
    crate::shadow::register(1, start, 8 << 20);
    crate::heapfeed::fed_for_test(crate::shadow::Shadow::fed_for_test(start, 8 << 20), start, start + (8 << 20));
    let mut memory = vec![[0u32; 8]; TABLES * EACH + 2];
    let base = (memory.as_mut_ptr() as u64).next_multiple_of(32);
    let heap = crate::descriptor::test_view_heap_over(base, (TABLES * EACH) as u32);
    let host = heap.host().unwrap();
    host.heap_view_for_test(start, start + (8 << 20));
    // Plain buffers, textures, the rest constants.
    for (places, textures) in [(4, 4), (EACH, 0), (0, EACH), (0, 0)] {
    // A layout as the title keeps it: slots at +8, runs at +11 and +15,
    // from +24 each entry's index in the table above bit 16.
    let mut layout = vec![0u8; 24 + EACH * 4];
    layout[8..10].copy_from_slice(&(EACH as u16).to_le_bytes());
    (layout[11], layout[15]) = ((places + textures) as u8, (EACH - places - textures) as u8);
    for i in 0..EACH {
        layout[24 + i * 4..][..4].copy_from_slice(&((i as u32) << 16).to_le_bytes());
    }
    let described = Described::Transient(layout.as_ptr() as u64);
    // Views of nothing, each another description: staged as any texture's.
    let pool: Vec<[u32; 8]> = (0..POOL as u32)
        .map(|n| {
            let mut desc = [0u32; 10];
            (desc[0], desc[1], desc[2], desc[4]) = (28, 4, 0x1688, n % 14 + 1);
            desc[3] = n / 14 % 12;
            desc[6] = (n / 168) << 8;
            let mut record = [0u32; 8];
            crate::descriptor::create_srv(std::ptr::null_mut(), std::ptr::null_mut(), &desc, record.as_mut_ptr() as u64);
            record
        })
        .collect();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut random = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % n
    };
    // SAFETY: inside `memory`, which nothing else reads now.
    let slots = unsafe { std::slice::from_raw_parts_mut(base as *mut [u32; 8], TABLES * EACH) };
    for t in 0..TABLES {
        for i in 0..EACH {
            let at = start + (random((8 << 20) / 256 - 1) * 256) as u64;
            let same = t >= SLOTS && random(4) == 0;
            slots[t * EACH + i] = if same {
                slots[(t - SLOTS) * EACH + i]
            } else if i < places {
                crate::descriptor::stage::bytes_record([7, 1], at, 256)
            } else if i < places + textures {
                pool[random(POOL)]
            } else {
                let handle = std::ptr::from_mut(&mut slots[t * EACH + i]) as u64;
                crate::descriptor::create_cbv(std::ptr::null_mut(), &[at as u32, (at >> 32) as u32, 256, 0], handle);
                continue;
            };
        }
    }
    let named = vec![Some(ResourceType::Srv); EACH];
    let bits = [(1u64 << EACH) - 1];
    let list = crate::host::host().expect("D3D12 host").new_list().unwrap();
    let mut state = Box::<State>::default();
    let heap_key = std::ptr::from_ref(heap.as_ref()) as usize;
    let staged_here = crate::descriptor::stage::region_in(&host.heap);
    assert!(staged_here.is_some());
    let mut snapshot = TableSnapshot::default();
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadAffinityMask(thread: isize, mask: usize) -> usize;
    }
    // SAFETY: this thread's own, to one processor.
    let on = |processor: u32| unsafe { SetThreadAffinityMask(GetCurrentThread(), 1 << processor) };
    assert_ne!(on(4), 0);
    // What another core writes before each list, as the title's threads do.
    let filled = slots.to_vec();
    let mut other = vec![0u64; (1 << 20) / 8];
    for handed in [false, true] {
    let (mut sums, mut times) = (Vec::new(), Vec::new());
    for _round in 0..40 {
        let (mut sum, mut spent) = (0u64, std::time::Duration::ZERO);
        for tables in (0..TABLES).collect::<Vec<_>>().chunks(A_LIST) {
            list.close();
            list.reset();
            state.clear();
            state.heaps[0] = heap_key;
            state.live.begin();
            let mut built: [Built; SLOTS] = Default::default();
            if handed {
                let range = tables[0] * EACH..(tables[tables.len() - 1] + 1) * EACH;
                let (to, from) = (&mut slots[range.clone()], &filled[range]);
                std::thread::scope(|s| {
                    s.spawn(|| {
                        assert_ne!(on(10), 0);
                        to.copy_from_slice(from);
                    });
                });
                // This core did other work meanwhile: its own caches
                // hold nothing of the binds'.
                for word in other.iter_mut().step_by(8) {
                    *word = word.wrapping_add(1);
                }
                std::hint::black_box(&mut other);
            }
            let from = std::time::Instant::now();
            for &t in tables {
                let serial = state.live.serial();
                state.seen.begin(&list, serial);
                state.seen.refreshes_now(&list);
                state.seen.textures_now(&list);
                let now = Counts {
                    moved: crate::descriptor::stage::moved(),
                    buffers: state.seen.buffers_emptied,
                    textures: state.seen.textures_emptied,
                    objects: state.seen.objects_emptied,
                };
                state.staged_memo.observe_move(now.moved);
                state.defer_unread = state.flags.defer_unread;
                let table = base + (t * EACH * 32) as u64;
                let built = &mut built[t % SLOTS];
                built.prior |= built.made;
                built.made = false;
                snapshot.of(described);
                let reads = Reads { named: &named, bits: &bits, picks: &[], slot_bits: Some(&[]) };
                let mut inputs = ResolveOnce::new(None);
                state
                    .stand(
                        &list, host, &heap, heap_key, staged_here, (table, (t * EACH) as u32, described), now, reads,
                        built, &mut snapshot, &[], 0, &mut inputs,
                    )
                    .expect("it stands");
                for &w in &built.words {
                    sum = (sum ^ u64::from(w)).wrapping_mul(0x100_0000_01b3).rotate_left(5);
                }
            }
            spent += from.elapsed();
        }
        sums.push(sum);
        times.push(spent.as_nanos() as f64 / TABLES as f64);
    }
    assert!(sums.windows(2).skip(1).all(|w| w[0] == w[1]), "the same tables, other words: {sums:x?}");
    times.sort_by(f64::total_cmp);
    let how = if handed { "from another core" } else { "in this core's cache" };
    println!("a table of {EACH} ({places} plain, {textures} textures, {} constants), {how}: {:.0} ns at best, {:.0} in the middle; words {:x}", EACH - places - textures, times[0], times[20], sums[1]);
    }
    list.close();
    list.release();
    }
    crate::shadow::unregister(1, start);
}
