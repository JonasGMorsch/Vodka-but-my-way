// CS_GenerateRayBinOffsets (2809db6c31de483d) by hand: the jobs of a tile are written by all 64 lanes together, not by the tile's lane alone.
// The shape is PengVIn's (GPL-3.0-or-later, crates/pengvin-gpu/src/d3d12x/ray_bin_offsets.comp, the form with 64 threads); order, reservations and edge cases are the title's.
cbuffer UserData : register(b0) { uint4 user[2]; };
cbuffer Parameters : register(b128, space1) { uint4 parameters[4096]; };
Buffer<float4> counts : register(t0, space2);
RWBuffer<float4> offsets : register(u2, space2);
RWByteAddressBuffer reserved : register(u0, space2);
RWBuffer<float4> jobs : register(u1, space2);
static const uint LAST = 134217727u;

[WaveSize(64)]
[numthreads(64, 1, 1)]
void main(uint3 group : SV_GroupID)
{
    uint lane = WaveGetLaneIndex(), tile = ((group.x + user[1].z) << 6) + lane;
    bool there = tile < parameters[9].x * parameters[9].y;
    uint page = (tile * parameters[31].y) << 15, at = (user[1].w >> 28) & 12, ray = 0;
    [loop] for (uint bin = 0; bin < 8; bin++)
    {
        uint rays = 0, i = min(tile * 8 + bin, LAST);
        if (there) { rays = asuint(counts[i].x); offsets[i] = asfloat(ray).xxxx; }
        uint count = (rays + 31) >> 5, total = WaveActiveSum(count);
        if (total != 0)
        {
            uint start = 0;
            if (WaveIsFirstLane()) reserved.InterlockedAdd(at, total, start);
            start = WaveReadLaneFirst(start);
            uint mine = start + WavePrefixSum(count), from = page + ray;
            uint together = WaveActiveSum((count + 63) >> 6), alone = WaveActiveMax(count);
            if (alone <= together)
            {
                [loop] for (uint j = 0; j < count; j++) jobs[min(mine + j, LAST)] = asfloat(((from + 32 * j) & LAST) | (j + 1 == count ? rays << 27 : 0)).xxxx;
            }
            else
            {
                uint2 left = WaveActiveBallot(count != 0).xy;
                [loop] while (any(left))
                {
                    uint owner = left.x ? firstbitlow(left.x) : 32 + firstbitlow(left.y);
                    uint first = WaveReadLaneAt(from, owner), job = WaveReadLaneAt(mine, owner), many = WaveReadLaneAt(count, owner), tail = WaveReadLaneAt(rays, owner) << 27;
                    [loop] for (uint j = lane; j < many; j += 64) jobs[min(job + j, LAST)] = asfloat(((first + 32 * j) & LAST) | (j + 1 == many ? tail : 0)).xxxx;
                    if (left.x) left.x &= left.x - 1; else left.y &= left.y - 1;
                }
            }
        }
        ray += rays;
    }
}
