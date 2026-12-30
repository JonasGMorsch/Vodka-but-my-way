// CS_IrradianceCache_ShadowTrace_WithFar (f607780aa8e502d0) by hand: is the sun seen from a probe: the near scene, then the far one from where the ray leaves its sphere.
// The shape is PengVIn's (GPL-3.0-or-later, crates/pengvin-gpu/src/d3d12x/probe_shadow.comp); inputs and edge cases are the title's as our translation has them.
cbuffer UserData : register(b0) { uint4 user[5]; };
ByteAddressBuffer lists : register(t252, space1);
ByteAddressBuffer shifts : register(t253, space1);
RaytracingAccelerationStructure nearScene : register(t248, space1);
RaytracingAccelerationStructure farScene : register(t249, space1);
static const uint LAST = 134217727u, NONE = 999999u, HEAP = 606783u;
uint entry(uint base, uint at) { return lists.Load(((base + at) >> 5) * 4); }

[WaveSize(32)]
[numthreads(32, 1, 1)]
void main(uint3 group : SV_GroupID)
{
    uint scene = user[1].x, pass_ = user[1].y, mode = user[1].z;
    uint t = ((group.x + user[3].x) << 5) | WaveGetLaneIndex();
    Buffer<float4> counts = ResourceDescriptorHeap[min(entry(pass_, 64), NONE)];
    if (t >= asuint(counts[min(mode, LAST)].x)) return;
    uint e = entry(pass_, 224), base = (e >> 31) ? e << 4 : 0;
    ByteAddressBuffer params = ResourceDescriptorHeap[min((e >> 31) ? HEAP : e, NONE)];
    uint bricks = params.Load(base + 20);
    float extent = asfloat(params.Load(base + 68));
    Buffer<float4> indices = ResourceDescriptorHeap[min(entry(pass_, mode == 16 ? 160 : 0), NONE)];
    uint index = asuint(indices[min(t, LAST)].x), cascade = index >> 29, probe = index & 0xfffffff;
    if (mode == 16) { uint by = max(bricks, 1); cascade = index / by; probe = index - cascade * by; }
    uint g = entry(scene, 640), shift = shifts.Load(min(g, 2097151u) * 4);
    ByteAddressBuffer grid = ResourceDescriptorHeap[min(g, NONE)];
    uint2 cells = max(grid.Load2(shift + 1420), 1);
    uint column = probe / cells.y;
    float3 c = float3(uint3(column / cells.x, column % cells.x, probe % cells.y)) + 0.5;
    float2 inv = 1.0 / float2(cells);
    float4 brick = asfloat(grid.Load4(shift + 1428 + 16 * cascade));
    float tall = asfloat(grid.Load(shift + 1520 + 16 * cascade)), radius = asfloat(0x3f333333u) * asfloat(grid.Load(shift + 1992));
    float3 origin = mad(float3(brick.ww, tall), mad(c * inv.xxy, 2.0, -1.0), brick.xyz);
    uint l = entry(pass_, 32), lshift = shifts.Load(min(l, 2097151u) * 4);
    ByteAddressBuffer light = ResourceDescriptorHeap[min(l, NONE)];
    RayDesc ray; ray.Origin = origin; ray.TMin = 0; ray.Direction = -asfloat(light.Load3(lshift + 272)); ray.TMax = extent;
    bool sane = !any(isnan(origin)) && !any(isnan(ray.Direction)), hit = false;
    if (sane && extent >= 0)
    {
        RayQuery<RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
        q.TraceRayInline(nearScene, 0, 64, ray);
        while (q.Proceed()) {}
        hit = q.CommittedStatus() == COMMITTED_TRIANGLE_HIT;
    }
    float inside = radius * radius - dot(origin, origin), start = 0;
    if (inside > 0) { float along = dot(origin, ray.Direction); start = max(0.0, sqrt(mad(along, along, inside)) - along); }
    ray.TMax = extent - start;
    if (!hit && sane && ray.TMax > 0)
    {
        ray.Origin = mad(ray.Direction, start, origin);
        RayQuery<RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES | RAY_FLAG_CULL_FRONT_FACING_TRIANGLES> q;
        q.TraceRayInline(farScene, 0, 64, ray);
        while (q.Proceed()) {}
        hit = q.CommittedStatus() == COMMITTED_TRIANGLE_HIT;
    }
    RWBuffer<float4> seen = ResourceDescriptorHeap[min(entry(pass_, 192), NONE)];
    seen[min(cascade * bricks + probe, LAST)] = (hit ? 0.0 : 0.5).xxxx;
}
