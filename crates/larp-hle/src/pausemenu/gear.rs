//! A gear in the title's pause menu, for our row **PC settings** ([`super`]): the title has no such picture.
//!
//! A row's two pictures (as it is, and selected) are named by a dictionary ("bank", +0x188) and a key in it (+0x190). Once, on the UI thread, two textures
//! of 64x64 are made with the title's own factory, put into a new dictionary of the title's class and that into a free slot of its store, under a name of
//! ours; then a copy's widgets are pointed at them, before the copy is initialised. The title's own dictionary is only read.
//!
//! Every function and layout is compared with what this build has first. Any difference, or anything unexpected on the way: the row keeps the picture of
//! Settings, and nothing is tried again in this run.
//!
//! From Bogdy's Darner 3.2 (GPL-3.0-or-later; there a trophy), which has it from Meritline by SumoNoir (MIT, Copyright (c) 2026 SumoNoir). The gear is ours.

use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;

use super::{O, executable, half, in_image, ptr, read, replace_u32, replace_word, word};

/// The icon widget class, the normal icon's node id, the stock dictionary's
/// name, and the Settings row's normal and selected keys in it.
const ICON_CLASS: usize = super::ICON;
const ICON_NODE_ID: u32 = 0x4C95_0F98;
const ICON_BANK: usize = 0xF12C_8D5E_71C5_119B;
const SETTINGS_KEY: u32 = 0xEEEF_2841;
const SETTINGS_FOCUS_KEY: u32 = 0xB832_F9A3;
/// Our two keys (not among the stock ones).
const NORMAL: u32 = 0xC43D_F7B1;
const FOCUS: u32 = 0x508E_4020;

/// The texture factory (a thunk), its body, the resource creation it uses,
/// the view writer (ours stands in its place), the texture and view classes.
const FACTORY: usize = 0x0520_4E60;
const FACTORY_BODY: usize = 0x0034_BEB0;
const CREATE_RESOURCE: usize = 0x0193_DE10;
const VIEW_WRITE: usize = 0x0501_F530;
const TEXTURE_VT: usize = 0x061E_CDB0;
const VIEW_VT: usize = 0x061E_CDA0;
/// The 12 stock keys known as 64 x 64 pause icons.
const STOCK_ICONS: [u32; 12] = [
    0x2216_0851, 0x49F4_50F8, 0x4FAF_39EF, 0x5485_3F96, 0x803C_5B31, 0x93D0_2962, 0xB832_F9A3, 0xBC3F_3895, 0xC07F_5D37,
    0xEEEF_2841, 0xFB72_01DB, 0xFC40_FF6E,
];

/// The texture store (its manager), the dictionary class and functions.
const MANAGER: usize = 0x0AB4_2E88;
const STOCK_SLOT: usize = 86;
const SLOTS_MAX: usize = 9000;
const MASK: u32 = 0x3F_FFFF;
const ALLOC: usize = 0x04F9_7130;
const CTOR: usize = 0x01D5_A370;
const DICT_INSERT: usize = 0x05C0_61F0;
const ADD_REF: usize = 0x014A_67C0;
const REGISTER: usize = 0x01D5_A3E0;
const DICTIONARY_VT: usize = 0x0662_3780;

static TRIED: AtomicBool = AtomicBool::new(false);
/// The registered dictionary, once made.
static READY: OnceLock<usize> = OnceLock::new();

const REGISTER_CODE: &str = concat!(
    "41 57 41 56 56 57 55 53 48 83 EC 28 48 89 CF 48 8B 09 4C 89 C3 48 89 D6 31 D2 4D 89 CE 48 89 D8 ",
    "44 8B 91 98 00 00 00 4C 8B 81 90 00 00 00 49 F7 F2 41 8B 14 90 83 FA FF 74 2E 48 8B 81 80 00 00 ",
    "00 41 89 D0 49 C1 E0 04 4A 8D 14 00 4A 39 1C 00 74 0A 8B 52 0C 83 FA FF 75 E7 EB 0C 8B 42 08 F7 ",
    "D0 A9 FF FF 3F 00 75 1B 48 8B 01 FF 90 08 01 00 00 48 8B 0F 89 C5 48 8B 01 FF 90 00 01 00 00 39 ",
    "C5 75 13 C7 06 FF FF 3F 00 48 83 C4 28 5B 5D 5F 5E 41 5E 41 5F C3 4C 8B 3F 48 89 F2 45 31 C0 49 ",
    "89 D9 49 8B 07 4C 89 F9 FF 90 E0 00 00 00 8B 1E 4C 89 F9 89 DA E8 96 10 2E FE 4C 89 30 4C 8D 74 ",
    "24 24 41 89 D8 41 8B 4F 08 4C 89 F2 E8 FF 48 04 03 41 8B 0E E8 47 7B D3 03 48 8B 07 8B 16 41 B8 ",
    "02 00 00 00 8B 48 08 48 83 C4 28 5B 5D 5F 5E 41 5E 41 5F E9 C8 33 53 03 ",
);
const REGISTER_CALLER_CODE: &str = concat!(
    "49 8B 0E 4C 8D 74 24 24 49 89 D8 4D 89 F9 4C 89 F2 E8 1B BA 60 FF ",
);
const PROPERTY_CODE: &str = concat!(
    "48 8B 81 88 01 00 00 48 89 CE 4C 8B AC 24 90 00 00 00 4C 89 CF 4C 89 C3 48 89 02 8B 81 90 01 00 ",
    "00 41 89 00 ",
);

/// The stock icon dictionary's 46 keys, in order .
const STOCK_KEYS: [u32; 46] = [
    0x001A_BBC6, 0x03BF_F049, 0x053D_E168, 0x0BC8_0642, 0x10C0_033A, 0x117A_36C3, 0x11C2_5A2E,
    0x2216_0851, 0x2C8E_10B9, 0x3B40_CE78, 0x3C68_7A77, 0x41C0_387A, 0x45DD_8379, 0x48B4_077D,
    0x49F4_50F8, 0x4FAF_39EF, 0x5485_3F96, 0x5A65_46C7, 0x6812_6DB2, 0x787E_343E, 0x803C_5B31,
    0x8385_C9BC, 0x860B_8449, 0x8803_478E, 0x8887_ADAB, 0x8B6B_FA01, 0x8C4E_3FDB, 0x8DD8_D599,
    0x93B0_91DA, 0x93D0_2962, 0x98C3_547B, 0xA38F_20C4, 0xA591_B0C6, 0xB4ED_DE05, 0xB832_F9A3,
    0xBC3F_3895, 0xBD1D_2485, 0xC07F_5D37, 0xC4C6_934F, 0xC51C_EFEA, 0xCD3F_6D74, 0xD95D_2C18,
    0xE98B_03CC, 0xEEEF_2841, 0xFB72_01DB, 0xFC40_FF6E
];

/// Our dictionary's name: FNV-1a 64 of `vodka_pause_pc_settings_gear`.
const BANK: usize = 0xFC20_C39F_D791_E01F;

/// How much of a point is gear, 0 to 1: its outline, or `filled` for the selected row. In texels, from the middle.
fn gear(x: f32, y: f32, filled: bool) -> f32 {
    const TEETH: usize = 8;
    /// Of the gear between two teeth, of a tooth, of the hole, and how thick a line is.
    const ROOT: f32 = 19.0;
    const TIP: f32 = 26.0;
    const HOLE: f32 = 8.5;
    const LINE: f32 = 3.6;
    let turn = std::f32::consts::TAU / TEETH as f32;
    let corner = |i: usize| {
        let (tooth, (off, r)) = (i / 4 % TEETH, [(-0.29, ROOT), (-0.17, TIP), (0.17, TIP), (0.29, ROOT)][i % 4]);
        let at = (tooth as f32 + off) * turn - std::f32::consts::FRAC_PI_2;
        [r * at.cos(), r * at.sin()]
    };
    let (mut nearest, mut inside) = (f32::MAX, false);
    for i in 0..4 * TEETH {
        let ([ax, ay], [bx, by]) = (corner(i), corner(i + 1));
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        nearest = nearest.min((x - ax - t * dx).hypot(y - ay - t * dy));
        inside ^= (ay > y) != (by > y) && x < ax + (y - ay) * dx / dy;
    }
    let edge = if inside { -nearest } else { nearest };
    let (r, half) = (x.hypot(y), LINE / 2.0);
    let out = if filled { edge.max(HOLE - half - r) } else { ((edge + half).abs() - half).min((r - HOLE).abs() - half) };
    (0.5 - out).clamp(0.0, 1.0)
}

/// 64 x 64 RGBA8 pixels of white with the gear's alpha, kept for the run.
#[repr(C, align(64))]
struct Pixels([u8; 16384]);

fn pixels(filled: bool) -> &'static Pixels {
    let mut px = Box::new(Pixels([0xFF; 16384]));
    for (i, p) in px.0.chunks_exact_mut(4).enumerate() {
        p[3] = (gear((i % 64) as f32 - 31.5, (i / 64) as f32 - 31.5, filled) * 255.0).round() as u8;
    }
    Box::leak(px)
}

/// What the records of views begin with: the renderer that translates writes the one, the one for Radeon cards the other.
const VIEW_TAGS: [[u8; 4]; 2] = [*b"vVIE", *b"vwPC"];

/// Whether a record of a view is at `p`: 32 bytes each from `view_base` on, with a tag of ours.
fn view_ok(view_base: usize, p: usize) -> bool {
    view_base >= 0x10000 && p >= view_base && (p - view_base) % 32 == 0 && read::<4>(p).is_some_and(|tag| VIEW_TAGS.contains(&tag))
}

/// The stock dictionary as this build has it: its 46 keys in order, its textures,
/// and the 12 pause icons 64 x 64 with views of their own.
#[derive(PartialEq, Eq)]
struct Stock {
    root: usize,
    objects: Vec<usize>,
    guests: Vec<usize>,
    view_base: usize,
}

fn stock(base: usize) -> Option<Stock> {
    let manager = base + MANAGER;
    let (slots, bitmap) = pool(manager)?;
    if read::<1>(bitmap + STOCK_SLOT / 8)?[0] & (1 << (STOCK_SLOT % 8)) == 0 {
        return None;
    }
    let root = ptr(slots, STOCK_SLOT * 8)?;
    if [0x28, 0x2A, 0x38, 0x3A].iter().any(|&o| half(root, o) != Some(46)) {
        return None;
    }
    let (keys, values) = (ptr(root, 0x20)?, ptr(root, 0x30)?);
    let view_base = ptr(base, 0x0A94_3AA8)?;
    let mut objects = Vec::with_capacity(46);
    let mut guests = Vec::with_capacity(46);
    for (i, &key) in STOCK_KEYS.iter().enumerate() {
        if word(keys, i * 4)? != key {
            return None;
        }
        let object = ptr(values, i * 8)?;
        if objects.contains(&object) || ptr(object, 0)? != base + TEXTURE_VT || ptr(object, 0x50)? != base + VIEW_VT {
            return None;
        }
        let guest = ptr(object, 0x68)?;
        if STOCK_ICONS.contains(&key)
            && (half(object, 0x38)? != 64 || half(object, 0x3A)? != 64 || read::<1>(object + 0x3F)? != [0x4D] || !view_ok(view_base, guest))
        {
            return None;
        }
        objects.push(object);
        guests.push(guest);
    }
    (registry(manager, ICON_BANK)?? & MASK == STOCK_SLOT as u32).then_some(Stock { root, objects, guests, view_base })
}

/// The store's pool: its slots and their in-use bits.
fn pool(manager: usize) -> Option<(usize, usize)> {
    if read::<8>(manager + 0x18)? != *b"TxdStore" || word(manager, 0x40)? != 8 || word(manager, 0x44)? != SLOTS_MAX as u32 {
        return None;
    }
    Some((ptr(manager, 0x38)?, ptr(manager, 0x60)?))
}

/// The slot handle registered under `bank`: `Some(None)` when there is none,
/// `None` when the registry cannot be read as expected.
fn registry(manager: usize, bank: usize) -> Option<Option<u32>> {
    let n = word(manager, 0x98)?;
    if !(1..=0x40_0000).contains(&n) {
        return None;
    }
    let (heads, entries) = (ptr(manager, 0x90)?, ptr(manager, 0x80)?);
    let mut i = word(heads, (bank % n as usize) * 4)?;
    let mut seen = Vec::with_capacity(64);
    for _ in 0..64 {
        if i == u32::MAX {
            return Some(None);
        }
        if i >= 0x40_0000 || seen.contains(&i) {
            return None;
        }
        seen.push(i);
        let at = i as usize * 16;
        if ptr(entries, at)? == bank {
            return Some(Some(word(entries, at + 8)?));
        }
        i = word(entries, at + 12)?;
    }
    None
}

fn root_at(manager: usize, handle: u32) -> Option<usize> {
    let i = (handle & MASK) as usize;
    if i >= SLOTS_MAX || handle == u32::MAX {
        return None;
    }
    let (slots, bitmap) = pool(manager)?;
    if read::<1>(bitmap.checked_add(i / 8)?)?[0] & (1 << (i % 8)) == 0 {
        return None;
    }
    ptr(slots, i * 8).filter(|&p| p != 0)
}

/// Whether a jump at `at` (`E9 rel32`, then `CC`) lands in executable code
/// outside the title: our replacement of the title's function.
fn jumps_out(base: usize, at: usize) -> bool {
    let Some(b) = read::<6>(at) else { return false };
    if b[0] != 0xE9 || b[5] != 0xCC {
        return false;
    }
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as isize;
    let to = (at as isize + 5 + rel) as usize;
    !in_image(base, to) && executable(to)
}

fn checks(base: usize) -> Result<(), &'static str> {
    if !super::code(base + FACTORY, "E9 4B 70 14 FB")
        || !super::code(base + FACTORY_BODY, "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 68")
        || !super::code(base + CREATE_RESOURCE, "41 57 41 56 41 54 56 57 55 53 48 81 EC E0 00 00")
    {
        return Err("texture factory");
    }
    // The title's own call with initial data: map 2, bind 8.
    if !super::code(base + 0x0225_8D41, "C7 44 24 28 08 00 00 00 E8 12 C1 FA 02") {
        return Err("initial-data call");
    }
    if !jumps_out(base, base + VIEW_WRITE) {
        return Err("view writer not ours");
    }
    let device = ptr(base, 0x0875_9D00).ok_or("device")?;
    let table = ptr(device, 0).ok_or("device table")?;
    for o in [0x18, 0x80, 0x88, 0x90, 0xA0, 0xA8, 0x230, 0x238] {
        let f = ptr(table, o).ok_or("device slot")?;
        if in_image(base, f) || !executable(f) {
            return Err("device slot not ours");
        }
    }
    let placed = ptr(base, 0x075D_F048).ok_or("placed device")?;
    let f = ptr(ptr(placed, 0).ok_or("placed device table")?, 0x428).ok_or("placed device slot")?;
    if !executable(f) {
        return Err("placed device slot");
    }
    let dictionary = [
        (CTOR, "56 48 83 EC 20 48 89 CE E8 B3 BF 04 03 48 8D 05"),
        (DICT_INSERT, "56 57 53 48 83 EC 30 48 89 CF 89 54 24 24 4C 89"),
        (0x05C0_6260, "56 57 55 53 48 83 EC 28 0F B7 41 08 66 3B 41 0A"),
        (0x05C0_6350, "56 57 55 53 48 83 EC 48 C5 F9 7F 7C 24 30 C5 F9"),
        (0x0003_B530, "81 E2 FF FF 3F 00 41 B8 FF FF FF FF 48 8B 41 60"),
        (REGISTER, REGISTER_CODE),
        (0x0274_E9AF, REGISTER_CALLER_CODE),
        (0x0076_C8DF, PROPERTY_CODE),
        (0x01DF_8566, "E8 C5 EB 19 03"),
        (ADD_REF, "66 F0 FF 41 46 C3"),
    ];
    if !dictionary.iter().all(|&(rva, c)| super::code(base + rva, c))
        || ![ALLOC, 0x04D9_EDB0, 0x05A9_2000, 0x0528_D8A0].iter().all(|&r| executable(base + r))
    {
        return Err("dictionary code");
    }
    let manager = base + MANAGER;
    let table = ptr(manager, 0).ok_or("store table")?;
    if !in_image(base, table) || ![0xE0, 0x100, 0x108].iter().all(|&o| ptr(table, o).is_some_and(|p| in_image(base, p) && executable(p))) {
        return Err("store functions");
    }
    // The icon widget's picture key at +0x190 (its getter and descriptor).
    if ptr(base + ICON_CLASS, 16) != Some(base + 0x0059_3200)
        || read::<8>(base + 0x0059_3200) != Some([0x48, 0x8B, 0x05, 0x21, 0xE0, 0x2B, 0x06, 0xC3])
        || word(base + 0x0685_129F, 0x10) != Some(0x190)
        || word(base + 0x0685_129F, 0x18) != Some(0x5AAE_9029)
    {
        return Err("icon property");
    }
    Ok(())
}

/// A 64 x 64 RGBA8 texture of `px` made by the title's factory, checked to be
/// a new texture with a view of its own.
unsafe fn texture(base: usize, px: &'static Pixels, stock: &Stock) -> Result<usize, &'static str> {
    #[repr(C, align(16))]
    struct Desc([u8; 16]);
    #[repr(C, align(16))]
    struct Placement([u64; 6]);
    #[repr(C, align(16))]
    struct Clear([u8; 16]);
    type Create = unsafe extern "system" fn(u64, *const Desc, u32, u32, *const Placement, u32, u8, *const Clear, usize, usize) -> usize;
    // 2D, 64 x 64, one layer, RGBA8 (0x1C), linear, one level.
    let desc = Desc([64, 0, 64, 0, 1, 0, 1, 0x1C, 0, 0, 1, 0, 0, 0, 0, 0]);
    let placement = Placement([px.0.as_ptr() as u64, 16384, 0, 0, 0, 0]);
    let clear = Clear([0; 16]);
    // SAFETY: the factory checked in `checks`, called with the arguments the
    // title's own initial-data call passes; the blocks outlive the call.
    let object = unsafe {
        let create: Create = std::mem::transmute(base + FACTORY);
        create(0, &desc, 0, 2, &placement, 8, 0, &clear, 0, 0)
    };
    if object == 0 {
        return Err("factory gave none");
    }
    if stock.objects.contains(&object)
        || ptr(object, 0) != Some(base + TEXTURE_VT)
        || half(object, 0x38) != Some(64)
        || half(object, 0x3A) != Some(64)
        || read::<1>(object + 0x3F) != Some([0x1C])
        || read::<1>(object + 0x42) != Some([1])
    {
        return Err("new texture not as asked");
    }
    let view = ptr(object, 0x28).ok_or("view")?;
    if ptr(view, 0) != Some(base + VIEW_VT) || ptr(view, 8) != Some(object) {
        return Err("texture and view");
    }
    let guest = ptr(view, 0x18).ok_or("guest view")?;
    if !view_ok(stock.view_base, guest) || stock.guests.contains(&guest) {
        return Err("guest view not its own");
    }
    Ok(object)
}

/// Our two textures in a new dictionary of the title's class, registered in a
/// fresh slot of the store under [`BANK`].
unsafe fn register(base: usize, objects: [usize; 2], before: &Stock) -> Result<usize, &'static str> {
    type Alloc = unsafe extern "system" fn(usize) -> usize;
    type Ctor = unsafe extern "system" fn(usize) -> usize;
    type Insert = unsafe extern "system" fn(usize, u32, usize) -> u8;
    type AddRef = unsafe extern "system" fn(usize);
    type Register = unsafe extern "system" fn(*mut usize, *mut u32, u64, usize);
    let manager = base + MANAGER;
    // SAFETY: functions checked in `checks`, called as the title calls them.
    let (alloc, ctor, insert, add_ref, register): (Alloc, Ctor, Insert, AddRef, Register) = unsafe {
        (
            std::mem::transmute(base + ALLOC),
            std::mem::transmute(base + CTOR),
            std::mem::transmute(base + DICT_INSERT),
            std::mem::transmute(base + ADD_REF),
            std::mem::transmute(base + REGISTER),
        )
    };
    let mem = unsafe { alloc(0x40) };
    if mem == 0 || mem == before.root {
        return Err("allocation");
    }
    let root = unsafe { ctor(mem) };
    if root != mem
        || ptr(root, 0) != Some(base + DICTIONARY_VT)
        || word(root, 0x18) != Some(1)
        || ptr(root, 0x10) != Some(0)
        || half(root, 0x28) != Some(0)
        || half(root, 0x38) != Some(0)
    {
        return Err("dictionary not as made");
    }
    let mut entries = [(NORMAL, objects[0]), (FOCUS, objects[1])];
    entries.sort_unstable_by_key(|e| e.0);
    for (i, &(key, object)) in entries.iter().enumerate() {
        let refs = half(object, 0x46).ok_or("texture count")?;
        if refs >= 0xFFF0 || unsafe { insert(root, key, object) } == 0 {
            return Err("dictionary insert");
        }
        unsafe { add_ref(object) };
        if half(root, 0x28) != Some(i as u16 + 1) || half(root, 0x38) != Some(i as u16 + 1) || half(object, 0x46) != Some(refs + 1) {
            return Err("dictionary after insert");
        }
    }
    if stock(base).as_ref() != Some(before) || registry(manager, BANK) != Some(None) {
        return Err("store changed before registering");
    }
    let (_, bitmap) = pool(manager).ok_or("pool")?;
    let bits = read::<1125>(bitmap).ok_or("pool bits")?;
    if bits.iter().all(|&b| b == 0xFF) {
        return Err("store full");
    }
    let mut at = manager;
    let mut handle = MASK;
    unsafe { register(&mut at, &mut handle, BANK as u64, root) };
    let i = (handle & MASK) as usize;
    if at != manager || i >= SLOTS_MAX || i == STOCK_SLOT || bits[i / 8] & (1 << (i % 8)) != 0 {
        return Err("no fresh slot");
    }
    // The registry keeps the slot with bits of its own above it: the slot is what must match.
    if !registry(manager, BANK).flatten().is_some_and(|h| h & MASK == handle & MASK) {
        return Err("our name not found after registering");
    }
    if root_at(manager, handle) != Some(root) {
        return Err("our slot holds another dictionary");
    }
    if stock(base).as_ref() != Some(before) {
        return Err("stock changed by registering");
    }
    Ok(root)
}

/// Makes the textures and the dictionary once; whether they are there.
unsafe fn ready(base: usize) -> bool {
    if READY.get().is_some() {
        return true;
    }
    if TRIED.swap(true, O) {
        return false;
    }
    let made = (|| -> Result<usize, &'static str> {
        checks(base)?;
        let before = stock(base).ok_or("stock dictionary")?;
        if registry(base + MANAGER, BANK) != Some(None) {
            return Err("our name already registered");
        }
        let [normal, focus] = [false, true].map(pixels);
        let a = unsafe { texture(base, normal, &before) }?;
        if stock(base).as_ref() != Some(&before) {
            return Err("stock changed");
        }
        let b = unsafe { texture(base, focus, &before) }?;
        if a == b || stock(base).as_ref() != Some(&before) {
            return Err("textures");
        }
        unsafe { register(base, [a, b], &before) }
    })();
    match made {
        Ok(root) => {
            tracing::info!(root = format_args!("{root:#x}"), "pause menu: the gear is there");
            READY.set(root).is_ok()
        }
        Err(why) => {
            tracing::warn!(why, "pause menu: no gear of ours, PC settings looks like Settings");
            false
        }
    }
}

/// The copy's one icon widget showing `key` of `bank`.
fn icon(nodes: &[(usize, usize)], bank: usize, key: u32) -> Option<usize> {
    let mut found = nodes.iter().filter(|&&(_, k)| k == ICON_CLASS).map(|&(p, _)| p).filter(|&p| ptr(p, 0x188) == Some(bank) && word(p, 0x190) == Some(key));
    let p = found.next()?;
    found.next().is_none().then_some(p)
}

/// Points the copy's two icon widgets (`nodes`, before its init, none of them
/// the stock row's) at the gear. False leaves them as they are.
///
/// # Safety
/// On the title's UI thread, with `nodes` the copy's widgets and their classes.
pub(super) unsafe fn retarget(base: usize, nodes: &[(usize, usize)], stock_widgets: &std::collections::HashSet<usize>) -> bool {
    let normal = icon(nodes, ICON_BANK, SETTINGS_KEY).filter(|&p| word(p, 0x134) == Some(ICON_NODE_ID));
    let focus = icon(nodes, ICON_BANK, SETTINGS_FOCUS_KEY);
    let (Some(normal), Some(focus)) = (normal, focus) else {
        tracing::info!("pause menu: no gear: the copy's pictures are not as expected");
        return false;
    };
    let idle = |p: usize, key: u32| matches!(word(p, 0x180), Some(0)) || word(p, 0x180) == Some(key);
    if normal == focus || stock_widgets.contains(&normal) || stock_widgets.contains(&focus) || !idle(normal, SETTINGS_KEY) || !idle(focus, SETTINGS_FOCUS_KEY) {
        tracing::info!("pause menu: no gear: the copy's pictures are not its own");
        return false;
    }
    if !unsafe { ready(base) } {
        return false;
    }
    for (p, old, new) in [(normal, SETTINGS_KEY, NORMAL), (focus, SETTINGS_FOCUS_KEY, FOCUS)] {
        if !replace_word(p + 0x188, ICON_BANK, BANK) {
            return false;
        }
        if !replace_u32(p + 0x190, old, new) {
            let _ = replace_word(p + 0x188, BANK, ICON_BANK);
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_gear_is_whole_and_filled_only_when_selected() {
        let [line, full] = [false, true].map(|f| &super::pixels(f).0);
        let at = |px: &[u8], x: usize, y: usize| px[(y * 64 + x) * 4 + 3];
        // Nothing at the rim of the picture, a tooth at each side, the hole in the middle.
        assert!((0..64).all(|i| [at(full, i, 0), at(full, 0, i), at(full, i, 63), at(full, 63, i)] == [0; 4]));
        for px in [line, full] {
            assert!([(32, 7), (56, 32), (32, 56), (7, 32)].iter().all(|&(x, y)| at(px, x, y) > 200));
            assert_eq!(at(px, 32, 32), 0);
        }
        // Between hole and rim: metal, or only the outline of it.
        assert_eq!((at(line, 32, 19), at(full, 32, 19)), (0, 255));
    }

    #[test]
    fn a_view_of_either_renderer_is_one() {
        let mut all = vec![0u64; 0x3000];
        let base = all.as_mut_ptr() as usize;
        let mut is = |tag: &[u8; 4], at: usize| {
            all[at / 8] = u32::from_le_bytes(*tag).into();
            super::view_ok(base, base + at)
        };
        assert!(is(b"vVIE", 64) && is(b"vwPC", 96));
        assert!(!is(b"vwPC", 72) && !is(b"none", 128));
    }

    #[test]
    fn our_keys_and_name_are_not_the_stock_ones() {
        assert!(!super::STOCK_KEYS.contains(&super::NORMAL) && !super::STOCK_KEYS.contains(&super::FOCUS));
        assert!(super::STOCK_KEYS.windows(2).all(|w| w[0] < w[1]));
        assert_ne!(super::BANK, super::ICON_BANK);
    }
}
