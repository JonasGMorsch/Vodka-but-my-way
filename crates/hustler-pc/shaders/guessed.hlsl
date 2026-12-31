// The strands of hair, combed before the upscaler by the look of the picture (src/render/guessed.rs).
//
//   dxc -T cs_6_6 -E main -O3 -Fo guessed.dxil guessed.hlsl
//
// The engine thins strands out by dice, pixel by pixel and frame by frame, and leaves the rest to its console's upscaler. Another has little of the frames before
// while hair moves, and shows the dice. Here every pixel of hair (stencil & 7 == 5) is blended with its neighbours along the strand, in the small picture. The
// direction is that in which the picture changes least, over 25 pixels around it: strands run straight for long, dice do not. What is no hair is as it was.
#define ROOT "RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), RootConstants(num32BitConstants = 6, b0)"

cbuffer C : register(b0) {
    uint first;             // of four views: the picture, the marks, the motion, what is written
    uint width, height;
    uint moving;            // 1: only as far as it moves
    float2 motion_scale;    // to pixels
};

static const int MARGIN = 12, SIDE = 32, CELLS = 15;
groupshared float4 seen[SIDE * SIDE];       // the picture around the group; w: 1 where it is hair
groupshared float3 changes[CELLS * CELLS];  // of cells of 4 x 4 pixels, two apart: across squared, down squared, both
groupshared float3 across_them[CELLS * 8];  // those, gathered sideways for each column of the group
groupshared uint any_hair;

// A Gauss of 4 pixels, half a pixel off the middle and on.
static const float NEAR[13] = {
    0.9922179, 0.9321025, 0.8225776, 0.6819408, 0.5310960, 0.3885581, 0.2670518, 0.1724216, 0.1045790, 0.0595873, 0.0318948, 0.0160377, 0.0075757
};
float near(int cell, int p) {
    int n = abs(4 * cell + 3 - 2 * p) / 2;
    return n < 13 ? NEAR[n] : 0;
}

float4 cached(int2 p) { return seen[p.y * SIDE + p.x]; }

// The mean of the hair of 2 x 2 pixels, as an eye has light; y: whether there is any.
float2 grey(int2 p) {
    float2 sum = 0;
    for (int i = 0; i < 4; ++i) {
        float4 c = cached(p + int2(i & 1, i >> 1));
        sum += c.w * float2(sqrt(max(dot(c.xyz, float3(0.2126, 0.7152, 0.0722)), 0)), 1);
    }
    return float2(sum.x / max(sum.y, 1), sum.y);
}

[RootSignature(ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 group : SV_GroupID, uint3 id : SV_DispatchThreadID, uint3 own : SV_GroupThreadID, uint n : SV_GroupIndex) {
    Texture2D<float4> picture = ResourceDescriptorHeap[first];
    Texture2D<uint2> marks = ResourceDescriptorHeap[first + 1];
    Texture2D<float2> motion = ResourceDescriptorHeap[first + 2];
    RWTexture2D<float4> to = ResourceDescriptorHeap[first + 3];
    int2 last = int2(width, height) - 1, corner = int2(group.xy) * 8 - MARGIN;
    bool inside = all(id.xy < uint2(width, height));
    float4 here = picture.Load(int3(id.xy, 0));
    // (By its bits: a compiler may take a comparison to be always true.)
    bool sound = all((asuint(here.xyz) & 0x7fffffff) < 0x7f800000);
    bool hair = inside && sound && (marks.Load(int3(id.xy, 0)).y & 7) == 5;

    if (n == 0) any_hair = 0;
    GroupMemoryBarrierWithGroupSync();
    if (hair) InterlockedOr(any_hair, 1);
    GroupMemoryBarrierWithGroupSync();
    if (any_hair == 0) {
        if (inside) to[id.xy] = here;
        return;
    }

    for (uint i = n; i < SIDE * SIDE; i += 64) {
        int2 p = corner + int2(i % SIDE, i / SIDE);
        bool there = all(p >= 0) && all(p <= last);
        float3 c = there ? picture.Load(int3(p, 0)).xyz : 0;
        bool is = there && (marks.Load(int3(p, 0)).y & 7) == 5 && all((asuint(c) & 0x7fffffff) < 0x7f800000);
        seen[i] = is ? float4(c, 1) : 0;
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint k = n; k < CELLS * CELLS; k += 64) {
        int2 p = int2(k % CELLS, k / CELLS) * 2;
        float2 a = grey(p), b = grey(p + int2(2, 0)), c = grey(p + int2(0, 2)), d = grey(p + 2);
        float x = b.x + d.x - a.x - c.x, y = c.x + d.x - a.x - b.x;
        changes[k] = min(min(a.y, b.y), min(c.y, d.y)) > 0 ? float3(x * x, y * y, x * y) : 0;
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint c = n; c < CELLS * 8; c += 64) {
        float3 sum = 0;
        for (int u = 0; u < CELLS; ++u) sum += near(u, int(c % 8) + MARGIN) * changes[c / 8 * CELLS + u];
        across_them[c] = sum;
    }
    GroupMemoryBarrierWithGroupSync();

    if (!hair) {
        if (inside) to[id.xy] = here;
        return;
    }
    int2 p = int2(own.xy) + MARGIN;
    float3 sum = 0;
    for (int v = 0; v < CELLS; ++v) sum += near(v, p.y) * across_them[v * 8 + own.x];
    float apart = sum.x - sum.y, spread = sqrt(apart * apart + 4 * sum.z * sum.z), sure = spread / max(sum.x + sum.y, 1e-12);
    // (The way of the greatest change, turned by a quarter.)
    float2 across = apart >= 0 ? float2(apart + spread, 2 * sum.z) : float2(2 * sum.z, spread - apart);
    float2 way = float2(-across.y, across.x) * rsqrt(max(dot(across, across), 1e-20));

    float4 all_of = float4(here.xyz, 1);
    for (int s = 1; s <= 3; ++s) {
        float w = exp(-float(s * s) / 4.5);
        for (int side = -1; side <= 1; side += 2) {
            float2 q = float2(p) + way * float(s * side), f = frac(q);
            int2 o = int2(floor(q));
            // (w of each is nought where there is no hair: that has no part in it.)
            all_of += w * lerp(lerp(cached(o), cached(o + int2(1, 0)), f.x), lerp(cached(o + int2(0, 1)), cached(o + 1), f.x), f.y);
        }
    }
    float much = smoothstep(0.02, 0.12, sure);
    if (moving != 0) {
        float2 m = motion.Load(int3(id.xy, 0)) * motion_scale;
        much *= smoothstep(0.25, 2, length(m));
    }
    to[id.xy] = float4(lerp(here.xyz, all_of.xyz / all_of.w, much), here.w);
}
