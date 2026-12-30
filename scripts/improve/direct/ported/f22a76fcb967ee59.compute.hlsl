// CS_ScreenProbes_TraceRays_RayBinning_BVH_Mixed_ShaderBinning_WithFar (f22a76fcb967ee59) by hand: one walk for the closest hit, used for near and far, and one for what is seen.
// The shape is PengVIn's (GPL-3.0-or-later, crates/pengvin-gpu/src/d3d12x/screen_probes.comp, https://git.gtahub.st/Panzanella/PengVIn); inputs, order and edge cases are the
// title's as our translation has them, so that the same rays give the same bits.
cbuffer UserData : register(b0) { uint4 user[5]; };
cbuffer Parameters : register(b128, space1) { uint4 parameters[4096]; };
ByteAddressBuffer table : register(t252, space1);
ByteAddressBuffer camera : register(t128, space1);
RaytracingAccelerationStructure farScene : register(t248, space1);
RaytracingAccelerationStructure nearScene : register(t249, space1);
RaytracingAccelerationStructure seenScene : register(t250, space1);
Buffer<float4> slots : register(t3, space2);
Buffer<float4> codes : register(t2, space2);
ByteAddressBuffer grid : register(t0, space2);
ByteAddressBuffer materials : register(t1, space2);
RWBuffer<float4> coarseCells : register(u3, space2);
RWBuffer<float4> fineCells : register(u1, space2);
RWBuffer<float4> records : register(u2, space2);
RWBuffer<float4> layers : register(u5, space2);
RWBuffer<float4> bins : register(u4, space2);
RWByteAddressBuffer counts : register(u0, space2);

static const float SMALLEST = asfloat(0x00800000u);
static const float BIAS = asfloat(0x38d1b717u);

uint param(uint at) { return parameters[at >> 4][(at >> 2) & 3]; }
float value(uint at) { return asfloat(param(at)); }
uint entry(uint at) { return table.Load((user[1].y >> 5) * 4 + at); }
uint gridBase() { return (user[2].y >> 28) & 12; }
uint materialFlags(uint index) { return materials.Load(index * 116 + ((user[2].y >> 26) & 12)); }

struct Side { float sheet, layer, boundary, water; uint boundaryId, waterId, layerId; };
struct Surface { float t; uint geometry, material, instance, primitive; float2 uv; bool front; };

float3 cascade(float3 p, bool coarse, out uint level)
{
    uint base = gridBase(), levels = grid.Load((coarse ? 1840 : 1836) + base);
    level = 0;
    [loop] for (;;)
    {
        uint at = base + (level << 4);
        float4 m = asfloat(grid.Load4((coarse ? 1588 : 1200) + at));
        float z = asfloat(grid.Load((coarse ? 1680 : 1292) + at));
        float3 c = mad(float3(m.ww, z), p, m.xyz);
        bool past = coarse ? any(abs(c) >= 1.0) : any(abs(c) > 1.0);
        if (!past || level >= levels - 1) return c;
        level++;
    }
}

void mark(float3 p, float3 dir, bool coarse)
{
    uint level;
    float3 c = cascade(p, coarse, level);
    if (any(abs(c) > 1.0)) return;
    uint3 size = grid.Load2((coarse ? 1420 : 1032) + gridBase()).xxy;
    float3 uvw = mad(c, 0.5, 0.5);
    int3 low = int3(mad(float3(size), uvw, -0.5));
    float3 delta = 0.5 - float3(size) * uvw;
    float best = 0.0;
    uint chosen = ~0u, word = param(0x74);
    [loop] for (uint i = 0; i < 8; i++)
    {
        int3 cell = low + int3((i >> 2) & 1, (i >> 1) & 1, i & 1);
        if (any(uint3(cell) >= size)) continue;
        float3 to = delta + float3(cell);
        to *= rsqrt(max(mad(to.z, to.z, mad(to.x, to.x, to.y * to.y)), SMALLEST));
        float score = saturate(mad(to.z, -dir.z, mad(-dir.x, to.x, -dir.y * to.y)));
        if (!(score > best)) continue;
        uint index = cell.z + size.z * (cell.y + size.y * (cell.x + size.x * level));
        if (coarse) { chosen = index; best = score; }
        else fineCells[index] = asfloat(word).xxxx;
    }
    if (coarse && chosen != ~0u) coarseCells[chosen] = asfloat(64u).xxxx;
}

float reach(float3 origin, uint flags)
{
    if (flags & 8)
    {
        uint level;
        float3 uvw = mad(cascade(origin, false, level), 0.5, 0.5);
        if (all(uvw >= 0.0) && all(uvw <= 1.0))
        {
            uint base = gridBase();
            float all_ = 3.46410155 * value(0xa0) * asfloat(grid.Load(1052 + (level << 4) + base));
            return all_ == 0.0 ? 0.0 : all_ * (1.0 / float(grid.Load(1032 + base)));
        }
    }
    return value(0xa4);
}

// phase 0: outside of the near scene, all in the far one. 1: the near scene. 2: the far one behind it.
bool closest(uint phase, float3 origin, float3 dir, float extent, inout Side side, inout Surface hit)
{
    RayQuery<RAY_FLAG_CULL_BACK_FACING_TRIANGLES | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc ray; ray.Origin = origin; ray.TMin = 0.0; ray.Direction = dir; ray.TMax = extent;
    if (phase == 1) q.TraceRayInline(nearScene, 0, 218, ray); else q.TraceRayInline(farScene, 0, 218, ray);
    while (q.Proceed())
    {
        float t = q.CandidateTriangleRayT();
        uint material = (q.CandidateInstanceContributionToHitGroupIndex() & 0xffffff) + (q.CandidateGeometryIndex() & 0xffffff);
        uint flags = materialFlags(material);
        if ((flags & 0x3fa00) == 0) { q.CommitNonOpaqueTriangleHit(); continue; }
        uint id = q.CandidateInstanceID() & 1023;
        if (flags & 0x1000) { if (phase != 0) side.sheet = min(side.sheet, t); }
        else if (flags & 0x800) { if (phase != 0 && t < side.boundary) { side.boundary = t; side.boundaryId = id + 1; } }
        else if (flags & 0x3c000)
        {
            if (phase == 1)
            {
                side.layerId |= (flags & 0x20000) << 14;
                if (t < side.layer)
                {
                    side.layer = t;
                    if ((flags & 0x20000) == 0) side.layerId = (side.layerId & 0x80000000) | material | ((q.CandidatePrimitiveIndex() << 15) & 0x7fff8000) | 0x4000;
                }
            }
        }
        else if (flags & 0x200) { if (phase != 2 && t < side.water) { side.water = t; side.waterId = id; } }
        else q.CommitNonOpaqueTriangleHit();
    }
    if (q.CommittedStatus() != COMMITTED_TRIANGLE_HIT) return false;
    hit.t = q.CommittedRayT();
    hit.front = q.CommittedTriangleFrontFace();
    hit.geometry = q.CommittedGeometryIndex() & 0xffffff;
    hit.uv = q.CommittedTriangleBarycentrics();
    hit.material = (q.CommittedInstanceContributionToHitGroupIndex() & 0xffffff) + hit.geometry;
    hit.instance = q.CommittedInstanceIndex() & 65535;
    hit.primitive = q.CommittedPrimitiveIndex();
    return true;
}

bool seen(float3 origin, float3 dir, float at, out bool inside)
{
    inside = false;
    RayQuery<RAY_FLAG_FORCE_NON_OPAQUE | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc ray; ray.Origin = origin; ray.TMin = 0.0; ray.Direction = dir; ray.TMax = 10000.0;
    q.TraceRayInline(seenScene, 0, 255, ray);
    float front = 10000.0;
    while (q.Proceed())
    {
        if (q.CandidateTriangleFrontFace()) front = min(front, q.CandidateTriangleRayT());
        else q.CommitNonOpaqueTriangleHit();
    }
    if (q.CommittedStatus() != COMMITTED_TRIANGLE_HIT) return false;
    float back = q.CommittedRayT(), delta = value(0x1cc);
    inside = back >= at - value(0x1ec);
    return (at + delta > front && at - delta < back) || (back < front && inside);
}

uint trace(uint probe, uint ray)
{
    uint id = probe * 128 + ray, where = entry(28), base = (where >> 26) & 12, heap = where & 0xfffffff;
    if (int(where) < 0) { heap = 606783; base = where << 4; }
    ByteAddressBuffer probes = ResourceDescriptorHeap[min(heap, 999999)];
    uint3 info = probes.Load3(min(probe * 12, 2147483584u - base) + base);
    uint code = asuint(codes[id].x);
    float depth = asfloat(info.y);

    Surface h; h.t = -1.0; h.geometry = ~0u; h.material = ~0u; h.instance = ~0u; h.primitive = ~0u; h.uv = 0.0; h.front = false;
    bool hit = false, distant = false, visible = false, sheet = false;
    uint bin = 65535, water = 31, boundary = 0, layer = 0;
    if (depth >= 0.0 && code <= 0x3fffffff)
    {
        uint flags = info.x >> 26, view = (user[2].y & 3) << 2;
        // where the probe stands
        float2 scale = asfloat(camera.Load2(76 + view)), centre = float2(info.x & 8191, (info.x >> 13) & 8191) + 0.5;
        float x = mad(scale.x + scale.x, centre.x, -1.0), y = mad(-(scale.y + scale.y), centre.y, 1.0);
        float3 r0 = asfloat(camera.Load3(16 + view)), r1 = asfloat(camera.Load3(28 + view)), r2 = asfloat(camera.Load3(40 + view));
        float3 p = float3(mad(r0.x, x, mad(y, r0.y, r0.z)), mad(r1.x, x, mad(y, r1.y, r1.z)), mad(r2.x, x, mad(y, r2.y, r2.z))) * depth;
        // the ray's direction
        float2 square = mad(asfloat(0x39800400u), float2(code & 8191, (code >> 13) & 8191), -1.0);
        float up = 1.0 - abs(square.x) - abs(square.y), r = 1.0 - abs(up);
        float phi = r != 0.0 ? asfloat(0x3f490fdbu) * mad(abs(square.y) - abs(square.x), 1.0 / r, 1.0) : 0.0;
        float turns = mad(phi, asfloat(0x3e22f983u), -trunc(asfloat(0x3e22f983u) * phi));
        float angle = (turns - round(turns)) * asfloat(0x40c90fdbu), wide = sqrt(mad(-r, r, 2.0)) * r;
        float3 dir = float3((0.0 > square.x ? -abs(cos(angle)) : abs(cos(angle))) * wide, (0.0 > square.y ? -abs(sin(angle)) : abs(sin(angle))) * wide, 0.0 > up ? -abs(mad(-r, r, 1.0)) : abs(mad(-r, r, 1.0)));
        // how far from the surface it starts
        bool check = (flags & 4) == 0, partial = (info.z & 0x7000000) == 0x3000000 && check;
        float offset = 0.0;
        if (partial)
        {
            Buffer<float4> lengths = ResourceDescriptorHeap[min(entry(16) & 0xfffffff, 999999)];
            float l = lengths[id].x;
            float4 ramp = asfloat(parameters[17]);
            offset = min(mad(ramp.y - ramp.x, saturate(mad(l, ramp.z, ramp.w)), ramp.x), l);
        }
        if (ray > 119 && (flags & 1)) offset = partial ? asfloat(0x3da3d70au) : asfloat(0x3ca3d70au);
        float3 back = 0.0;
        if (offset == 0.0) back = p * rsqrt(max(mad(p.z, p.z, mad(p.x, p.x, p.y * p.y)), SMALLEST)) * -value(0x64);
        float3 origin = mad(offset, dir, p) + back;

        float tmax = reach(origin, flags);
        if (!(0.0 <= tmax)) tmax = 10000.0;
        float radius = asfloat(grid.Load(1992 + gridBase()));
        bool outside = sqrt(mad(origin.z, origin.z, mad(origin.y, origin.y, origin.x * origin.x))) > abs(radius);
        bool usable = all(isfinite(origin)) && all(isfinite(dir));
        if (usable)
        {
            Side side; side.sheet = side.layer = side.boundary = side.water = 10000.0; side.boundaryId = 0; side.waterId = 31; side.layerId = 0;
            float3 start = mad(BIAS, dir, origin), from = start;
            float extent = tmax, step = 0.0;
            uint phase = outside ? 0 : 1;
            // one walk in the code for both scenes
            [loop] for (;;)
            {
                hit = closest(phase, from, dir, extent, side, h);
                if (phase != 2)
                {
                    float end = hit ? h.t : extent;
                    if (side.water <= end) water = side.waterId;
                    if (phase == 1 && side.layer < end) layer = side.layerId;
                }
                if (hit || phase != 1) break;
                if (!(radius <= 0.0))
                {
                    float along = mad(start.z, dir.z, mad(start.x, dir.x, start.y * dir.y));
                    float square2 = mad(start.z, start.z, mad(start.x, start.x, start.y * start.y));
                    step = sqrt(mad(along, along, mad(radius, radius, -square2))) - along;
                }
                float left = tmax - step;
                if (!(0.0 < left)) break;
                extent = left; from = mad(step, dir, start); phase = 2;
            }
            distant = phase != 1;
            float t = hit ? h.t : extent;
            if (!outside)
            {
                sheet = side.sheet <= t;
                if (hit && side.boundary <= t) boundary = side.boundaryId;
            }
            else if (!hit) distant = false;
            if (hit) h.t = (BIAS + step) + t;
            if (!outside && param(0x78) == 0)
            {   // the title's switch: a hit without a surface
                hit = true; boundary = 0; h.t = -1.0; h.front = false; h.geometry = 1023; h.instance = ~0u; h.primitive = ~0u;
            }
            else if (!hit) distant = false;
        }
        bool bare = !hit || h.geometry == 1023;
        if (check && (bare || !distant) && !any(isnan(origin)) && !any(isnan(dir)))
        {
            bool inside;
            visible = seen(origin, dir, bare ? 0.001 : h.t, inside);
            if (bare) sheet = visible && inside;
        }
        if (bare) bin = param(0x4c);
        else
        {
            uint index = h.material & 0x3fff;
            if (materialFlags(index) < 0xffc00000) bin = index;
        }
        if (hit)
        {
            float3 impact = mad(h.t, dir, origin);
            mark(mad(-0.25, dir, impact), dir, true);
            h.t += offset;
            if (depth < 32.0 && h.t <= value(0xa0)) mark(impact, dir, false);
        }
    }
    uint2 uv = uint2(2047.0 * h.uv);
    uint a = (water << 27) | (sheet ? 0x8000 : 0) | (uv.y << 16) | (f32tof16(h.t) & 32767);
    uint b = (h.instance << 17) | ((boundary << 10) & 130048) | (h.geometry & 1023);
    uint c = (hit ? 0x80000000 : 0) | (h.front ? 0x40000000 : 0) | (distant ? 0x20000000 : 0) | (visible ? 0x10000000 : 0) | ((h.primitive << 11) & 268433408) | uv.x;
    records[id * 3] = asfloat(a).xxxx;
    records[id * 3 + 1] = asfloat(b).xxxx;
    records[id * 3 + 2] = asfloat(c).xxxx;
    layers[id] = asfloat(layer).xxxx;
    if (bin != 65535) bins[id] = asfloat(bin).xxxx;
    return bin;
}

[WaveSize(32)]
[numthreads(32, 1, 1)]
void main(uint group : SV_GroupID)
{
    uint lane = WaveGetLaneIndex() & 31, bin = 65535;
    Buffer<float4> headers = ResourceDescriptorHeap[min(entry(8) & 0xfffffff, 999999)];
    uint header = asuint(headers[group + user[2].x].x);
    if (lane <= (header >> 27) - 1)
    {
        uint slot = asuint(slots[(header & 134217727) + lane].x);
        bin = trace(slot & 65535, slot >> 16);
    }
    // the first lane's bin takes one add for all of its lanes, the others add their own
    if (bin == 65535) return;
    uint first = WaveReadLaneFirst(bin), base = (user[2].y >> 24) & 12;
    bool same = bin == first;
    uint many = WaveActiveCountBits(same);
    if (!same) counts.InterlockedAdd(bin * 4 + base, 1);
    else if (WaveIsFirstLane()) counts.InterlockedAdd(bin * 4 + base, many);
}
