// CS_RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar (6d7fe7745ab9c6d8) by hand: one ray query and one candidate test in place of seven.
// The shape is PengVIn's exact form (GPL-3.0-or-later, crates/pengvin-gpu/src/d3d12x/ray_binning.comp, https://git.gtahub.st/Panzanella/PengVIn); inputs, order and edge cases are the
// title's as our translation has them, so that the same rays give the same bits. SPDX-License-Identifier: GPL-3.0-or-later
cbuffer UserData : register(b0) { uint4 user[6]; };
cbuffer Settings : register(b128, space1) { uint4 settings[4096]; };
cbuffer Frame : register(b129, space1) { uint4 frame[4096]; };
cbuffer Sky : register(b130, space1) { uint4 sky[4096]; };
SamplerState cutouts : register(s0);
SamplerState points : register(s1);
ByteAddressBuffer table : register(t252, space1);
ByteAddressBuffer camera : register(t128, space1);
ByteAddressBuffer water : register(t129, space1);
ByteAddressBuffer kinds : register(t255, space1);
ByteAddressBuffer shifts : register(t253, space1);
RaytracingAccelerationStructure farScene : register(t248, space1);
RaytracingAccelerationStructure nearScene : register(t249, space1);
RaytracingAccelerationStructure seenScene : register(t250, space1);
ByteAddressBuffer materials : register(t0, space2);
ByteAddressBuffer grid : register(t1, space2);
ByteAddressBuffer planes : register(t2, space2);
ByteAddressBuffer wants : register(t3, space2);
ByteAddressBuffer farObjects : register(t4, space2);
Texture2D<float4> motion : register(t5, space2);
Texture2D<float4> depthB : register(t6, space2);
Texture2D<float4> depthNow : register(t7, space2);
Texture2D<float4> depthA : register(t8, space2);
Buffer<float4> rays : register(t9, space2);
Texture2D<float4> normals : register(t10, space2);
Texture2D<float4> depths : register(t11, space2);
RWByteAddressBuffer countsA : register(u0, space2);
RWByteAddressBuffer countsB : register(u1, space2);
RWByteAddressBuffer feedback : register(u2, space2);
RWBuffer<float4> records : register(u3, space2);
RWBuffer<float4> cells : register(u4, space2);
RWTexture2D<float4> distances : register(u5, space2);
RWTexture2D<float4> binsOut : register(u6, space2);
RWBuffer<float4> layers : register(u7, space2);
RWByteAddressBuffer farCopies : register(u248, space1);
RWByteAddressBuffer nearCopies : register(u249, space1);
RWByteAddressBuffer pool : register(u254, space1);

#define NONE 65535u
#define FAR 10000.0

uint side(uint shift) { return (user[3].y >> shift) & 12; }
uint cam(uint at) { return at + ((user[3].y & 3) << 2); }
uint entry(uint at) { return table.Load(((user[1].y >> 5) << 2) + at) & 0xfffffff; }
float legacy(float a, float b) { return a == 0.0 || b == 0.0 ? 0.0 : a * b; }
float3 unit(float3 v) { return v * rsqrt(v.z * v.z + (v.x * v.x + v.y * v.y)); }

// a buffer of the title's, named by a word of a record
struct View { uint slot, shift; bool there; };
View view(uint word)
{
    View v; v.slot = min(word & 134217727, 606782);
    uint kind = kinds.Load(v.slot << 2) & 1073741823;
    v.shift = shifts.Load(v.slot << 2); v.there = kind != 0 && kind != 1073741823;
    return v;
}
uint place(View v, uint at) { return min(at, 2147483584u - v.shift) + v.shift; }
uint load1(View v, uint at) { if (!v.there) return 0; ByteAddressBuffer b = ResourceDescriptorHeap[NonUniformResourceIndex(v.slot)]; return b.Load(place(v, at)); }
uint2 load2(View v, uint at) { if (!v.there) return 0; ByteAddressBuffer b = ResourceDescriptorHeap[NonUniformResourceIndex(v.slot)]; return b.Load2(place(v, at)); }

float3 decode(uint packed)
{
    float x = asfloat(0x39800801u) * float(packed & 4095) * 2.0 + -1.0, y = asfloat(0x39800801u) * float((packed >> 12) & 4095) * 2.0 + -1.0;
    float z = 1.0 - abs(x) - abs(y), s = saturate(-z);
    return unit(float3(x + (x >= 0.0 ? -s : s), y + (y >= 0.0 ? -s : s), z));
}

uint3 corners(View indices, uint primitive)
{
    uint2 head = load2(indices, 0);
    uint runs = ((head.x << 4) & 2097136) | 12, run = load1(indices, (primitive << 2) + runs);
    uint2 part = load2(indices, 12 + ((run >> 17) & 32752));
    uint start = runs + (head.y << 2) + ((((part.x << 2) & 65536) | (part.y & 65535)) << 1);
    uint3 at = start + (uint3(run << 1, run >> 6, run >> 13) & 254), out_;
    [unroll] for (uint c = 0; c < 3; c++) { uint both = load1(indices, at[c] & 0x7ffffffc); out_[c] = (at[c] & 2) != 0 ? both >> 16 : both & 65535; }
    return out_;
}

// small: 10 bits which water, 11 bits which boundary, from 21 on how many cut-outs may still be looked at
struct Side { uint small, layer; float waterT, regionT, boundT, layerT; };

// Is this candidate a hit? If not, it may leave its mark. phase 0: outside of the near scene, all in the far one. 1: the near scene. 2: the far one behind it.
bool kept(uint phase, bool third, inout Side s, uint id, uint contribution, uint geometry, uint primitive, float t, float2 uv, float spread)
{
    uint record = ((contribution & 16383) + geometry) * 116, base = side(28);
    uint material = (contribution & (third ? 16777215 : 16383)) + geometry;
    uint flags = materials.Load(min(material * 116 + base, 2147483584u));
    bool wet = (flags & 512) != 0;
    if ((flags & (third ? 0x3d800 : 0x3c800)) != 0 && (third || !wet))
    {
        if (phase == 0) return false;
        if (third && (flags & 4096) != 0) s.regionT = min(s.regionT, t);
        else if (flags & 2048) { if (t < s.boundT) { s.boundT = t; s.small = (s.small & 0xffe003ff) | (((id & 1023) + 1) << 10); } }
        else if (phase == 1)
        {
            s.layer |= (flags & 0x20000) << 14;
            if (t < s.layerT)
            {
                s.layerT = t;
                if ((flags & 0x20000) == 0) s.layer = (s.layer & 0x80000000) | material | ((primitive << 15) & 0x7fff8000) | 16384;
            }
        }
        return false;
    }
    if (wet) { if (phase != 2 && t < s.waterT) { s.waterT = t; s.small = (s.small & ~1023u) | (id & 1023); } return false; }
    if (s.small < 0x200000 || (third && (id & 0x800000) == 0)) return true;

    uint4 head = materials.Load4(record + 4 + base);
    uint3 at = corners(view(head.z), primitive);
    if (head.x & 64) at = at.zyx;
    View uvs = view(head.w);
    uint form = load1(uvs, 12);
    at = at * ((form >> 3) & 60) + ((form >> 7) & 33554428);
    float2 a, b, c;
    if ((form & 15) == 2) { a = asfloat(load2(uvs, at.x)); b = asfloat(load2(uvs, at.y)); c = asfloat(load2(uvs, at.z)); }
    else
    {
        float scale = asfloat(load1(uvs, 124));
        float2 q[3];
        [unroll] for (uint k = 0; k < 3; k++) { uint w = load1(uvs, at[k]); q[k] = scale * max(float2(int(w << 16) >> 16, int(w) >> 16) / 32767.0, -1.0); }
        a = q[0]; b = q[1]; c = q[2];
    }
    float4 placing = asfloat(materials.Load4(record + 68 + base));
    float2 coord = placing.xy * (uv.y * c + ((1.0 - uv.x - uv.y) * a + uv.x * b)) + placing.zw;
    uint image = min(materials.Load(record + 52 + base) & 134217727, 606782);
    Texture2D<float4> tex = ResourceDescriptorHeap[NonUniformResourceIndex(image)];
    bool coarse = third && (materials.Load(record + base) & 7) == 3;
    float lod = 3.0;
    if (!coarse)
    {
        uint wide, high, levels; tex.GetDimensions(0, wide, high, levels);
        float least = min(float(int(((wide - 1) & 65535) + 1)), float(int(((high - 1) & 65535) + 1))), cone = spread * t;
        lod = min(max(0.0, 7.0 + log2(cone + cone)), max(0.0, -5.0 + (-1.0 + log2(least))));
    }
    float alpha = tex.SampleLevel(cutouts, coord, lod).w, threshold = third ? asfloat(0x3dcccccdu) : asfloat(materials.Load(record + 84 + base));
    if (threshold <= alpha) return true;
    s.small = coarse ? s.small & 0x1fffff : s.small - 0x200000;
    return false;
}

// The probes' cell that lies most in the direction `to` from p is marked.
void mark(float3 p, float3 to)
{
    uint base = side(26), level = 0;
    float3 c;
    [loop] for (;;)
    {
        uint at = base + (level << 4);
        float4 m = asfloat(grid.Load4(1588 + at));
        c = mad(float3(m.ww, asfloat(grid.Load(1680 + at))), p, m.xyz);
        if (!any(abs(c) >= 1.0) || !(grid.Load(1840 + base) - 1 > level)) break;
        level++;
    }
    if (any(abs(c) > 1.0)) return;
    uint3 size = grid.Load2(1420 + base).xxy;
    float3 uvw = mad(c, 0.5, 0.5), part = 0.5 - float3(size) * uvw;
    int3 low = int3(mad(float3(size), uvw, -0.5)), chosen = -1;
    float best = 0.0;
    [loop] for (uint i = 0; i < 8; i++)
    {
        int3 cell = low + int3((i >> 2) & 1, (i >> 1) & 1, i & 1);
        if (any(uint3(cell) >= size) || any(cell < 0)) continue;
        float3 d = part + float3(cell);
        d *= rsqrt(mad(d.z, d.z, mad(d.x, d.x, d.y * d.y)));
        float w = saturate(mad(d.z, to.z, mad(to.x, d.x, to.y * d.y)));
        if (w > best) { best = w; chosen = cell; }
    }
    if (chosen.x != -1) cells[min(chosen.z + size.z * (chosen.y + size.x * (chosen.x + size.x * level)), 134217727u)] = asfloat(64u).xxxx;
}

float random(uint2 pixel, uint seed)
{
    uint a = 12616645 * (pixel.x & 0xffffff) + 1013904223, b = 12616645 * (pixel.y & 0xffffff) + 1013904223, c = 1013904223 + seed * 12616645, s = c & 0xffffff;
    uint x = (b & 0xffffff) * s + a, y = (x & 0xffffff) * s + b, z = (x & 0xffffff) * (y & 0xffffff) + c;
    return asfloat(0x33800000u) * float(((((y >> 12) ^ y) & 0xffffff) * (((z >> 12) ^ z) & 0xffffff) + ((x >> 12) ^ x)) & 0xffffff);
}

float3 colour(uint w, float scale)
{
    float e = legacy(exp2(float(int(w >> 27) - 24)), scale);
    return float3(legacy(e, float(w & 510)), legacy(e, float((w >> 9) & 510)), legacy(e, float((w >> 18) & 510))) * float3(w & 1 ? -1.0 : 1.0, w & 512 ? -1.0 : 1.0, w & 0x40000 ? -1.0 : 1.0);
}

uint half_(float v)
{   // to the nearest, ties to even, small ones kept
    uint u = asuint(v) & 0x7fffffff;
    if (u > 0x7f800000) return ((u >> 13) & 1023) | 32256;
    if (u < 0x38800000) return uint(round(asfloat(u + 201326592)));
    uint r = (u + 0xc8000fffu + ((u >> 13) & 1)) >> 13;
    return min(r, 31744);
}

// the place in the larger picture that this pixel stands for in this frame
uint2 spotOf(uint2 pixel)
{
    uint eye = user[1].z, row = min(eye, 2);
    uint2 spot = pixel;
    if (asfloat(settings[row].x) != asfloat(settings[row + 3].x))
    {
        uint2 at = uint2(round(asfloat(settings[eye].zw) * asfloat(settings[eye + 3].xy))) * pixel, jitter = settings[eye + 32].xy;
        uint a = 1013904223 + at.y * 1664525, b = 1013904223 + (a + at.x) * 1664525, c = b * 1664525 + a;
        c ^= c >> 16;
        uint d = (b ^ (b >> 16)) + c * 1664525, e = d * 1664525 + c;
        spot = at + (((uint2(d, e) >> 16 ^ uint2(d, e)) + jitter) & 1);
    }
    return spot;
}

// the way of sight through it, for a depth of one
float3 look(uint2 spot)
{
    float2 texel = asfloat(camera.Load2(cam(76)));
    float x = texel.x * (0.5 + float(spot.x)) * 2.0 + -1.0, y = texel.y * (0.5 + float(spot.y)) * -2.0 + 1.0;
    float3 r0 = asfloat(camera.Load3(cam(16))), r1 = asfloat(camera.Load3(cam(28))), r2 = asfloat(camera.Load3(cam(40)));
    return float3(r0.z + (r0.x * x + r0.y * y), r1.z + (r1.x * x + r1.y * y), r2.z + (r2.x * x + r2.y * y));
}
float3 toEye(float3 sight) { return sight * -rsqrt(sight.z * sight.z + (sight.x * sight.x + sight.y * sight.y)); }

void trace(uint2 pixel, out uint binA, out uint binB)
{
    binA = binB = NONE;
    uint eye = user[1].z, row = min(eye, 2);
    RWTexture2D<uint4> headers = ResourceDescriptorHeap[min(entry(80), 999999)];
    uint head = headers[pixel].x;
    if (head == ~0u || (head & 0x20000000) || !(head & 0x80000000)) return;
    bool first = eye == 0, third = eye == 2, top = (head >> 30) == 3;

    float3 sight = look(spotOf(pixel));
    float3 n = decode(head & 0xffffff), back = toEye(sight);
    float twice = -back.z * n.z + (-back.x * n.x + -(back.y * n.y)); twice += twice;
    float3 dir = -n * twice + -back;
    float depth = depths.Load(int3(pixel, 0)).x;
    float3 position = sight * depth, origin = asfloat(0x3a03126fu) * -position + position;
    bool usable = all(isfinite(origin)) && all(isfinite(dir));

    // how many cut-outs it looks at
    uint word = first ? settings[44].y : eye == 1 ? settings[44].z : settings[44].w;
    bool all_ = !(head & 0x8000000) || !first || top;
    uint2 most = uint2(word & 255, (word >> 8) & 255);
    if (!all_) most = min(most, 1);
    uint limit = uint(ceil((float(most.x) - float(most.y)) * saturate(depth * (1.0 / f16tof32(word >> 16))) + float(most.y)));
    bool tested = limit != 0 && (head & 0x8000000) && (((1u << (eye & 31)) & settings[38].z) & 0x7fffffff) != 0;
    float spread = asfloat(first ? settings[10].w : eye == 1 ? settings[23].x : settings[39].z);
    float radius = asfloat(grid.Load(1992 + side(26)));

    // one walk in the code for all of them
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    Side s; s.small = (tested ? limit << 21 : 0) | 31; s.layer = 0; s.waterT = s.regionT = s.boundT = s.layerT = FAR;
    uint phase = sqrt(origin.z * origin.z + (origin.x * origin.x + origin.y * origin.y)) > abs(radius) ? 0 : 1;
    bool hit = false, region = false, distant = false, present = false, front = false;
    uint mist = 31, layer = 0, geometry = ~0u, material = ~0u, object = ~0u, primitive = ~0u, bound = 0;
    float at = -1.0; float2 uv = 0.0;
    if (usable)
    {
        float step = 0.0, t = FAR;
        RayDesc ray; ray.Origin = origin; ray.TMin = 0.0; ray.Direction = dir; ray.TMax = FAR;
        distant = phase == 0;
        [loop] for (;;)
        {
            if (phase == 1) q.TraceRayInline(nearScene, RAY_FLAG_CULL_BACK_FACING_TRIANGLES, third ? 197 : 213, ray);
            else q.TraceRayInline(farScene, RAY_FLAG_CULL_BACK_FACING_TRIANGLES, third ? 197 : 213, ray);
            while (q.Proceed())
            {
                if (kept(phase, third, s, q.CandidateInstanceID(), q.CandidateInstanceContributionToHitGroupIndex(), q.CandidateGeometryIndex() & 0xffffff, q.CandidatePrimitiveIndex(), q.CandidateTriangleRayT(), q.CandidateTriangleBarycentrics(), spread))
                    q.CommitNonOpaqueTriangleHit();
            }
            hit = q.CommittedStatus() == COMMITTED_TRIANGLE_HIT;
            t = hit ? q.CommittedRayT() : ray.TMax;
            if (phase != 2)
            {
                mist = s.waterT <= t ? s.small & 1023 : 31;
                if (phase == 1) layer = s.layerT < t ? s.layer : 0;
            }
            if (hit || phase != 1) break;
            if (!(radius <= 0.0))
            {
                float along = origin.z * dir.z + (origin.x * dir.x + origin.y * dir.y);
                step = sqrt(along * along + -(-radius * radius + (origin.z * origin.z + (origin.x * origin.x + origin.y * origin.y)))) - along;
            }
            float left = FAR - step;
            if (!(0.0 < left)) break;
            ray.Origin = dir * step + origin; ray.TMax = left; phase = 2; distant = true;
        }
        if (phase != 0) region = (third ? s.regionT : FAR) <= t;
        if (hit)
        {
            present = true; front = q.CommittedTriangleFrontFace(); uv = q.CommittedTriangleBarycentrics(); at = step + t;
            geometry = q.CommittedGeometryIndex() & 0xffffff; material = geometry + (q.CommittedInstanceContributionToHitGroupIndex() & 0xffffff);
            object = q.CommittedInstanceIndex() & 65535; primitive = q.CommittedPrimitiveIndex();
            if (phase != 0 && s.boundT <= t) bound = (s.small >> 10) & 2047;
        }
        else distant = false;
        if (phase != 0 && settings[26].w == 0) { present = true; front = false; geometry = 1023; material = object = primitive = ~0u; bound = 0; at = -1.0; distant = phase == 2; }  // the title's switch: a hit without a surface
    }

    if (!third && mist != 31)
    {
        float height = f16tof32(planes.Load(min(mist << 2, 2147483584u - side(24)) + side(24))), rise = asfloat(frame[12].z) + (height + -origin.z);
        float t = max(asfloat(0x38d1b717u), legacy(rise, dir.z != 0.0 ? 1.0 / dir.z : 0.0));
        mark(mad(t, dir, origin), float3(0.0, 0.0, 1.0));
    }

    bool onScreen = false, visible = false;
    float2 screen = -1.0;
    if (geometry == 1023 || !present) { binB = settings[39].x; at = -1.0; }
    else
    {
        float3 impact = dir * at + origin;
        float4 clip = asfloat(frame[25]) + (asfloat(frame[24]) * impact.z + (asfloat(frame[23]) * impact.y + asfloat(frame[22]) * impact.x));
        float inverse = 1.0 / clip.w;
        screen = float2(clip.x * inverse * 0.5 + 0.5, -clip.y * inverse * 0.5 + 0.5);
        uint seed = settings[24].x;
        uint2 spot = spotOf(pixel);         // (made again: held over the walk these would cost registers)
        float dice = random(spot, seed & 8);
        back = toEye(look(spot));
        bool lucky = !first || asfloat(settings[47].w) > dice;
        if (user[2].y != 0 && lucky && 0.0 < clip.z * inverse && all(saturate(screen) == screen))
        {
            float2 planesOf = asfloat(camera.Load2(cam(8)));
            float4 d = depthNow.Gather(points, screen);
            float deep = planesOf.x * (1.0 / (planesOf.y + 1.0 - min(min(min(d.x, d.y), d.z), d.w)));
            bool fits = abs(-deep + clip.w) < asfloat(0x3dcccccdu) * deep;
            if (dir.z * back.z + (dir.x * back.x + dir.y * back.y) > asfloat(0x3c23d70au) * dice)
            {
                float2 full = asfloat(camera.Load2(cam(68)));
                uint3 m = uint3(255.0 * normals.Load(int3(int2(full * screen), 0)).xyz);
                float3 there = decode((m.z << 16) | (m.y << 8) | m.x);
                fits = fits && 0.0 < dir.z * -there.z + (there.x * -dir.x + -(there.y * dir.y));
            }
            if (fits)
            {
                float2 rim = abs(screen * 2.0 + -1.0);
                fits = max(rim.x, rim.y) < asfloat(0x3dcccccdu) * -random(spot, seed & 7) + (asfloat(settings[eye + 3].z) * -2.0 + 1.0);
            }
            if (fits && first && settings[42].z == 0)
            {
                float2 before = asfloat(camera.Load2(cam(76))) * motion.SampleLevel(points, screen, 0.0).xy + screen;
                if (all(saturate(before) == before))
                {
                    Texture2D<float4> last = ResourceDescriptorHeap[min(entry(32), 999999)];
                    float4 was = abs(last.Gather(points, before)) + asfloat(settings[48].y);
                    float4 off = abs(was - deep) * (1.0 / max(asfloat(0x3727c5acu), was));
                    fits = !(0.125 < min(min(min(off.x, off.y), off.z), off.w));
                }
                else fits = false;
            }
            if (fits)
            {   // the hit's normal, only where it is asked for
                float3 a, b = 0.0, c;
                uint instance = q.CommittedInstanceIndex(), part = q.CommittedGeometryIndex(), copy, count = 0;
                bool got = false;
                if (phase == 1) copy = nearCopies.Load(instance << 2); else copy = farCopies.Load(instance << 2);
                if (copy < 2147418112u && part < (count = pool.Load(copy)))
                {
                    uint triangle_ = pool.Load(min(copy + ((part + 1) << 2), 2147483584u)) + q.CommittedPrimitiveIndex(), place_ = copy + ((count + 2) << 2) + triangle_ * 36;
                    if (triangle_ < pool.Load(min(copy + ((count + 1) << 2), 2147483584u)) && place_ <= 2147483548u)
                    {
                        a = asfloat(pool.Load3(place_)); b = asfloat(pool.Load3(place_ + 12)); c = asfloat(pool.Load3(place_ + 24)); got = true;
                    }
                }
                if (!got)
                {   // no copy: any two sides across the ray
                    float3 o = q.CommittedObjectRayDirection();
                    float l = 0.0 + o.x * o.x + o.y * o.y + o.z * o.z;
                    bool fine = l > 0.0 && l < asfloat(0x7f800000u);
                    o = fine ? o * rsqrt(max(l, asfloat(0x0da24260u))) : 0.0;
                    float sign_ = o.z >= 0.0 ? 1.0 : -1.0, f = -1.0 / (sign_ + o.z), g = o.x * o.y * f;
                    a = float3(1.0 + sign_ * (o.x * o.x * f), sign_ * g, 0.0 - sign_ * o.x); c = float3(g, sign_ + o.y * o.y * f, 0.0 - o.y);
                }
                float3 e = unit(b - a), h = unit(c - a);
                float3 m = unit(float3(e.y * h.z + -(e.z * h.y), e.z * h.x + -(e.x * h.z), e.x * h.y + -(e.y * h.x)));
                float3x4 w = q.CommittedObjectToWorld3x4();
                m = (front ? 1.0 : -1.0) * float3(w[0].z * m.z + (w[0].y * m.y + m.x * w[0].x), w[1].z * m.z + (w[1].y * m.y + m.x * w[1].x), w[2].z * m.z + (w[2].y * m.y + m.x * w[2].x));
                onScreen = 0.1 <= m.z * back.z + (m.x * back.x + m.y * back.y);
            }
        }

        uint own = side(28);
        if (!onScreen)
        {
            uint index = material & 16383;
            uint2 what = materials.Load2(index * 116 + own);
            if (what.x < 0xffc00000)
            {
                bool other = user[2].x == 0 || (top && (settings[44].x & (1u << (eye & 31))) != 0);
                if (other) binB = index; else binA = index;
                if ((what.y & 272) == 0 && ((what.y & 512) | (head & 0x8000000)) != 0)
                {
                    uint nr = ((object & 32767) << 6) + 48, state;
                    if (distant) state = farObjects.Load(nr + side(20));
                    else
                    {
                        uint e = table.Load(((user[1].y >> 5) << 2) + 20);
                        bool title = int(e) < 0;
                        ByteAddressBuffer nearObjects = ResourceDescriptorHeap[min(title ? 606783 : e & 0xfffffff, 999999)];
                        state = nearObjects.Load(min(nr + (title ? e << 4 : (e >> 26) & 12), 2147483584u));
                    }
                    if ((state & 0x40000000) | (what.x & 1))
                    {
                        uint to = (state >> 10) & 8191;
                        feedback.Store2((to << 3) + side(14), uint2(wants.Load(to * 68 + 24 + side(22)), settings[48].z));
                    }
                }
            }
            region = false;
            mark(impact - float3(legacy(0.25, dir.x), legacy(0.25, dir.y), legacy(0.25, dir.z)), -dir);
            if (!distant && !(head & 0x10000000) && (!third || 500.0 > depths.Load(int3(pixel, 0)).x))
            {
                RayDesc ray; ray.Origin = origin; ray.TMin = 0.0; ray.Direction = dir; ray.TMax = FAR;
                q.TraceRayInline(seenScene, RAY_FLAG_FORCE_NON_OPAQUE, 255, ray);
                float nearest = FAR;
                while (q.Proceed())
                {
                    if (q.CandidateTriangleFrontFace()) nearest = min(nearest, q.CandidateTriangleRayT());
                    else q.CommitNonOpaqueTriangleHit();
                }
                if (q.CommittedStatus() == COMMITTED_TRIANGLE_HIT)
                {
                    float t = q.CommittedRayT(); float2 play = asfloat(settings[45].xy);
                    visible = (at - play.x < t && play.x + at > nearest) || (t >= at - play.y && t < nearest);
                }
            }
        }

        if (first)
        {   // the hit's colour
            uint record = (material & 16383) * 116, flags = materials.Load(record + 4 + own);
            float3 c = 0.0;
            if ((flags & 304) == 0)
            {
                uint values = materials.Load(record + 20 + own);
                if ((flags & 8) == 0 && values != 0)
                {
                    uint list = materials.Load(record + 12 + own); uint3 how = materials.Load3(record + 24 + own), where;
                    if (int(how.x) < 0)
                        where = corners(view(list), primitive);
                    else
                    {
                        Buffer<float4> l = ResourceDescriptorHeap[NonUniformResourceIndex(min(list & 134217727, 606782))];
                        uint o = how.x + primitive * 3;
                        where = uint3(asuint(l[min(o, 134217727u)].x), asuint(l[min(o + 1, 134217727u)].x), asuint(l[min(o + 2, 134217727u)].x));
                    }
                    Buffer<float4> v = ResourceDescriptorHeap[NonUniformResourceIndex(min(values & 134217727, 606782))];
                    where = min((where + how.y) * how.z + 1, 134217727u);
                    c = colour(asuint(v[where.z].x), uv.y) + (colour(asuint(v[where.y].x), uv.x) + colour(asuint(v[where.x].x), 1.0 - uv.x - uv.y));
                }
                else c = colour(materials.Load(record + 88 + own), 1.0);
            }
            float3 a = clamp(abs(c), 0.0, 65408.0);
            uint exponent = (asuint(max(max(max(asfloat(0x37800000u), a.x), a.y), a.z)) + 0x7804000) & 0x7f800000;
            uint3 m = asuint(asfloat(exponent) + a);
            uint packed = (m.x & 510) | (c.x >= 0.0 ? 0 : 1) | (c.y >= 0.0 ? 0 : 512) | (c.z >= 0.0 ? 0 : 262144) | (((m.z << 18) | ((exponent << 4) + 0x10000000) | (m.y << 9)) & 0xfffbfc00);
            RWTexture2D<float4> colours = ResourceDescriptorHeap[min(entry(68), 999999)];
            colours[pixel] = asfloat(packed).xxxx;
        }
    }

    distances[pixel] = float4(at, distances[pixel].yzw);
    float line_ = mad(asfloat(settings[row].x), float(pixel.y), float(pixel.x));
    uint to = uint(legacy(3.0, line_));
    if (!onScreen)
    {
        uint a = (uint(legacy(2047.0, uv.y)) << 16) | (mist << 27) | (region ? 32768 : 0) | (half_(at) & 32767);
        uint b = ((bound << 10) & 130048) | (object << 17) | (geometry & 1023);
        uint c = (present ? 0x80000000 : 0) | (front ? 0x40000000 : 0) | uint(legacy(2047.0, uv.x)) | ((primitive << 11) & 268433408) | (distant ? 0x20000000 : 0) | (visible ? 0x10000000 : 0);
        records[min(to, 134217727u)] = asfloat(a).xxxx;
        records[min(to + 1, 134217727u)] = asfloat(b).xxxx;
        records[min(to + 2, 134217727u)] = asfloat(c).xxxx;
        layers[min(uint(line_), 134217727u)] = asfloat(layer).xxxx;
    }
    else
    {   // it is on the screen already: only how deep the water is there
        float level = -1000.0;
        if (int(layer) >= 0)
        {
            if (mist != 31) level = f16tof32(planes.Load(min(mist << 2, 2147483584u - side(24)) + side(24)));
            else if ((head & 0x4000000) && screen.x != -1.0 && screen.y != -1.0)
            {
                float2 full = asfloat(camera.Load2(cam(68)));
                int3 there = int3(uint2(full * screen), 0);
                float a = depthA.Load(there).x, b = depthB.Load(there).x;
                if (!(0.0 < b || 0.0 < a)) level = asfloat(sky[177].y) == -1.0 ? -1000.0 : asfloat(sky[147].x);
                else if (b > a) level = asfloat(water.Load(880 + (user[3].y & 12)));
                else
                {
                    float2 z = asfloat(camera.Load2(cam(8))); float3 r2 = asfloat(camera.Load3(cam(40)));
                    level = mad(legacy(z.x, 1.0 / (z.y + 1.0 - a)), mad(r2.x, mad(screen.x, 2.0, -1.0), mad(mad(screen.y, -2.0, 1.0), r2.y, r2.z)), -asfloat(frame[12].z));
                }
            }
        }
        records[min(to, 134217727u)] = level.xxxx;
        records[min(to + 1, 134217727u)] = 0.0;
        binA = NONE; binB = settings[47].x;
    }
    if (binA != NONE) binsOut[pixel] = asfloat(32768 | binA).xxxx;
    else if (binB != NONE) binsOut[pixel] = asfloat(binB).xxxx;
}

// the first lane's bin takes one add for all of its lanes, the others add their own
void count(RWByteAddressBuffer to, uint bin, uint base)
{
    uint lead = WaveReadLaneFirst(bin);
    bool fits = bin == lead;
    uint many = WaveActiveCountBits(fits);
    if (bin == NONE) return;
    if (!fits) to.InterlockedAdd(min(bin << 2, 2147483584u - base) + base, 1);
    else if (WaveIsFirstLane()) to.InterlockedAdd(min(bin << 2, 2147483584u - base) + base, many);
}

[WaveSize(32)]
[numthreads(32, 1, 1)]
void main(uint group : SV_GroupID)
{
    uint lane = WaveGetLaneIndex() & 31, a = NONE, b = NONE;
    Buffer<float4> groups = ResourceDescriptorHeap[min(entry(8), 999999)];
    uint header = asuint(groups[min(group + user[3].x, 134217727u)].x);
    if (lane <= (header >> 27) - 1)
    {
        uint packed = asuint(rays[min((header & 134217727) + lane, 134217727u)].x);
        trace(uint2(packed & 65535, packed >> 16), a, b);
    }
    count(countsA, a, side(18));
    count(countsB, b, side(16));
}
