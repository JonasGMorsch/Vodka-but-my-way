// The movement of hair, calmed before the upscaler (src/render/calmed.rs).
//
//   dxc -T cs_6_6 -E main -O3 -Fo calmed.dxil calmed.hlsl
//
// Each pixel of hair says how its own strand moves, and the next pixel shows another strand, which swings another way. Here it takes the mean of the hair around
// it, so a lock moves as one. A gap with hair on most sides moves with it. All else is copied, bit for bit.
//
// The mean is a Gauss, so it is taken sideways first and then down: the pixels around a group of 8 x 8 are read once for all of it. A group with no hair near
// reads its own only.
#define ROOT "RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), RootConstants(num32BitConstants = 4, b0)"

cbuffer C : register(b0) {
    uint first;             // of three views: the movement, the strands' numbers, what is written
    uint width, height;
    int reach;              // pixels to every side
};

static const int MOST = 6, SIDE = 8 + 2 * MOST;
groupshared float3 seen[SIDE * SIDE];   // the movement around the group, where it is hair and a number; z: 1 there
groupshared float3 rows[8 * SIDE];      // that, gathered sideways for each column of the group
groupshared uint any_hair;

float weight(int d) { return exp(-2.0 / float(reach * reach) * float(d * d)); }

[RootSignature(ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 group : SV_GroupID, uint3 id : SV_DispatchThreadID, uint3 own : SV_GroupThreadID, uint n : SV_GroupIndex) {
    Texture2D<float2> movement = ResourceDescriptorHeap[first];
    Texture2D<uint2> strands = ResourceDescriptorHeap[first + 1];
    RWTexture2D<float2> to = ResourceDescriptorHeap[first + 2];
    int2 p = int2(id.xy);
    bool inside = all(id.xy < uint2(width, height));
    float2 here = movement.Load(int3(p, 0));
    // (Outside there is nothing: 0.)
    bool is = strands.Load(int3(p, 0)).x != 0;
    uint around = 0;
    for (int b = -1; b <= 1; ++b) {
        for (int a = -1; a <= 1; ++a) {
            if (a != 0 || b != 0) around += strands.Load(int3(p + int2(a, b), 0)).x != 0;
        }
    }
    bool wanted = inside && (is || around >= 5);
    if (n == 0) any_hair = 0;
    GroupMemoryBarrierWithGroupSync();
    if (wanted) InterlockedOr(any_hair, 1);
    GroupMemoryBarrierWithGroupSync();
    if (any_hair == 0) {
        if (inside) to[p] = here;
        return;
    }

    int2 corner = int2(group.xy) * 8 - MOST;
    for (uint i = n; i < SIDE * SIDE; i += 64) {
        int2 q = corner + int2(i % SIDE, i / SIDE);
        float2 v = movement.Load(int3(q, 0));
        // (By its bits: a compiler may take a comparison to be always true.)
        bool sound = all((asuint(v) & 0x7fffffff) < 0x7f800000);
        seen[i] = sound && strands.Load(int3(q, 0)).x != 0 ? float3(v, 1) : 0;
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint c = n; c < 8 * SIDE; c += 64) {
        int at = c / 8 * SIDE + c % 8 + MOST;
        float3 sum = seen[at];
        for (int d = 1; d <= reach; ++d) sum += weight(d) * (seen[at - d] + seen[at + d]);
        rows[c] = sum;
    }
    GroupMemoryBarrierWithGroupSync();

    if (!inside) return;
    if (!wanted) {
        to[p] = here;
        return;
    }
    int at = (int(own.y) + MOST) * 8 + own.x;
    float3 sum = rows[at];
    for (int d = 1; d <= reach; ++d) sum += weight(d) * (rows[at - 8 * d] + rows[at + 8 * d]);
    to[p] = sum.z > 0 ? sum.xy / sum.z : here;
}
