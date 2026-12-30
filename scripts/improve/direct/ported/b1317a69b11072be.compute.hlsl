// CS_VirtualTable_SortJobs (b1317a69b11072be) by hand: a counting sort by the top byte. Each lane reads 16 keys at once; a list of up to 4,096 is read a single time.
// The shape is PengVIn's (GPL-3.0-or-later, crates/pengvin-gpu/src/d3d12x/radix_scatter.comp); inputs and edge cases are the title's as our translation has them.
cbuffer UserData : register(b0) { uint4 user[3]; };
Buffer<float4> source : register(t0, space2);
RWBuffer<float4> counter : register(u1, space2);
RWBuffer<float4> target : register(u0, space2);
groupshared uint bucket[256];
groupshared uint wave[8];
#ifndef AHEAD
#define AHEAD 16
#endif
static const uint LAST = 134217727u;
static uint keys[AHEAD];
void ahead(uint first) { [unroll] for (uint k = 0; k < AHEAD; k++) keys[k] = asuint(source[min(first + 256 * k, LAST)].x); }

[WaveSize(32)]
[numthreads(256, 1, 1)]
void main(uint3 group : SV_GroupID, uint index : SV_GroupIndex)
{
    if (group.x + user[2].z != 0) return;
    uint lane = WaveGetLaneIndex(), w = WaveReadLaneFirst(index) >> 5, t = (w << 5) + lane;
    uint count = WaveReadLaneFirst(asuint(counter[min(user[1].z, LAST)].x));
    bucket[t] = 0;
    GroupMemoryBarrierWithGroupSync();
    uint i, k;
    [loop] for (i = t; i < count; i += 256 * AHEAD)
    {
        ahead(i);
        [unroll] for (k = 0; k < AHEAD; k++) if (i + 256 * k < count) InterlockedAdd(bucket[keys[k] >> 24], 1u);
    }
    GroupMemoryBarrierWithGroupSync();
    uint n = bucket[t], before = WavePrefixSum(n), all_ = WaveActiveSum(n);
    if (lane == 0) wave[w] = all_;
    GroupMemoryBarrierWithGroupSync();
    uint start = WaveActiveSum(lane < w ? wave[lane & 7] : 0u);
    bucket[t] = start + before;
    GroupMemoryBarrierWithGroupSync();
    [loop] for (i = t; i < count; i += 256 * AHEAD)
    {
        if (count > 256 * AHEAD) ahead(i);
        uint at[AHEAD];
        [unroll] for (k = 0; k < AHEAD; k++) { at[k] = 0; if (i + 256 * k < count) InterlockedAdd(bucket[keys[k] >> 24], 1u, at[k]); }
        [unroll] for (k = 0; k < AHEAD; k++) if (i + 256 * k < count) target[min(at[k], LAST)] = asfloat(keys[k]).xxxx;
    }
}
