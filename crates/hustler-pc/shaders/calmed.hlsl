// The movement of hair, calmed before the upscaler (src/render/calmed.rs).
//
//   dxc -T cs_6_6 -E main -O3 -Fo calmed.dxil calmed.hlsl
//
// Each pixel of hair says how its own strand moves, and the next pixel shows another strand, which swings another way. Here it takes the mean of the hair around
// it, so a lock moves as one. A gap with hair on most sides moves with it. All else is copied, bit for bit.
#define ROOT "RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), RootConstants(num32BitConstants = 4, b0)"

cbuffer C : register(b0) {
    uint first;             // of three views: the movement, the strands' numbers, what is written
    uint width, height;
    int reach;              // pixels to every side
};

[RootSignature(ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= uint2(width, height))) return;
    Texture2D<float2> movement = ResourceDescriptorHeap[first];
    Texture2D<uint2> strands = ResourceDescriptorHeap[first + 1];
    RWTexture2D<float2> to = ResourceDescriptorHeap[first + 2];
    int2 p = int2(id.xy);
    float2 here = movement.Load(int3(p, 0));
    uint around = 0;
    bool is = false;
    for (int b = -1; b <= 1; ++b) {
        for (int a = -1; a <= 1; ++a) {
            // (Outside there is nothing: 0.)
            bool hair = strands.Load(int3(p + int2(a, b), 0)).x != 0;
            if (a == 0 && b == 0) is = hair; else around += hair;
        }
    }
    if (!is && around < 5) {
        to[p] = here;
        return;
    }
    float3 sum = 0;
    float narrow = 2.0 / float(reach * reach);
    for (int y = -reach; y <= reach; ++y) {
        for (int x = -reach; x <= reach; ++x) {
            int2 q = p + int2(x, y);
            if (strands.Load(int3(q, 0)).x == 0) continue;
            float2 v = movement.Load(int3(q, 0));
            // (By its bits: a compiler may take a comparison to be always true.)
            if (any((asuint(v) & 0x7fffffff) >= 0x7f800000)) continue;
            sum += exp(-narrow * float(x * x + y * y)) * float3(v, 1);
        }
    }
    to[p] = sum.z > 0 ? sum.xy / sum.z : here;
}
