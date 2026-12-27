// What the window shows (src/render/screen.rs): the engine's picture, and its interface over it.
//
//   dxc -T vs_6_6 -E corner -Fo screen_corner.dxil screen.hlsl
//   dxc -T ps_6_6 -E texel -Fo screen_texel.dxil screen.hlsl
//   dxc -T ps_6_6 -E pane -Fo screen_pane.dxil screen.hlsl
//   dxc -T cs_6_6 -E both -Fo screen_both.dxil screen.hlsl      (screen_layer.rs)
//   dxc -T cs_6_6 -E panel -Fo screen_panel.dxil screen.hlsl
//
// The interface has a size of its own, and its colours are multiplied by how much they cover. On a screen in HDR the engine makes its picture for
// that (PQ, BT.2020), but not its interface: that is brought there, its white as bright as `white` says (nits).
cbuffer C : register(b0) {
    uint under, over, what;
    float white;
    float2 size;
};
SamplerState stretch : register(s0);

static const uint COVERED = 1, UNDER_IS_PLAIN = 2, OVER_IS_PLAIN = 4, FILTERED = 8;

float4 corner(uint i : SV_VertexID) : SV_Position {
    return float4(float2(i & 1, i >> 1) * 4.0 - 1.0, 0.0, 1.0);
}

float3 pq(float3 nits) {
    float3 p = pow(saturate(nits / 10000.0), 0.1593017578125);
    return pow((0.8359375 + 18.8515625 * p) / (1.0 + 18.6875 * p), 78.84375);
}

float4 brought(float4 c, float white) {
    float covers = saturate(c.a);
    float3 l = pow(saturate(c.rgb / max(covers, 1e-4)), 2.2);
    float3 wide = float3(
        dot(l, float3(0.6274039, 0.3292830, 0.0433131)),
        dot(l, float3(0.0690973, 0.9195404, 0.0113623)),
        dot(l, float3(0.0163914, 0.0880133, 0.8955953)));
    return float4(pq(wide * white) * covers, covers);
}

// The picture without the engine's warm yellow-green tint: a white balance that keeps how bright a colour is and fades out toward white, muted colours
// a little stronger, and a contrast that leaves black, the middle and white where they are. (PengVIn's Colour Filter, its numbers, GPL-3.0.)
float3 filtered(float3 c) {
    static const float3 LUMA = float3(0.2126, 0.7152, 0.0722), GAINS = float3(0.77831, 1.024142, 1.413641);
    static const float HIGHLIGHTS = 0.7, VIBRANCE = 0.35, CONTRAST = 1.12;
    c = saturate(c);
    float3 l = select(c > 0.04045, pow((c + 0.055) / 1.055, 2.4), c / 12.92);
    float fade = saturate((pow(dot(l, LUMA), 1.0 / 2.2) - 0.6) / 0.4);
    l *= 1.0 + (GAINS - 1.0) * (1.0 - HIGHLIGHTS * fade);
    float grey = dot(l, LUMA), most = max(l.r, max(l.g, l.b)), least = min(l.r, min(l.g, l.b));
    l = saturate(grey + (l - grey) * (1.0 + VIBRANCE * (1.0 - (most - least) / max(most, 1e-6))));
    float3 e = saturate(select(l > 0.0031308, 1.055 * pow(l, 1.0 / 2.4) - 0.055, l * 12.92));
    float3 a = pow(e, CONTRAST);
    return a / (a + pow(1.0 - e, CONTRAST));
}

float4 texel(float4 at : SV_Position) : SV_Target {
    Texture2D<float4> picture = ResourceDescriptorHeap[under];
    float4 c = float4(picture.Load(int3(at.xy, 0)).rgb, 1.0);
    if (what & FILTERED)
        c.rgb = filtered(c.rgb);
    if (what & UNDER_IS_PLAIN)
        c = brought(c, white);
    if (what & COVERED) {
        Texture2D<float4> laid = ResourceDescriptorHeap[over];
        float4 i = laid.SampleLevel(stretch, at.xy / size, 0.0);
        if (what & OVER_IS_PLAIN)
            i = brought(i, white);
        c.rgb = c.rgb * (1.0 - i.a) + i.rgb;
    }
    return float4(c.rgb, 1.0);
}

// A panel of ours over it, texel for texel: from where it begins on, row by row, blue in the lowest byte.
//
// This runs for pixels beside the panel as well: they are drawn four at a time, and at its edge some of the four lie outside. Nobody sees what
// comes of them, but they read too, and the card does not know how long the buffer is.
cbuffer P : register(b0) {
    uint2 begins, extent;
    float nits;
};
ByteAddressBuffer sheet : register(t0);

float4 pane(float4 at : SV_Position) : SV_Target {
    uint2 p = min(uint2(at.xy) - begins, extent - 1);
    uint c = sheet.Load(4 * (p.y * extent.x + p.x));
    float4 t = float4(c >> 16 & 255, c >> 8 & 255, c & 255, c >> 24) / 255.0;
    return nits > 0.0 ? brought(t, nits) : t;
}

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
