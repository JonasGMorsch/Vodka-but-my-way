P='@WORK@/runners/vodka092/crates/hustler-pc/src/render/recorder_tests.rs'
s=open(P,encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
def r(a,b,n=1):
    global s; assert s.count(a)==n,(s.count(a),a[:80]); s=s.replace(a,b)
r('''        v[0].at = float4(-1, top, 0.5, 1); v[1].at = float4(right, top, 0.5, 1);
        v[2].at = float4(-1, top - 0.25, 0.5, 1); v[3].at = float4(right, top - 0.25, 0.5, 1);''','''        float z = w.z / 100.0;
        v[0].at = float4(-1, top, z, 1); v[1].at = float4(right, top, z, 1);
        v[2].at = float4(-1, top - 0.25, z, 1); v[3].at = float4(right, top - 0.25, z, 1);''')
r('''    let objects = [meshes, Object { programs: vec![(5, 0x54)], parts: vec![] }];
    let Some(mut d) = Desk::new("joined-draws"''','''    // Two that test the depth and write it, and differ in what is a front alone (nothing is culled).
    let solid = |front: u32| {
        let mut o = drawing(3, 0x62, true);
        o.programs = vec![(7, MESHES), (1, 0x62)];
        o.parts.retain(|(kind, _)| ![10, 12, 14, 21].contains(kind));
        o.parts.push((10, words(&[3, 1, front, 0, 0, 0, 1, 0, 0, 0, 0])));
        o.parts.push((21, words(&[1, 1, 7, 0, 0xffff, 1, 1, 1, 8, 1, 1, 1, 8, 1, 0])));
        o
    };
    let objects = [meshes, Object { programs: vec![(5, 0x54)], parts: vec![] }, solid(0), solid(1)];
    let Some(mut d) = Desk::new("joined-draws"''')
r('''    assert_eq!([0, 1, 2].map(|i| then[i] - now[i]), [6, 2, 1], "draws, calls, stretches");
    d.rec.segment();''','''    assert_eq!([0, 1, 2].map(|i| then[i] - now[i]), [6, 2, 1], "draws, calls, stretches");

    // Two solid ones by turns, one over the other, and two values for the pixel program: held back and sorted ([`super::super::sorted`]) they are a call for each pair.
    let shape = [3, 0, 0, 0, 8, 0, 8, 1 | 1 << 16, 40, 1, 0, 0, DEPTH, 0u32];
    let depth = api::plain(shape, 0);
    let deep = d.onto(0, depth, true, None);
    d.r.views.own(31, depth, &shape, Some(&[41, 4, 0x1688, 0, 0, 1, 0, 0, 0, 0]), false);
    d.set(at::DEPTH, deep);
    let solid = [3usize, 4].map(|object| {
        let p = d.m.take(0x40);
        put(p + 0x1d, 0x80u8);
        put(p + 0x38, object);
        p
    });
    // Row and depth.
    let over: [(u32, u32); 12] = [(0, 10), (0, 30), (0, 20), (1, 50), (1, 40), (2, 11), (2, 12), (2, 13), (2, 14), (0, 25), (3, 60), (3, 59)];
    // SAFETY: as above.
    let mut stack = |d: &mut Desk, red: u32| unsafe {
        d.raise(engine::PIPELINE | engine::TARGETS);
        d.set(Pipe::Graphics.values().2, HIGH + 0x2000);
        d.bind(0, 4, d.record(40));
        d.raise(engine::table_bits(0));
        for (i, (row, z)) in (0u32..).zip(over) {
            d.set(at::PIPELINE, solid[i as usize % 2]);
            d.raise(engine::PIPELINE);
            d.set(constants, [row, red + i, z, 0, 100 + i / 2 % 2]);
            d.rec.draw(Work::Indirect { kind: 3, address: HIGH + 0x1000 });
        }
        shown(d)[..4].to_vec()
    };
    let nearest = |red: u32| -> Vec<u32> {
        let on = |row| (0u32..).zip(over).filter(|(_, o)| o.0 == row).max_by_key(|(_, o)| o.1).unwrap().0;
        (0..4).map(|row| (on(row), row)).map(|(i, _)| red + i | (100 + i / 2 % 2) << 24).collect()
    };
    let began = Instant::now();
    loop {
        let was = counts(&d);
        assert_eq!(stack(&mut d, 0x10), nearest(0x10), "as they come");
        if counts(&d)[0] - was[0] == 12 {
            assert_eq!(counts(&d)[1] - was[1], 12, "calls as they come");
            break;
        }
        assert!(began.elapsed() < Duration::from_secs(20), "{}", d.r.joined.line());
        std::thread::sleep(Duration::from_millis(20));
    }
    for (most, calls) in [(32, 4), (5, 0)] {
        super::super::sorted::set(most);
        let was = counts(&d);
        assert_eq!(stack(&mut d, 0x20 * most as u32 % 96 + 0x20), nearest(0x20 * most as u32 % 96 + 0x20), "at most {most} held back: {}", d.r.joined.line());
        let now = counts(&d);
        assert_eq!(now[0] - was[0], 12);
        assert!(if calls != 0 { now[1] - was[1] == calls } else { (5..12).contains(&(now[1] - was[1])) }, "{} calls with {most}", now[1] - was[1]);
    }
    super::super::sorted::set(0);
    d.rec.segment();''')
r('    let shown = |d: &mut Desk| -> Vec<u32> {\n        let record = d.m.take(64);\n        put(record + 0x10, [2u32, 6]);\n        put(record + 0x18, colour);','    let shown = |d: &mut Desk| -> Vec<u32> {\n        let record = d.m.take(64);\n        put(record + 0x10, [2u32, 6]);\n        put(record + 0x18, colour);')
open(P,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
