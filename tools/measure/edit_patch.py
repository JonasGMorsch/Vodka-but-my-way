R='@WORK@/runners/vodka092/crates/hustler-pc/src/render/'
def ed(f,subs):
    s=open(R+f,encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs:
        assert s.count(a)==1,(f,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+f,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
ed('screen.rs',[
('static FILTER: AtomicBool','''/// `LARP_FG_PATCHES=0` (live): Intel's library is given two whole pictures even if they differ in our panels alone.
static PATCHES: super::live::Live = super::live::Live::new("LARP_FG_PATCHES");
static FILTER: AtomicBool'''),
('''        // (What a shot is read back from is made in one list.)
''','''        // (The engine has its interface in the picture as a rule. Then the picture with our panels differs from the one without in their places alone, and only those are
        // drawn: on an RX 6800 at 3840x2160 a whole picture is a quarter of a millisecond of every frame.)
        let patches = (intels && over.is_none() && inputs.is_some() && !shot && !layered && PATCHES.get() != Some(0)).then(|| panes.iter().filter_map(|p| patch(p, size)).collect::<Vec<_>>());
        // (What a shot is read back from is made in one list.)
'''),
('''                self.pass.draw(&self.device, &list, (n + i * IN_THE_AIR) as u32, *view, size, format, &laid)?;
''','''                let rooms = match &patches {
                    Some(patches) if i == 1 => &patches[..],
                    _ => &[whole(size)],
                };
                for room in rooms {
                    self.pass.draw_in(&self.device, &list, (n + i * IN_THE_AIR) as u32, *view, (size, *room), format, &laid)?;
                }
'''),
('paced::Frame { set, both, made, step, inputs:','paced::Frame { set, patches, both, made, step, inputs:'),
('''/// A texture of ours in the card's memory, at home.''','''/// All of a picture.
fn whole([width, height]: [u32; 2]) -> RECT {
    RECT { right: width as i32, bottom: height as i32, ..Default::default() }
}

/// Where a panel lies on a picture, if any of it does.
fn patch(pane: &Pane, size: [u32; 2]) -> Option<RECT> {
    let ([x, y], [width, height]) = (pane.at, pane.size);
    let (right, bottom) = ((x + width).min(size[0]), (y + height).min(size[1]));
    (x < right && y < bottom).then_some(RECT { left: x as i32, top: y as i32, right: right as i32, bottom: bottom as i32 })
}

/// A texture of ours in the card's memory, at home.'''),
('''        target: D3D12_CPU_DESCRIPTOR_HANDLE,
        size: [u32; 2],
        format: DXGI_FORMAT,
        laid: &Laid,
    ) -> Result<(), String> {
''','''        target: D3D12_CPU_DESCRIPTOR_HANDLE,
        size: [u32; 2],
        format: DXGI_FORMAT,
        laid: &Laid,
    ) -> Result<(), String> {
        // SAFETY: the caller's.
        unsafe { self.draw_in(device, list, n, target, (size, whole(size)), format, laid) }
    }

    /// [`Self::draw`] for a part of it.
    ///
    /// # Safety
    /// See there.
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_in(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList7,
        n: u32,
        target: D3D12_CPU_DESCRIPTOR_HANDLE,
        (size, room): ([u32; 2], RECT),
        format: DXGI_FORMAT,
        laid: &Laid,
    ) -> Result<(), String> {
'''),
('list.RSSetScissorRects(&[RECT { right: size[0] as i32, bottom: size[1] as i32, ..Default::default() }]);\n            list.OMSet','list.RSSetScissorRects(&[room]);\n            list.OMSet'),
])
ed('screen_paced.rs',[
('''    pub(super) set: Arc<Set>,
    /// There is''','''    pub(super) set: Arc<Set>,
    /// For Intel's library: the second picture is the first but in these places, and is drawn there alone. None: all of it is.
    pub(super) patches: Option<Vec<RECT>>,
    /// There is'''),
('            copied(&list, &self.chain.targets[turn].0, &whole.texture);\n','''            match &frame.patches {
                Some(patches) => patched(&list, &self.chain.targets[turn].0, &bare.texture, &whole.texture, patches),
                None => copied(&list, &self.chain.targets[turn].0, &whole.texture),
            }
'''),
('impl Drop for Show {','''/// [`copied`], with these parts out of another picture (at home, of the same size and format).
///
/// # Safety
/// As there; the parts lie on the picture.
unsafe fn patched(list: &ID3D12GraphicsCommandList7, buffer: &ID3D12Resource, picture: &ID3D12Resource, other: &ID3D12Resource, parts: &[RECT]) {
    // SAFETY: borrowed pointers nobody releases; the caller's.
    unsafe {
        let place = |r: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(r), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, ..Default::default() };
        barrier(list, buffer, Use::Shown, Use::CopiedInto);
        barrier(list, picture, Use::Home, Use::CopiedFrom);
        list.CopyResource(buffer, picture);
        barrier(list, picture, Use::CopiedFrom, Use::Home);
        if !parts.is_empty() {
            barrier(list, other, Use::Home, Use::CopiedFrom);
            // (The second write goes behind the first.)
            barrier(list, buffer, Use::CopiedInto, Use::CopiedInto);
            for p in parts {
                let part = D3D12_BOX { left: p.left as u32, top: p.top as u32, front: 0, right: p.right as u32, bottom: p.bottom as u32, back: 1 };
                list.CopyTextureRegion(&place(buffer), part.left, part.top, 0, &place(other), Some(&part));
            }
            barrier(list, other, Use::CopiedFrom, Use::Home);
        }
        barrier(list, buffer, Use::CopiedInto, Use::Shown);
    }
}

impl Drop for Show {'''),
('Frame { set, both, made, step: MS * 8, inputs: None }','Frame { set, patches: None, both, made, step: MS * 8, inputs: None }'),
])
