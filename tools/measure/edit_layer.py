B='@WORK@/runners/vodka092/crates/hustler-pc/'; R=B+'src/render/'
def ed(p,subs):
    s=open(p,encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in subs:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
ed(B+'shaders/screen.hlsl',[('//   dxc -T ps_6_6 -E pane -Fo screen_pane.dxil screen.hlsl\n','//   dxc -T ps_6_6 -E pane -Fo screen_pane.dxil screen.hlsl\n//   dxc -T cs_6_6 -E both -Fo screen_both.dxil screen.hlsl      (screen_layer.rs)\n//   dxc -T cs_6_6 -E panel -Fo screen_panel.dxil screen.hlsl\n')])
s=open(B+'shaders/screen.hlsl',encoding='utf8',newline='').read(); nl='\r\n' in s; s=s.replace('\r\n','\n')
s=s.rstrip('\n')+'''

// The same two on a queue for compute (src/render/screen_layer.rs): the engine's picture as it is and with the interface over it, in one go; and a panel
// over the second.
#define ROOTS "RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), RootConstants(num32BitConstants = 8, b0), SRV(t0), StaticSampler(s0, filter = FILTER_MIN_MAG_MIP_LINEAR, addressU = TEXTURE_ADDRESS_CLAMP, addressV = TEXTURE_ADDRESS_CLAMP, addressW = TEXTURE_ADDRESS_CLAMP)"
cbuffer B : register(b0) {
    uint b_under, b_over, b_what;
    float b_white;
    float2 b_size;
    uint b_bare, b_whole;
};

[RootSignature(ROOTS)] [numthreads(8, 8, 1)] void both(uint2 p : SV_DispatchThreadID) {
    if (any(p >= uint2(b_size)))
        return;
    Texture2D<float4> picture = ResourceDescriptorHeap[b_under];
    RWTexture2D<unorm float4> bare = ResourceDescriptorHeap[b_bare], whole = ResourceDescriptorHeap[b_whole];
    float3 c = picture.Load(int3(p, 0)).rgb;
    if (b_what & FILTERED)
        c = filtered(c);
    bare[p] = float4(c, 1.0);
    if (b_what & COVERED) {
        Texture2D<float4> laid = ResourceDescriptorHeap[b_over];
        float4 i = laid.SampleLevel(stretch, (p + 0.5) / b_size, 0.0);
        c = c * (1.0 - i.a) + i.rgb;
    }
    whole[p] = float4(c, 1.0);
}

cbuffer Q : register(b0) {
    uint2 q_begins, q_extent;
    uint q_none, q_whole;
};

[RootSignature(ROOTS)] [numthreads(8, 8, 1)] void panel(uint2 p : SV_DispatchThreadID) {
    if (any(p >= q_extent))
        return;
    RWTexture2D<unorm float4> whole = ResourceDescriptorHeap[q_whole];
    uint c = sheet.Load(4 * (p.y * q_extent.x + p.x));
    float4 t = float4(c >> 16 & 255, c >> 8 & 255, c & 255, c >> 24) / 255.0;
    whole[q_begins + p] = float4(whole[q_begins + p].rgb * (1.0 - t.a) + t.rgb, 1.0);
}
'''
open(B+'shaders/screen.hlsl','w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if nl else s)
ed(R+'screen.rs',[
('#[path = "screen_paced.rs"]\nmod paced;\n','#[path = "screen_layer.rs"]\nmod layer;\n#[path = "screen_paced.rs"]\nmod paced;\n'),
('''    CopiedInto,
    /// By anybody''','''    CopiedInto,
    /// By a program of ours, which may read it too.
    Written,
    /// By anybody'''),
('''            Use::Home => (D3D12_BARRIER_SYNC_ALL,''','''            Use::Written => (D3D12_BARRIER_SYNC_COMPUTE_SHADING, D3D12_BARRIER_ACCESS_UNORDERED_ACCESS, D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS),
            Use::Home => (D3D12_BARRIER_SYNC_ALL,'''),
('''        settle(&mut self.air, &self.queue, self.evenly.as_mut().and_then(|e| e.beside.as_mut()))
    }''','''        if let Some(layer) = self.evenly.as_mut().and_then(|e| e.layer.as_mut()) {
            layer.settle()?;
        }
        settle(&mut self.air, &self.queue, self.evenly.as_mut().and_then(|e| e.beside.as_mut()))
    }'''),
('''        if (e.size, e.format) != (size, format) {
            settle(''','''        if (e.size, e.format) != (size, format) {
            if let Some(layer) = &mut e.layer {
                layer.settle()?;
            }
            settle('''),
('''        // (What a shot is read back from is made in one list.)
''','''        // (Two of the engine's textures that are read behind its queue's list: see there.)
        let layered = e.layer.as_mut().is_some_and(|l| l.may(&picture, over.as_ref().map(|(t, ..)| t))) && !shot;
        // (What a shot is read back from is made in one list.)
'''),
('''.skip(usize::from(later.is_some())) {
                let bare''','''.skip(usize::from(later.is_some())) {
                if layered {
                    break;
                }
                let bare'''),
('''        flight.pictures.push(picture);
        self.covered += u64::from(over.is_some());
        flight.pictures.extend(over.map(|(t, ..)| t));
        flight.inputs = inputs.clone();''','''        flight.pictures.push(picture.clone());
        self.covered += u64::from(over.is_some());
        flight.pictures.extend(over.as_ref().map(|(t, ..)| t.clone()));
        flight.inputs = inputs.clone();
        if let Some(layer) = &e.layer {
            // (The engine may draw into the textures of the last frame from here on.)
            layer.air.before(&self.queue)?;
        }'''),
('''        let mut made = self.air.n;
        if let Some(beside)''','''        let mut made = self.air.n;
        if let Some(layer) = &mut e.layer {
            let mut laid = Vec::new();
            for pane in panes.iter().filter(|_| layered) {
                match Sheet::of(&mut self.sheets, &self.device, pane, self.air.fence.GetCompletedValue()) {
                    Ok(at) => laid.push((pane.clone(), at)),
                    Err(why) => note(&mut self.whys, format!("a panel: {why}")),
                }
            }
            let wants = layered.then(|| layer::Wants { under: (&picture, format), over: over.as_ref().map(|(t, f, _)| (t, *f)), filtered: (self.filtered)(), panes: &laid });
            layer.make(&self.device, &self.air, &set, size, format, wants.as_ref())?;
            // (The thread that shows waits for this one's fence.)
            made = layer.air.n;
        }
        if let Some(beside)'''),
('let until = self.air.n + u64::from(e.beside.is_some());','let until = self.air.n + u64::from(e.beside.is_some() || e.layer.is_some());'),
('''    beside: Option<Beside>,
    /// Intel's library makes them''','''    beside: Option<Beside>,
    /// What Intel's library is given is made behind the engine's queue.
    layer: Option<layer::Layer>,
    /// Intel's library makes them'''),
('''        let made = beside.as_ref().map_or(made, |b| b.over.fence.clone());
''','''        let layer = (kind.is_some() && layer::wanted_ever() && layer::Layer::writes(device, format)).then(|| layer::Layer::new(device)).transpose()?;
        if layer.is_some() {
            tracing::info!("frame generation: the interface can be laid over the picture beside the engine's next frame (LARP_FG_LAYER)");
        }
        let made = layer.as_ref().map(|l| l.air.fence.clone()).or(beside.as_ref().map(|b| b.over.fence.clone())).unwrap_or(made);
'''),
('Ok(Evenly { paced, beside, kind,','Ok(Evenly { paced, beside, layer, kind,'),
('let texture = texture_of_ours(device, size, format, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET)?;','''// (Written by a program too, if one lays the interface over it.)
        let written = if layer::wanted_ever() && layer::Layer::writes(device, format) { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE };
        let texture = texture_of_ours(device, size, format, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | written)?;'''),
])
ed(R+'screen_layer.rs',[('''pub(super) struct Layer {''','''/// Whether there is to be such a queue: the switch is said at all, on or off.
pub(super) fn wanted_ever() -> bool {
    WANTED.get().is_some()
}

pub(super) struct Layer {''')])
