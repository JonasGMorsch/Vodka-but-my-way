//! Structures from the engine's records to what rays hit in them: built, brought up to date, made smaller, traced, and the corners of what was
//! hit looked up.
use super::super::super::rays::{ALLOW_COMPACTION, ALLOW_UPDATE, Inputs, TOP};
use super::super::super::records;
use super::*;

const TRACES: u64 = 0x7ace;
const PLAIN: u64 = 0x7acf;
/// A ray for each of eight places along x, two apart. For each: how far away it hit and what (a hundred numbers of instances, geometries and
/// triangles), and the hit triangle's corners as they are kept in the pool.
const RAYS: &str = "
    RaytracingAccelerationStructure scene : register(t248, space1);
    RWByteAddressBuffer places : register(u248, space1);
    RWByteAddressBuffer pool : register(u254, space1);
    RWByteAddressBuffer o : register(u4, space1);
    [numthreads(8, 1, 1)] void main(uint n : SV_DispatchThreadID) {
        RayDesc ray;
        ray.Origin = float3(2 * n + 0.25, 0.25, -10);
        ray.Direction = float3(0, 0, 1);
        ray.TMin = 0;
        ray.TMax = 1000;
        RayQuery<RAY_FLAG_FORCE_OPAQUE> q;
        q.TraceRayInline(scene, 0, 0xff, ray);
        q.Proceed();
        uint2 hit = 0;
        float3 corner[3] = { float3(0, 0, 0), float3(0, 0, 0), float3(0, 0, 0) };
        uint all = 0;
        if (q.CommittedStatus() == COMMITTED_TRIANGLE_HIT) {
            uint g = q.CommittedGeometryIndex(), t = q.CommittedPrimitiveIndex();
            hit = uint2(asuint(q.CommittedRayT()), q.CommittedInstanceID() * 10000 + g * 100 + t);
            uint at = places.Load(4 * q.CommittedInstanceIndex());
            if (at == 0xffffffff) all = 0xffffffff;
            else {
                uint count = pool.Load(at), first = pool.Load(at + 4 + 4 * g);
                all = pool.Load(at + 4 + 4 * count);
                for (uint c = 0; c < 3; ++c) corner[c] = asfloat(pool.Load3(at + 4 * (count + 2) + 36 * (first + t) + 12 * c));
            }
        }
        o.Store2(48 * n, hit);
        o.Store(48 * n + 8, all);
        for (uint c = 0; c < 3; ++c) o.Store3(48 * n + 12 + 12 * c, asuint(corner[c]));
    }";

#[derive(Debug, PartialEq, Clone, Copy)]
struct Hit {
    far: f32,
    what: u32,
    all: u32,
    corners: [[f32; 3]; 3],
}
const MISS: Hit = Hit { far: 0.0, what: 0, all: 0, corners: [[0.0; 3]; 3] };

/// Where the test has its things, behind [`HIGH`].
const INSTANCES: u64 = HIGH + 0x4000;
const SIZES: u64 = RESULTS + 0x4000;

struct Scene {
    d: Desk,
    program: usize,
}

impl Scene {
    fn new() -> Option<Scene> {
        let code = compiled("cs_6_6", RAYS)?;
        let data = Data {
            stage: COMPUTE,
            roots: [vec![], vec![248], vec![ROOT_UAV, 248, 254]],
            raw_srvs: vec![[248, u32::from(TABLE_A), 1, 1]],
            ..Data::default()
        };
        let object = Object { programs: vec![(5, TRACES)], parts: vec![] };
        // (Beside it one without rays, which counts.)
        let counts = compiled("cs_6_6", "RWByteAddressBuffer o : register(u4, space1); [numthreads(1, 1, 1)] void main() { o.InterlockedAdd(400, 1); }")?;
        let plain = Data { stage: COMPUTE, roots: [vec![], vec![], vec![ROOT_UAV]], ..Data::default() };
        let other = Object { programs: vec![(5, PLAIN)], parts: vec![] };
        let mut d = Desk::new("rays", &[(TRACES, 3, 0, data.written(), code), (PLAIN, 3, 0, plain.written(), counts)], &[object, other])?;
        let table = d.layout(2, &[(3, 1)], &[], &[]);
        let program = d.m.take(0x130);
        put(program + 0x108, [0xffu8, 0xff, TABLE_A, 0xff]);
        put(program + 0xe8 + 16, table);
        put(program + 0x10e, [CONSTANTS, 1]);
        put(program + 0x112, [ROOT_UAV, 1]);
        put(program + 0x120, 1usize);
        d.set(at::PROGRAM, program);
        let (_, _, _, unordered) = Pipe::Compute.values();
        d.set(unordered, RESULTS);
        Some(Scene { d, program })
    }

    /// A geometry of triangles in the engine's own words.
    fn geometry(&self, formats: [u32; 2], counts: [u32; 2], transform: u64, numbers_at: u64, corners_at: u64, stride: u64) -> [u64; 7] {
        let both = |a: [u32; 2]| u64::from(a[0]) | u64::from(a[1]) << 32;
        [1 << 32, transform, both(formats), both(counts), numbers_at, corners_at, stride]
    }

    /// A geometry in the console's own form: small corners behind their head (z, y, x in steps), triangles packed in two blocks.
    fn packed(&self, transform: u64) -> [u64; 7] {
        let small = HIGH + 0x800;
        let head = [1.0f32.to_bits(), 0, (-1f32).to_bits(), 0, 0.5f32.to_bits(), 0.25f32.to_bits(), 1f32.to_bits(), 0];
        let one = |[x, y, z]: [f32; 3]| {
            let n = [((z - 1.0) / 0.5) as u32, (y / 0.25) as u32, (x + 1.0) as u32];
            [n[0] << 8 | n[1] & 0xff, n[2] << 16 | n[1] >> 8]
        };
        self.d.write(small, &head);
        let own: Vec<u32> = [corners(0.0, 3.0), corners(1.0, 4.0)].concat().into_iter().flat_map(one).collect();
        self.d.write(small + 32, &own);
        let packed = HIGH + 0xc04;
        // Two blocks: the numbers of the first begin at 1, those of the second at 4. Triangle 0 from the second, 1 from the first.
        let blocks = [2, 2, 9, 0, 1, 0, 0, 0, 4, 0, 0, 1 << 21 | 1 << 7 | 2 << 14, 1 << 7 | 2 << 14];
        self.d.write(packed, &blocks);
        self.d.write(packed + 52, &[7, 1 | 2 << 16, 3 | 4 << 16, 5]);
        self.geometry([53, 16], [6, 6], transform, packed, small + 32, 8)
    }

    /// The engine's record of a structure, and memory for it as the engine takes it.
    fn record(&mut self, flags: u32, geometries: &[[u64; 7]], size_to: usize) -> (usize, u64) {
        let list = self.d.m.take(56 * geometries.len());
        geometries.iter().enumerate().for_each(|(i, g)| put(list + 56 * i, *g));
        self.record_of(Inputs::new(1, flags, geometries.len() as u32, list as u64), size_to)
    }

    fn record_of(&mut self, of: Inputs, size_to: usize) -> (usize, u64) {
        let record = self.d.m.take(0x40);
        put(record + 0x20, size_to);
        put(record + 0x28, of);
        // SAFETY: what was just written.
        let sizes = unsafe { self.d.r.rays.sizes_of(record + 0x28) };
        put(record, sizes);
        (record, self.d.r.rays.take(sizes[0]).expect("memory for a structure"))
    }

    /// A buffer of the engine's that takes a size.
    fn size_object(&mut self, at: u64) -> usize {
        let object = self.d.m.take(0x40);
        put(object + 0x38, at);
        object
    }

    /// Instances (an identity moved along x, its number, its structure) and a structure of them, bound to the program.
    fn top(&mut self, instances: &[(f32, u32, u64)]) {
        for (i, &(x, number, of)) in instances.iter().enumerate() {
            let rows = [1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0].map(f32::to_bits);
            let mut words = rows.to_vec();
            words.extend([number | 0xff << 24, 0, of as u32, (of >> 32) as u32]);
            self.d.write(INSTANCES + 64 * i as u64, &words);
        }
        let (record, to) = self.record_of(Inputs::new(TOP, 8, instances.len() as u32, INSTANCES), 0);
        // SAFETY: records of the test's.
        unsafe { self.d.rec.build(&[record], &[to], &[]) };
        self.show(to);
    }

    /// The view of a structure, bound to the program.
    fn show(&mut self, at: u64) {
        let mut desc = [0u32; 10];
        (desc[1], desc[4], desc[5]) = (11, at as u32, (at >> 32) as u32);
        let words = records::of_object(false, Name::default(), Some(&desc), records::NOWHERE).expect("a view of a structure");
        assert_eq!(records::structure_of(&words), Some(at));
        let record = self.d.m.of(words);
        self.d.bind(0, 3, record);
        self.d.raise(engine::DISPATCH_MASK);
    }

    fn hits(&mut self) -> Vec<Hit> {
        // SAFETY: the context is as the engine leaves it before a dispatch, and this is its thread.
        unsafe { self.d.rec.dispatch([1, 1, 1], None) };
        let float = |w: &u32| f32::from_bits(*w);
        let hit = |w: &[u32]| Hit { far: float(&w[0]), what: w[1], all: w[2], corners: std::array::from_fn(|c| std::array::from_fn(|i| float(&w[3 + 3 * c + i]))) };
        self.d.results(96).chunks(12).map(hit).collect()
    }
}

/// A triangle over the first ray's place, `x` to the right, `z` away, with its corners in this order.
fn corners(x: f32, z: f32) -> [[f32; 3]; 3] {
    [[x, 0.0, z], [x + 1.0, 0.0, z], [x, 1.0, z]]
}
fn hit(what: u32, z: f32, all: u32, x: f32) -> Hit {
    Hit { far: z + 10.0, what, all, corners: corners(x, z) }
}

#[test]
fn work_waits_for_a_structure_that_is_not_built() {
    let Some(mut s) = Scene::new() else { return };
    s.d.r.rays.wait(true);
    let before = [7u32; 96];
    // Named and not built: the work is left out, what it would have written stays as it was.
    let unbuilt = s.d.r.rays.take(0x1000).unwrap();
    s.show(unbuilt);
    s.d.write(RESULTS, &before);
    // SAFETY: the context is as the engine leaves it before a dispatch, and this is its thread.
    unsafe { s.d.rec.dispatch([1, 1, 1], None) };
    assert_eq!(s.d.results(96), before);
    // The same where one of triangles has come to lie: any that rays may not go through would be the empty one, from which the card may never come back.
    let own = s.packed(0);
    let (a, a_at) = s.record(4, &[own], 0);
    // SAFETY: records of the test's.
    unsafe { s.d.rec.build(&[a], &[a_at], &[0]) };
    s.show(a_at);
    // SAFETY: as above.
    unsafe { s.d.rec.dispatch([1, 1, 1], None) };
    assert_eq!(s.d.results(96), before);
    s.show(unbuilt);
    // With the rule off it runs, and hits nothing.
    s.d.r.rays.wait(false);
    assert_eq!(s.hits(), [MISS; 8]);
    // Built, though of nothing: it runs.
    s.d.r.rays.wait(true);
    s.d.write(RESULTS, &before);
    s.top(&[]);
    assert_eq!(s.hits(), [MISS; 8]);
}

/// None of instances may be built with one the card has yet to build, though the processor has recorded that already: it is left out until then.
#[test]
fn what_is_not_built_yet_is_no_instance() {
    let Some(mut s) = Scene::new() else { return };
    let at = HIGH + 0x100;
    s.d.write(at, &corners(0.0, 7.0).iter().flatten().map(|f| f.to_bits()).collect::<Vec<_>>());
    let own = s.geometry([0, 6], [0, 3], 0, 0, at, 12);
    let (record, late) = s.record(4, &[own], 0);
    s.top(&[(0.0, 4, late)]);
    // SAFETY: a record of the test's.
    unsafe { s.d.rec.build(&[record], &[late], &[0]) };
    // All of it was recorded before any of it runs.
    assert_eq!(s.hits(), [MISS; 8]);
    s.top(&[(0.0, 4, late)]);
    let first = &s.hits()[0];
    assert_eq!((first.far, first.what), (17.0, 40_000));
    s.d.rec.segment();
    s.d.quiet();
}

#[test]
fn rays_hit_what_the_engine_described() {
    let Some(mut s) = Scene::new() else { return };
    s.d.r.rays.wait(false);
    // Nothing is shown, and then something nobody built: rays hit nothing.
    assert_eq!(s.hits(), [MISS; 8]);
    let floats = |c: &[[f32; 3]]| c.iter().flatten().map(|f| f.to_bits()).collect::<Vec<_>>();

    // Plain: two triangles in one geometry, and one in another, moved by a transform of the record's (3 to the right and 1 away).
    let (plain, numbers) = (HIGH + 0x100, HIGH + 0x400);
    s.d.write(plain, &floats(&[corners(0.0, 5.0), corners(2.0, 6.0)].concat()));
    s.d.write(numbers, &[1 << 16, 2 | 3 << 16, 4 | 5 << 16]);
    let moved = s.d.m.of([1.0f32, 0.0, 0.0, 4.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0]);
    let first = s.geometry([57, 6], [6, 6], 0, numbers, plain, 12);
    let second = s.geometry([0, 6], [0, 3], moved as u64, 0, plain, 12);
    let flags = ALLOW_UPDATE | ALLOW_COMPACTION | 4;
    let size = s.size_object(SIZES);
    s.d.write(SIZES, &[77, 77]);
    let (a, a_at) = s.record(flags, &[first, second], size);
    // The console's.
    let own = s.packed(0);
    let (b, b_at) = s.record(4, &[own], 0);
    // SAFETY: records of the test's.
    unsafe { s.d.rec.build(&[a, b], &[a_at, b_at], &[0, 0]) };
    s.top(&[(0.0, 1, a_at), (8.0, 2, b_at), (12.0, 3, 0)]);
    let want = [
        hit(10000, 5.0, 3, 0.0),
        hit(10001, 6.0, 3, 2.0),
        // (What is kept is where it lies in its structure: moved by the geometry's transform, not by the instance's.)
        hit(10100, 6.0, 3, 4.0),
        MISS,
        Hit { corners: corners(0.0, 3.0), ..hit(20001, 3.0, 2, 0.0) },
        MISS,
        MISS,
        MISS,
    ];
    // Numbers of the packed ones: block 0 from 1 on: 1, 2, 3 (of 0-based corners 1, 2, 3); block 1 from 4 on.
    let got = s.hits();
    assert_eq!(got[..4], want[..4]);
    assert!(got[4].what / 10000 == 2 && got[4].all == 2, "{:?}", got[4]);
    assert_eq!(got[5..], want[5..]);
    // SAFETY: a program of the test's.
    assert_eq!(unsafe { get::<usize>(s.program + 0x120) }, 1);

    // Its smaller size is where the engine reads it, for the one that can be.
    let size = s.d.memory(SIZES, 2);
    // SAFETY: the record of the test's.
    let whole = unsafe { get::<u64>(a) };
    assert!(size[1] == 0 && size[0] > 0x40 && u64::from(size[0]) <= whole, "{size:?} of {whole}");

    // Moved corners: brought up to date.
    s.d.write(plain, &floats(&corners(0.0, 7.5)));
    // SAFETY: as above.
    unsafe { s.d.rec.build(&[a], &[a_at], &[1]) };
    s.top(&[(0.0, 1, a_at)]);
    let got = s.hits();
    assert_eq!((got[0], got[1], got[2]), (hit(10000, 7.5, 3, 0.0), want[1], hit(10100, 8.5, 3, 4.0)));

    // Made smaller; the first one goes. It can still be brought up to date.
    let small = s.d.r.rays.take(size[0].into()).unwrap();
    // SAFETY: as above.
    unsafe { s.d.rec.make_small(&[a_at], &[small]) };
    s.top(&[(0.0, 4, small)]);
    let got = s.hits();
    assert_eq!((got[0], got[1]), (hit(40000, 7.5, 3, 0.0), Hit { what: 40001, ..want[1] }));
    assert!(s.d.r.rays.given_back(a_at, ""));
    (0..8).for_each(|_| s.d.r.frame());
    s.d.write(plain, &floats(&corners(0.0, 2.0)));
    // SAFETY: as above.
    unsafe { s.d.rec.build(&[a], &[small], &[1]) };
    s.top(&[(2.0, 5, small)]);
    let got = s.hits();
    assert_eq!((got[0], got[1]), (MISS, hit(50000, 2.0, 3, 0.0)));
    s.d.rec.tell();
    let line = s.d.r.rays.line();
    assert!(line.contains("2 built (0 of the game's files, 0 in place of an update), 2 brought up to date, 4 of instances (6 instances), 1 made smaller; 2 buffers unpacked"), "{line}");

    // Instances the card's builder must not see (it may never come back from them): of a structure that was given back, of memory nothing was
    // built in, of an address that is not ours or in the middle of ours, and one that lies nowhere. The good one behind them is hit.
    let unbuilt = s.d.r.rays.take(0x1000).unwrap();
    s.top(&[(0.0, 1, a_at), (0.0, 2, unbuilt), (0.0, 3, HIGH), (0.0, 4, small + 8), (f32::NAN, 5, small), (2.0, 6, small)]);
    let got = s.hits();
    assert_eq!((got[0], got[1]), (MISS, hit(60000, 2.0, 3, 0.0)));
    s.d.rec.segment();
    s.d.quiet();
}

/// The engine writes over a list of instances right behind the build that reads it: the build has it as it was, however late the queue beside comes to it.
#[test]
fn instances_are_built_as_they_were_when_the_engine_asked() {
    let Some(mut s) = Scene::new() else { return };
    s.d.r.rays.wait(false);
    s.d.ran.lock().unwrap().late = Some(Vec::new());
    let own = s.packed(0);
    let (a, a_at) = s.record(4, &[own], 0);
    // SAFETY: records of the test's.
    unsafe { s.d.rec.build(&[a], &[a_at], &[0]) };
    // (Far away, for whoever reads it later.)
    let moved = [1.0f32, 0.0, 0.0, 500.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0].map(f32::to_bits);
    s.d.write(HIGH + 0x7000, &moved);
    s.top(&[(0.0, 1, a_at)]);
    // SAFETY: the context is one of the test's, and this is its thread.
    unsafe {
        assert!(s.d.rec.begin());
        s.d.rec.copy_bytes(INSTANCES, HIGH + 0x7000, 48).unwrap();
    }
    assert_eq!(s.hits()[0].what / 10000, 1);
    s.d.rec.segment();
    s.d.quiet();
}

/// What only the processor fills is built without waiting for the graphics queue; what the card may write, what is there already and instances are not.
#[test]
fn what_the_processor_alone_fills_is_built_early() {
    let Some(mut s) = Scene::new() else { return };
    s.d.r.rays.wait(false);
    super::super::structures::EARLY.set(1);
    s.d.ran.lock().unwrap().late = Some(Vec::new());
    let early = |s: &Scene| s.d.ran.lock().unwrap().early;
    let own = s.packed(0);
    let (a, a_at) = s.record(4, &[own], 0);
    let (b, b_at) = s.record(4, &[own], 0);
    // (All of the test's memory is one buffer.)
    s.d.r.space.fillers().made(1, HIGH, 1 << 20, false);
    // SAFETY: records of the test's.
    unsafe { s.d.rec.build(&[a], &[a_at], &[0]) };
    assert_eq!(early(&s), 1);
    // The card writes in it, somewhere, and then all over it.
    s.d.r.space.fillers().made(2, HIGH + (1 << 20), 4, true);
    s.d.r.space.fillers().made(1, HIGH, 1 << 20, true);
    // SAFETY: as above.
    unsafe { s.d.rec.build(&[b], &[b_at], &[0]) };
    assert_eq!(early(&s), 1);
    s.d.r.space.fillers().made(1, HIGH, 1 << 20, false);
    // One that need not wait, right behind: it does not take the one before along.
    let (c, c_at) = s.record(4, &[own], 0);
    // SAFETY: as above.
    unsafe { s.d.rec.build(&[c], &[c_at], &[0]) };
    let lists: Vec<bool> = s.d.ran.lock().unwrap().late.iter().flatten().map(|o| o.early).collect();
    assert_eq!(lists, [true, false, true]);
    // Built anew where one is there: rays of the frame before may still go through that.
    // SAFETY: as above.
    unsafe { s.d.rec.build(&[a], &[a_at], &[0]) };
    s.top(&[(0.0, 1, a_at)]);
    assert_eq!((early(&s), s.hits()[0].what / 10000), (2, 1));
    s.top(&[(0.0, 2, b_at)]);
    assert_eq!(s.hits()[0].what / 10000, 2);
    s.d.rec.segment();
    s.d.quiet();
}

/// A table that names an address where one of triangles lies by now, and one of more instances than its memory has room for: rays hit nothing, and the card
/// comes back.
#[test]
fn rays_go_through_nothing_but_structures_of_instances() {
    let Some(mut s) = Scene::new() else { return };
    s.d.r.rays.wait(false);
    let own = s.packed(0);
    let (a, a_at) = s.record(4, &[own], 0);
    // SAFETY: records of the test's.
    unsafe { s.d.rec.build(&[a], &[a_at], &[0]) };
    s.top(&[(0.0, 1, a_at)]);
    assert_eq!(s.hits()[0].what / 10000, 1);
    s.show(a_at);
    assert_eq!(s.hits(), [MISS; 8]);
    let (record, to) = s.record_of(Inputs::new(TOP, 8, 1, INSTANCES), 0);
    put(record + 0x28, Inputs::new(TOP, 8, 5000, INSTANCES));
    // SAFETY: as above.
    unsafe { s.d.rec.build(&[record], &[to], &[]) };
    s.show(to);
    assert_eq!(s.hits(), [MISS; 8]);
    assert_eq!(s.d.r.rays.traced(to), Ok(()), "one of instances with nothing in it");
    s.d.rec.segment();
    let mut whys: Vec<_> = s.d.r.whys.lock().unwrap().drain().map(|(why, _)| why).collect();
    whys.sort();
    assert_eq!(whys, ["a structure for rays where one of triangles has come to lie", "a structure that takes more than its memory"]);
    s.d.quiet();
}

/// The graphics queue waits for the structures in front of the list with the first rays: what came before them is in a list of its own.
#[test]
fn what_comes_before_the_first_rays_does_not_wait_for_them() {
    let Some(mut s) = Scene::new() else { return };
    let beside = s.d.r.lists.beside();
    let own = s.packed(0);
    let (a, a_at) = s.record(4, &[own], 0);
    // SAFETY: records of the test's.
    unsafe { s.d.rec.build(&[a], &[a_at], &[0]) };
    s.top(&[(0.0, 2, a_at)]);
    s.d.write(RESULTS, &[0u32; 104]);
    s.d.rec.end();
    let sent = |s: &Scene| s.d.ran.lock().unwrap().tokens.len();
    let go = |s: &mut Scene, object: usize| {
        put(s.program + 0x120, object);
        s.d.raise(engine::DISPATCH_MASK);
        // SAFETY: the context is as the engine leaves it before a dispatch, and this is its thread.
        unsafe { s.d.rec.dispatch([1, 1, 1], None) };
    };
    let first = sent(&s);
    go(&mut s, 2);
    go(&mut s, 2);
    assert_eq!(sent(&s), first, "work without rays stays together");
    go(&mut s, 1);
    assert_eq!(sent(&s), first + usize::from(beside), "it goes ahead of the first rays, if they wait for another queue");
    // What follows them is in the same list, with rays and without.
    go(&mut s, 2);
    go(&mut s, 1);
    assert_eq!(sent(&s), first + usize::from(beside));
    let got = s.d.results(104);
    assert_eq!((sent(&s), got[100]), (first + usize::from(beside) + 1, 3));
    assert_eq!(f32::from_bits(got[0]), 13.0);
    s.d.quiet();
}
