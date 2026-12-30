// From PengVIn (GPL-3.0-or-later, crates/pengvin-gpu/src/d3d12x/primary_shade.comp, https://git.gtahub.st/Panzanella/PengVIn), turned into HLSL by tr.py; what it reads is bound as our translation of 2fe078146e7045ff has it.
cbuffer UserData : register(b0) { uint4 user[3]; };
cbuffer C128 : register(b128, space1) { uint4 c128[4096]; };
cbuffer C129 : register(b129, space1) { uint4 c129[4096]; };
cbuffer C130 : register(b130, space1) { uint4 c130[4096]; };
cbuffer C131 : register(b131, space1) { uint4 c131[4096]; };
cbuffer C132 : register(b132, space1) { uint4 c132[4096]; };
cbuffer C133 : register(b133, space1) { uint4 c133[4096]; };
cbuffer C134 : register(b134, space1) { uint4 c134[4096]; };
ByteAddressBuffer tableIndex : register(t252, space1);
ByteAddressBuffer r128 : register(t128, space1);
ByteAddressBuffer r129 : register(t129, space1);
ByteAddressBuffer r130 : register(t130, space1);
ByteAddressBuffer r131 : register(t131, space1);
ByteAddressBuffer r132 : register(t132, space1);
ByteAddressBuffer r133 : register(t133, space1);
ByteAddressBuffer t0 : register(t0, space2);
ByteAddressBuffer t1 : register(t1, space2);
ByteAddressBuffer t2 : register(t2, space2);
ByteAddressBuffer t3 : register(t3, space2);
ByteAddressBuffer t4 : register(t4, space2);
ByteAddressBuffer t5 : register(t5, space2);
ByteAddressBuffer t6 : register(t6, space2);
Buffer<float4> t7 : register(t7, space2);
Texture2D<float4> t8 : register(t8, space2);
Buffer<float4> t9 : register(t9, space2);
Texture3D<uint4> t10 : register(t10, space2);
Buffer<float4> t11 : register(t11, space2);
Texture2D<float4> t12 : register(t12, space2);
Buffer<float4> t13 : register(t13, space2);
Texture2D<float4> t14 : register(t14, space2);
Texture2DArray<float4> t15 : register(t15, space2);
Texture2D<float4> t16 : register(t16, space2);
Texture2D<float4> t17 : register(t17, space2);
Texture2D<float4> t18 : register(t18, space2);
Texture1D<float4> t19 : register(t19, space2);
TextureCube<float4> t20 : register(t20, space2);
TextureCube<float4> t21 : register(t21, space2);
Texture2D<float4> t22 : register(t22, space2);
Texture2DArray<float4> t23 : register(t23, space2);
Texture2D<float4> t24 : register(t24, space2);
Buffer<float4> t25 : register(t25, space2);
Texture2D<float4> t26 : register(t26, space2);
TextureCube<float4> t27 : register(t27, space2);
Texture2D<float4> t28 : register(t28, space2);
Texture2D<float4> t29 : register(t29, space2);
Texture2D<float4> t30 : register(t30, space2);
Texture2D<float4> t31 : register(t31, space2);
Buffer<float4> t32 : register(t32, space2);
Texture2D<float4> t33 : register(t33, space2);
Texture2D<float4> t34 : register(t34, space2);
Texture2D<float4> t35 : register(t35, space2);
Texture2D<float4> t36 : register(t36, space2);
Texture2D<float4> t37 : register(t37, space2);
Texture2D<float4> t38 : register(t38, space2);
Texture2D<float4> t39 : register(t39, space2);
Texture2D<float4> t40 : register(t40, space2);
Texture2D<float4> t41 : register(t41, space2);
Texture2D<float4> t42 : register(t42, space2);
Buffer<float4> t43 : register(t43, space2);
Texture2D<float4> t44 : register(t44, space2);
Texture2DArray<float4> t45 : register(t45, space2);
RWByteAddressBuffer u0 : register(u0, space2);
SamplerState s0 : register(s0); static const uint S_BORDER_LIN_18 = 0;
SamplerState s1 : register(s1); static const uint S_CLAMP_LIN_18 = 1;
SamplerState s2 : register(s2); static const uint S_CLAMP_LIN_14 = 2;
SamplerState s3 : register(s3); static const uint S_CLAMP_POINT_14 = 3;
SamplerComparisonState s4 : register(s4); static const uint S_CMP_CLAMP_18 = 4;
SamplerState s5 : register(s5); static const uint S_WRAP_LIN_18 = 5;
SamplerState s6 : register(s6); static const uint S_WRAP_LIN_14 = 6;
static uint3 groupId, laneId;
#define TSharp uint2
#define Cell uint4
#define Cb uint4
#define Rows uint4
#define Pairs uint4
#define Picked uint2
#define COMPACT [loop]
#define cube_at(d) (d)
uint bitfieldExtract(uint x, int at, int n) { return (x >> uint(at)) & ((1u << uint(n)) - 1u); }
int bitfieldExtract(int x, int at, int n) { return (x << uint(32 - at - n)) >> uint(32 - n); }
float2 unpackHalf2x16(uint x) { return float2(f16tof32(x), f16tof32(x >> 16)); }
uint packHalf2x16(float2 v) { return f32tof16(v.x) | (f32tof16(v.y) << 16); }
float sine_turns(float a) { return sin(a * 6.28318530717958647692); }
float cosine_turns(float a) { return cos(a * 6.28318530717958647692); }
int f2iSat(float a) { return int(a); }
uint f2uSat(float a) { return uint(a); }
float4 graded(Texture2D<float4> t, SamplerState s, float2 uv) { float2 a = QuadReadLaneAt(uv, 0); return t.SampleGrad(s, uv, QuadReadLaneAt(uv, 1) - a, QuadReadLaneAt(uv, 2) - a); }

uint entryOf(uint slot, uint entry) { return tableIndex.Load(((slot == 0 ? user[1].x : user[1].y) >> 5) * 4 + entry * 4); }
uint shifts() { return user[2].x; }
uint raw_u1(uint4 d, uint off)
{
    [forcecase] switch (d.x)
    {
    case 2976: return c128[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 3008: return c129[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 66016: return c130[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 2944: return c131[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 66080: return c132[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 3072: return c133[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 66048: return c134[(off + 0) >> 4][((off + 0) >> 2) & 3];
    case 544: return r128.Load(off + ((shifts() >> 0 << 2) & 12));
    case 736: return r129.Load(off + ((shifts() >> 2 << 2) & 12));
    case 832: return r130.Load(off + ((shifts() >> 4 << 2) & 12));
    case 65568: return r131.Load(off + ((shifts() >> 6 << 2) & 12));
    case 65760: return r132.Load(off + ((shifts() >> 8 << 2) & 12));
    case 1152: return r133.Load(off + ((shifts() >> 10 << 2) & 12));
    case 800: return t0.Load(off + ((shifts() >> 30 << 2) & 12));
    case 0: return t1.Load(off + ((shifts() >> 28 << 2) & 12));
    case 640: return t2.Load(off + ((shifts() >> 26 << 2) & 12));
    case 864: return t3.Load(off + ((shifts() >> 24 << 2) & 12));
    case 256: return t4.Load(off + ((shifts() >> 22 << 2) & 12));
    case 128: return t5.Load(off + ((shifts() >> 20 << 2) & 12));
    case 448: return t6.Load(off + ((shifts() >> 18 << 2) & 12));
    case 192: { uint i = entryOf(0, 6); bool none = int(i) < 0; ByteAddressBuffer b = ResourceDescriptorHeap[min(none ? 606783 : i & 0xfffffff, 999999)]; return b.Load(min(off + (none ? i << 4 : (i >> 26) & 12), 0x7fffffc0)); }
    default: return (uint)0;
    }
}
uint2 raw_u2(uint4 d, uint off)
{
    [forcecase] switch (d.x)
    {
    case 2976: return uint2(c128[(off + 0) >> 4][((off + 0) >> 2) & 3],c128[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 3008: return uint2(c129[(off + 0) >> 4][((off + 0) >> 2) & 3],c129[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 66016: return uint2(c130[(off + 0) >> 4][((off + 0) >> 2) & 3],c130[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 2944: return uint2(c131[(off + 0) >> 4][((off + 0) >> 2) & 3],c131[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 66080: return uint2(c132[(off + 0) >> 4][((off + 0) >> 2) & 3],c132[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 3072: return uint2(c133[(off + 0) >> 4][((off + 0) >> 2) & 3],c133[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 66048: return uint2(c134[(off + 0) >> 4][((off + 0) >> 2) & 3],c134[(off + 4) >> 4][((off + 4) >> 2) & 3]);
    case 544: return r128.Load2(off + ((shifts() >> 0 << 2) & 12));
    case 736: return r129.Load2(off + ((shifts() >> 2 << 2) & 12));
    case 832: return r130.Load2(off + ((shifts() >> 4 << 2) & 12));
    case 65568: return r131.Load2(off + ((shifts() >> 6 << 2) & 12));
    case 65760: return r132.Load2(off + ((shifts() >> 8 << 2) & 12));
    case 1152: return r133.Load2(off + ((shifts() >> 10 << 2) & 12));
    case 800: return t0.Load2(off + ((shifts() >> 30 << 2) & 12));
    case 0: return t1.Load2(off + ((shifts() >> 28 << 2) & 12));
    case 640: return t2.Load2(off + ((shifts() >> 26 << 2) & 12));
    case 864: return t3.Load2(off + ((shifts() >> 24 << 2) & 12));
    case 256: return t4.Load2(off + ((shifts() >> 22 << 2) & 12));
    case 128: return t5.Load2(off + ((shifts() >> 20 << 2) & 12));
    case 448: return t6.Load2(off + ((shifts() >> 18 << 2) & 12));
    case 192: { uint i = entryOf(0, 6); bool none = int(i) < 0; ByteAddressBuffer b = ResourceDescriptorHeap[min(none ? 606783 : i & 0xfffffff, 999999)]; return b.Load2(min(off + (none ? i << 4 : (i >> 26) & 12), 0x7fffffc0)); }
    default: return (uint2)0;
    }
}
uint3 raw_u3(uint4 d, uint off)
{
    [forcecase] switch (d.x)
    {
    case 2976: return uint3(c128[(off + 0) >> 4][((off + 0) >> 2) & 3],c128[(off + 4) >> 4][((off + 4) >> 2) & 3],c128[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 3008: return uint3(c129[(off + 0) >> 4][((off + 0) >> 2) & 3],c129[(off + 4) >> 4][((off + 4) >> 2) & 3],c129[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 66016: return uint3(c130[(off + 0) >> 4][((off + 0) >> 2) & 3],c130[(off + 4) >> 4][((off + 4) >> 2) & 3],c130[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 2944: return uint3(c131[(off + 0) >> 4][((off + 0) >> 2) & 3],c131[(off + 4) >> 4][((off + 4) >> 2) & 3],c131[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 66080: return uint3(c132[(off + 0) >> 4][((off + 0) >> 2) & 3],c132[(off + 4) >> 4][((off + 4) >> 2) & 3],c132[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 3072: return uint3(c133[(off + 0) >> 4][((off + 0) >> 2) & 3],c133[(off + 4) >> 4][((off + 4) >> 2) & 3],c133[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 66048: return uint3(c134[(off + 0) >> 4][((off + 0) >> 2) & 3],c134[(off + 4) >> 4][((off + 4) >> 2) & 3],c134[(off + 8) >> 4][((off + 8) >> 2) & 3]);
    case 544: return r128.Load3(off + ((shifts() >> 0 << 2) & 12));
    case 736: return r129.Load3(off + ((shifts() >> 2 << 2) & 12));
    case 832: return r130.Load3(off + ((shifts() >> 4 << 2) & 12));
    case 65568: return r131.Load3(off + ((shifts() >> 6 << 2) & 12));
    case 65760: return r132.Load3(off + ((shifts() >> 8 << 2) & 12));
    case 1152: return r133.Load3(off + ((shifts() >> 10 << 2) & 12));
    case 800: return t0.Load3(off + ((shifts() >> 30 << 2) & 12));
    case 0: return t1.Load3(off + ((shifts() >> 28 << 2) & 12));
    case 640: return t2.Load3(off + ((shifts() >> 26 << 2) & 12));
    case 864: return t3.Load3(off + ((shifts() >> 24 << 2) & 12));
    case 256: return t4.Load3(off + ((shifts() >> 22 << 2) & 12));
    case 128: return t5.Load3(off + ((shifts() >> 20 << 2) & 12));
    case 448: return t6.Load3(off + ((shifts() >> 18 << 2) & 12));
    case 192: { uint i = entryOf(0, 6); bool none = int(i) < 0; ByteAddressBuffer b = ResourceDescriptorHeap[min(none ? 606783 : i & 0xfffffff, 999999)]; return b.Load3(min(off + (none ? i << 4 : (i >> 26) & 12), 0x7fffffc0)); }
    default: return (uint3)0;
    }
}
uint4 raw_u4(uint4 d, uint off)
{
    [forcecase] switch (d.x)
    {
    case 2976: return uint4(c128[(off + 0) >> 4][((off + 0) >> 2) & 3],c128[(off + 4) >> 4][((off + 4) >> 2) & 3],c128[(off + 8) >> 4][((off + 8) >> 2) & 3],c128[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 3008: return uint4(c129[(off + 0) >> 4][((off + 0) >> 2) & 3],c129[(off + 4) >> 4][((off + 4) >> 2) & 3],c129[(off + 8) >> 4][((off + 8) >> 2) & 3],c129[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 66016: return uint4(c130[(off + 0) >> 4][((off + 0) >> 2) & 3],c130[(off + 4) >> 4][((off + 4) >> 2) & 3],c130[(off + 8) >> 4][((off + 8) >> 2) & 3],c130[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 2944: return uint4(c131[(off + 0) >> 4][((off + 0) >> 2) & 3],c131[(off + 4) >> 4][((off + 4) >> 2) & 3],c131[(off + 8) >> 4][((off + 8) >> 2) & 3],c131[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 66080: return uint4(c132[(off + 0) >> 4][((off + 0) >> 2) & 3],c132[(off + 4) >> 4][((off + 4) >> 2) & 3],c132[(off + 8) >> 4][((off + 8) >> 2) & 3],c132[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 3072: return uint4(c133[(off + 0) >> 4][((off + 0) >> 2) & 3],c133[(off + 4) >> 4][((off + 4) >> 2) & 3],c133[(off + 8) >> 4][((off + 8) >> 2) & 3],c133[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 66048: return uint4(c134[(off + 0) >> 4][((off + 0) >> 2) & 3],c134[(off + 4) >> 4][((off + 4) >> 2) & 3],c134[(off + 8) >> 4][((off + 8) >> 2) & 3],c134[(off + 12) >> 4][((off + 12) >> 2) & 3]);
    case 544: return r128.Load4(off + ((shifts() >> 0 << 2) & 12));
    case 736: return r129.Load4(off + ((shifts() >> 2 << 2) & 12));
    case 832: return r130.Load4(off + ((shifts() >> 4 << 2) & 12));
    case 65568: return r131.Load4(off + ((shifts() >> 6 << 2) & 12));
    case 65760: return r132.Load4(off + ((shifts() >> 8 << 2) & 12));
    case 1152: return r133.Load4(off + ((shifts() >> 10 << 2) & 12));
    case 800: return t0.Load4(off + ((shifts() >> 30 << 2) & 12));
    case 0: return t1.Load4(off + ((shifts() >> 28 << 2) & 12));
    case 640: return t2.Load4(off + ((shifts() >> 26 << 2) & 12));
    case 864: return t3.Load4(off + ((shifts() >> 24 << 2) & 12));
    case 256: return t4.Load4(off + ((shifts() >> 22 << 2) & 12));
    case 128: return t5.Load4(off + ((shifts() >> 20 << 2) & 12));
    case 448: return t6.Load4(off + ((shifts() >> 18 << 2) & 12));
    case 192: { uint i = entryOf(0, 6); bool none = int(i) < 0; ByteAddressBuffer b = ResourceDescriptorHeap[min(none ? 606783 : i & 0xfffffff, 999999)]; return b.Load4(min(off + (none ? i << 4 : (i >> 26) & 12), 0x7fffffc0)); }
    default: return (uint4)0;
    }
}
uint4 fmt_u4(uint4 d, uint at)
{
    [forcecase] switch (d.x)
    {
    case 384: return asuint(t7.Load(at));
    case 704: return asuint(t9.Load(at));
    case 1056: return asuint(t11.Load(at));
    case 992: return asuint(t13.Load(at));
    case 65792: return asuint(t25.Load(at));
    case 1184: return asuint(t32.Load(at));
    case 65536: return asuint(t43.Load(at));
    case 65984: { RWBuffer<float4> b = ResourceDescriptorHeap[min(entryOf(1, 14) & 0xfffffff, 999999)]; return asuint(b.Load(at)); }
    case 65952: { RWBuffer<float4> b = ResourceDescriptorHeap[min(entryOf(1, 13) & 0xfffffff, 999999)]; return asuint(b.Load(at)); }
    case 65632: { Buffer<uint4> b = ResourceDescriptorHeap[min(entryOf(1, 3) & 0xfffffff, 999999)]; return b.Load(at); }
    default: return (uint4)0;
    }
}
float4 tex2D_l(uint2 d, SamplerState s, float2 uv, float lod)
{
    [forcecase] switch (d.x)
    {
    case 1920: return t8.SampleLevel(s, uv, lod);
    case 2208: return t12.SampleLevel(s, uv, lod);
    case 2080: return t14.SampleLevel(s, uv, lod);
    case 2176: return t16.SampleLevel(s, uv, lod);
    case 1632: return t17.SampleLevel(s, uv, lod);
    case 2144: return t18.SampleLevel(s, uv, lod);
    case 1472: return t22.SampleLevel(s, uv, lod);
    case 1600: return t24.SampleLevel(s, uv, lod);
    case 1312: return t26.SampleLevel(s, uv, lod);
    case 1408: return t28.SampleLevel(s, uv, lod);
    case 1504: return t29.SampleLevel(s, uv, lod);
    case 2112: return t30.SampleLevel(s, uv, lod);
    case 2720: return t31.SampleLevel(s, uv, lod);
    case 1216: return t33.SampleLevel(s, uv, lod);
    case 1440: return t34.SampleLevel(s, uv, lod);
    case 1696: return t35.SampleLevel(s, uv, lod);
    case 1728: return t36.SampleLevel(s, uv, lod);
    case 1824: return t37.SampleLevel(s, uv, lod);
    case 1888: return t38.SampleLevel(s, uv, lod);
    case 2240: return t39.SampleLevel(s, uv, lod);
    case 2304: return t40.SampleLevel(s, uv, lod);
    case 2400: return t41.SampleLevel(s, uv, lod);
    case 2560: return t42.SampleLevel(s, uv, lod);
    case 65824: return t44.SampleLevel(s, uv, lod);
    case 4294967295: { Texture2D<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return b.SampleLevel(s, uv, lod); }
    default: return (float4)0;
    }
}
float4 texArr_l(uint2 d, SamplerState s, float3 uv, float lod)
{
    [forcecase] switch (d.x)
    {
    case 1664: return t15.SampleLevel(s, uv, lod);
    case 1568: return t23.SampleLevel(s, uv, lod);
    case 65888: return t45.SampleLevel(s, uv, lod);
    default: return (float4)0;
    }
}
float4 texCube(uint2 d, SamplerState s, float3 uv, float lod)
{
    [forcecase] switch (d.x)
    {
    case 2272: return t20.SampleLevel(s, uv, lod);
    case 2624: return t21.SampleLevel(s, uv, lod);
    case 2880: return t27.SampleLevel(s, uv, lod);
    case 4294967295: { TextureCube<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return b.SampleLevel(s, uv, lod); }
    default: return (float4)0;
    }
}
float4 tex1D_l(uint2 d, SamplerState s, float uv)
{
    [forcecase] switch (d.x)
    {
    case 2656: return t19.SampleLevel(s, uv, 0.0);
    default: return (float4)0;
    }
}
float tex2D_c(uint2 d, float2 uv, float z)
{
    [forcecase] switch (d.x)
    {
    case 1920: return t8.SampleCmpLevelZero(s4, uv, z);
    case 2208: return t12.SampleCmpLevelZero(s4, uv, z);
    case 2080: return t14.SampleCmpLevelZero(s4, uv, z);
    case 2176: return t16.SampleCmpLevelZero(s4, uv, z);
    case 1632: return t17.SampleCmpLevelZero(s4, uv, z);
    case 2144: return t18.SampleCmpLevelZero(s4, uv, z);
    case 1472: return t22.SampleCmpLevelZero(s4, uv, z);
    case 1600: return t24.SampleCmpLevelZero(s4, uv, z);
    case 1312: return t26.SampleCmpLevelZero(s4, uv, z);
    case 1408: return t28.SampleCmpLevelZero(s4, uv, z);
    case 1504: return t29.SampleCmpLevelZero(s4, uv, z);
    case 2112: return t30.SampleCmpLevelZero(s4, uv, z);
    case 2720: return t31.SampleCmpLevelZero(s4, uv, z);
    case 1216: return t33.SampleCmpLevelZero(s4, uv, z);
    case 1440: return t34.SampleCmpLevelZero(s4, uv, z);
    case 1696: return t35.SampleCmpLevelZero(s4, uv, z);
    case 1728: return t36.SampleCmpLevelZero(s4, uv, z);
    case 1824: return t37.SampleCmpLevelZero(s4, uv, z);
    case 1888: return t38.SampleCmpLevelZero(s4, uv, z);
    case 2240: return t39.SampleCmpLevelZero(s4, uv, z);
    case 2304: return t40.SampleCmpLevelZero(s4, uv, z);
    case 2400: return t41.SampleCmpLevelZero(s4, uv, z);
    case 2560: return t42.SampleCmpLevelZero(s4, uv, z);
    case 65824: return t44.SampleCmpLevelZero(s4, uv, z);
    case 4294967295: { Texture2D<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return b.SampleCmpLevelZero(s4, uv, z); }
    default: return (float)0;
    }
}
float texArr_c(uint2 d, float3 uv, float z)
{
    [forcecase] switch (d.x)
    {
    case 1664: return t15.SampleCmpLevelZero(s4, uv, z);
    case 1568: return t23.SampleCmpLevelZero(s4, uv, z);
    case 65888: return t45.SampleCmpLevelZero(s4, uv, z);
    case 4294967295: { Texture2DArray<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return b.SampleCmpLevelZero(s4, uv, z); }
    default: return (float)0;
    }
}
float4 tex2D_g(uint2 d, SamplerState s, float2 uv)
{
    [forcecase] switch (d.x)
    {
    case 1920: return t8.GatherRed(s, uv);
    case 2208: return t12.GatherRed(s, uv);
    case 2080: return t14.GatherRed(s, uv);
    case 2176: return t16.GatherRed(s, uv);
    case 1632: return t17.GatherRed(s, uv);
    case 2144: return t18.GatherRed(s, uv);
    case 1472: return t22.GatherRed(s, uv);
    case 1600: return t24.GatherRed(s, uv);
    case 1312: return t26.GatherRed(s, uv);
    case 1408: return t28.GatherRed(s, uv);
    case 1504: return t29.GatherRed(s, uv);
    case 2112: return t30.GatherRed(s, uv);
    case 2720: return t31.GatherRed(s, uv);
    case 1216: return t33.GatherRed(s, uv);
    case 1440: return t34.GatherRed(s, uv);
    case 1696: return t35.GatherRed(s, uv);
    case 1728: return t36.GatherRed(s, uv);
    case 1824: return t37.GatherRed(s, uv);
    case 1888: return t38.GatherRed(s, uv);
    case 2240: return t39.GatherRed(s, uv);
    case 2304: return t40.GatherRed(s, uv);
    case 2400: return t41.GatherRed(s, uv);
    case 2560: return t42.GatherRed(s, uv);
    case 65824: return t44.GatherRed(s, uv);
    case 4294967295: { Texture2D<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return b.GatherRed(s, uv); }
    default: return (float4)0;
    }
}
float4 tex2D_f(uint2 d, int2 at)
{
    [forcecase] switch (d.x)
    {
    case 1920: return t8.Load(int3(at, 0));
    case 2208: return t12.Load(int3(at, 0));
    case 2080: return t14.Load(int3(at, 0));
    case 2176: return t16.Load(int3(at, 0));
    case 1632: return t17.Load(int3(at, 0));
    case 2144: return t18.Load(int3(at, 0));
    case 1472: return t22.Load(int3(at, 0));
    case 1600: return t24.Load(int3(at, 0));
    case 1312: return t26.Load(int3(at, 0));
    case 1408: return t28.Load(int3(at, 0));
    case 1504: return t29.Load(int3(at, 0));
    case 2112: return t30.Load(int3(at, 0));
    case 2720: return t31.Load(int3(at, 0));
    case 1216: return t33.Load(int3(at, 0));
    case 1440: return t34.Load(int3(at, 0));
    case 1696: return t35.Load(int3(at, 0));
    case 1728: return t36.Load(int3(at, 0));
    case 1824: return t37.Load(int3(at, 0));
    case 1888: return t38.Load(int3(at, 0));
    case 2240: return t39.Load(int3(at, 0));
    case 2304: return t40.Load(int3(at, 0));
    case 2400: return t41.Load(int3(at, 0));
    case 2560: return t42.Load(int3(at, 0));
    case 65824: return t44.Load(int3(at, 0));
    case 4294967295: { Texture2D<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return b.Load(int3(at, 0)); }
    default: return (float4)0;
    }
}
float4 tex2D_grad(uint2 d, SamplerState s, float2 uv)
{
    [forcecase] switch (d.x)
    {
    case 1920: return graded(t8, s, uv);
    case 2208: return graded(t12, s, uv);
    case 2080: return graded(t14, s, uv);
    case 2176: return graded(t16, s, uv);
    case 1632: return graded(t17, s, uv);
    case 2144: return graded(t18, s, uv);
    case 1472: return graded(t22, s, uv);
    case 1600: return graded(t24, s, uv);
    case 1312: return graded(t26, s, uv);
    case 1408: return graded(t28, s, uv);
    case 1504: return graded(t29, s, uv);
    case 2112: return graded(t30, s, uv);
    case 2720: return graded(t31, s, uv);
    case 1216: return graded(t33, s, uv);
    case 1440: return graded(t34, s, uv);
    case 1696: return graded(t35, s, uv);
    case 1728: return graded(t36, s, uv);
    case 1824: return graded(t37, s, uv);
    case 1888: return graded(t38, s, uv);
    case 2240: return graded(t39, s, uv);
    case 2304: return graded(t40, s, uv);
    case 2400: return graded(t41, s, uv);
    case 2560: return graded(t42, s, uv);
    case 65824: return graded(t44, s, uv);
    case 4294967295: { Texture2D<float4> b = ResourceDescriptorHeap[min(d.y & 0x7ffffff, 606782)]; return graded(b, s, uv); }
    default: return (float4)0;
    }
}
uint tex3D_u(uint2 d, int3 at)
{
    [forcecase] switch (d.x)
    {
    case 2016: return t10.Load(int4(at, 0)).x;
    default: return (uint)0;
    }
}
uint4 table_vsharp(uint slot, uint at) { return uint4(((slot - 4) << 16) | at, 0, 0, 0); }
uint2 table_tsharp(uint slot, uint at) { return uint2(((slot - 4) << 16) | at, 0); }
uint2 bindless_tsharp(uint i) { return uint2(0xffffffff, i); }
uint4 struct_to_raw(uint4 d) { return d; }
uint sbuf_u1(uint4 d, uint off) { return raw_u1(d, off); }
uint2 sbuf_u2(uint4 d, uint off) { return raw_u2(d, off); }
uint4 sbuf_u4(uint4 d, uint off) { return raw_u4(d, off); }
float sbuf_f1(uint4 d, uint off) { return asfloat(raw_u1(d, off)); }
float2 sbuf_f2(uint4 d, uint off) { return asfloat(raw_u2(d, off)); }
float4 sbuf_f4(uint4 d, uint off) { return asfloat(raw_u4(d, off)); }
uint buf_u1(uint4 d, uint off) { return raw_u1(d, off); }
uint2 buf_u2(uint4 d, uint off) { return raw_u2(d, off); }
uint3 buf_u3(uint4 d, uint off) { return raw_u3(d, off); }
uint4 buf_u4(uint4 d, uint off) { return raw_u4(d, off); }
#define lane_f1 sbuf_f1
#define lane_f4 sbuf_f4
#define lane_u1 sbuf_u1
#define lane_u2 sbuf_u2
#define lane_u4 sbuf_u4
uint fmt_u1(uint4 d, uint i) { return fmt_u4(d, i).x; }
uint2 fmt_u2(uint4 d, uint i) { return fmt_u4(d, i).xy; }
float fmt_f1(uint4 d, uint i) { return asfloat(fmt_u4(d, i).x); }
float3 fmt_f3(uint4 d, uint i) { return asfloat(fmt_u4(d, i).xyz); }
#define table_cb table_vsharp
#define table_cell table_vsharp
#define table_rows table_vsharp
#define table_pairs table_vsharp
#define SMP(f, a) switch (s) { case 0: return f(t, s0, a); case 1: return f(t, s1, a); case 2: return f(t, s2, a); case 3: return f(t, s3, a); case 5: return f(t, s5, a); default: return f(t, s6, a); }
#define SMPL(f, a, b) [forcecase] switch (s) { case 0: return f(t, s0, a, b); case 1: return f(t, s1, a, b); case 2: return f(t, s2, a, b); case 3: return f(t, s3, a, b); case 5: return f(t, s5, a, b); default: return f(t, s6, a, b); }
float4 sample2D_lz(uint2 t, uint s, float2 uv) { SMPL(tex2D_l, uv, 0.0) }
float4 sample2D_l(uint2 t, uint s, float2 uv, float lod) { SMPL(tex2D_l, uv, lod) }
float4 sample2D_normal(uint2 t, uint s, float2 uv) { SMP(tex2D_grad, uv) }
float sample2D_c_lz(uint2 t, uint s, float2 uv, float z) { return tex2D_c(t, uv, z); }
float sample2DArr_c_lz(uint2 t, uint s, float3 uv, float z) { return texArr_c(t, uv, z); }
float4 sampleCube_lz(uint2 t, uint s, float3 d) { SMPL(texCube, d, 0.0) }
float4 sampleCube_l(uint2 t, uint s, float3 d, float lod) { SMPL(texCube, d, lod) }
float4 sample2DArr_lz(uint2 t, uint s, float3 uv) { SMPL(texArr_l, uv, 0.0) }
float4 sample1D_lz(uint2 t, uint s, float u) { SMP(tex1D_l, u) }
float4 gather4_2D_lz(uint2 t, uint s, float2 uv) { SMP(tex2D_g, uv) }
uint probeHeight(uint4 d, uint i) { return fmt_u4(d, i).x; }
uint2 visibilityRecord(uint4 d, uint at) { uint b[6]; [unroll] for (uint i = 0; i < 6; i++) b[i] = fmt_u1(d, at + i); return uint2((b[3] << 24) | (b[2] << 16) | (b[1] << 8) | b[0], (b[5] << 8) | b[4]); }
float4 fetchPlane(uint2 t, int2 at) { return tex2D_f(t, at); }
uint fetchVolume(uint2 t, int3 at) { return tex3D_u(t, at); }

#define UAV_5_180 u0
void storePlane(uint2 d, int2 at, float4 v) { RWTexture2D<float4> u = ResourceDescriptorHeap[min(entryOf(1, (d.x & 0xffff) >> 5) & 0xfffffff, 999999)]; u[uint2(at)] = v; }
void storeWords(uint2 d, int2 at, uint4 v) { storePlane(d, at, asfloat(v)); }
void addRecord(uint4 d, uint idx, uint count) { uint s = (shifts() >> 14) & 12; uint o; UAV_5_180.InterlockedAdd(min(idx << 2, 0x7fffffc0 - s) + s, count, o); }
float3 mulz(float3 a, float b) { return select(a == 0.0, (float3)0.0, a * b); }
#define CB_S5_SUN_OFF 0x01e0u
#define TEX_S5_PROJ_OFF 0x0160u
#define LOG2(x) log2(x)
#define table_cb table_vsharp
#define table_cell table_vsharp
#define table_rows table_vsharp
#define table_pairs table_vsharp
#define row_u4(d, at, k) lane_u4(d, at + k)
#define row_u2(d, at, k) lane_u2(d, at + k)
#define row_f4(d, at, k) lane_f4(d, at + k)
#define half_row_u4 row_u4
#define rec_u1(d, at, k) buf_u1(d, at + k)
#define rec_u2(d, at, k) buf_u2(d, at + k)
#define rec_u3(d, at, k) buf_u3(d, at + k)
#define rec_u4(d, at, k) buf_u4(d, at + k)
#define pair_u4(d, at, k) buf_u4(d, at + k)
#define pair_u2(d, at, k) buf_u2(d, at + k)
#define pair_f4(d, at, k) lane_f4(d, at + k)
#define cell_u4(d, at, k) buf_u4(d, at + k)
#define head_u2(d, at) lane_u2(d, at)
#define head_u2b(d, at) buf_u2(d, at)
#define plane_f4(d, at, i) lane_f4(d, at + 0xa0u + (i << 5))
#define light_colour(d, i) lane_f4(d, (i) << 4)
#define next_f4(d, at, k, c) lane_f4(d, at)
#define EACH_LIGHT(w, bit, first, mask, words, at)                         \
    COMPACT for (uint w = 0u; w < 8u; w++) {                               \
        uint bits = 0u;                                                    \
        if (w == 0u) {                                                     \
            bits = first;                                                  \
        } else if (bitfieldExtract(mask, int(w - 1u), 1) != 0u) {          \
            bits = fmt_u1(words, at + w);                                  \
        }                                                                  \
        uint wave_bits = WaveActiveBitOr(bits);                                 \
        COMPACT while (wave_bits != 0u) {                                  \
            uint bit = uint(firstbitlow(wave_bits));                           \
            wave_bits ^= (1u << bit);                                      \
            if (bitfieldExtract(bits, int(bit), 1) == 0u) continue;
#define EACH_LIGHT_END }}
#define EACH_VOLUME(bit, mask)                                             \
    uint wave_mask = WaveActiveBitOr(mask);                                     \
    COMPACT while (wave_mask != 0u) {                                      \
        uint bit = uint(firstbitlow(wave_mask));                               \
        wave_mask ^= (1u << bit);
#define EACH_VOLUME_END }




float rcp_posinf(float x) {
    float r = 1.0 / x;
    return (abs(r) == asfloat(0x7f800000u)) ? abs(r) : r;
}

float rcp_posinf_mul2(float x) {
    float r = (1.0 / x) * 2.0;
    return (abs(r) == asfloat(0x7f800000u)) ? abs(r) : r;
}



float3 cube_proj(float3 d) {
    float ax = abs(d.x), ay = abs(d.y), az = abs(d.z);
    float sc, tc, ma, fid;
    if (az >= ax && az >= ay) {
        sc = (d.z < 0.0) ? -d.x : d.x;
        tc = -d.y;
        ma = d.z * 2.0;
        fid = (d.z < 0.0) ? 5.0 : 4.0;
    } else if (ay >= ax) {
        sc = d.x;
        tc = (d.y < 0.0) ? -d.z : d.z;
        ma = d.y * 2.0;
        fid = (d.y < 0.0) ? 3.0 : 2.0;
    } else {
        sc = (d.x < 0.0) ? d.z : -d.z;
        tc = -d.y;
        ma = d.x * 2.0;
        fid = (d.x < 0.0) ? 1.0 : 0.0;
    }
    float inv_ma = 1.0 / abs(ma);
    return float3(mad(sc, inv_ma, 1.5), mad(tc, inv_ma, 1.5), fid);
}


float2 oct_encode_equal_area(float3 d) {
    float mn = min(abs(d.x), abs(d.y));
    float mx = max(abs(d.x), abs(d.y)) + asfloat(0x1f800000u);
    float r = mn * (1.0 / mx);
    float p = mad(asfloat(0xbccdf082u), r, asfloat(0x3d2ba368u));
    p = mad(p, r, asfloat(0x3db4962eu));
    p = mad(p, r, asfloat(0xbe7d450eu));
    p = mad(p, r, asfloat(0x3bc9c25au));
    p = mad(p, r, asfloat(0x3f22dfbeu));
    float p_swap = mad(-p, r, asfloat(0x3f7fffbcu));
    float p_norm = mad(p, r, asfloat(0x36887c4bu));
    float phi = (abs(d.x) < abs(d.y)) ? p_swap : p_norm;
    float s = sqrt(1.0 - abs(d.z));
    float v = phi * s;
    float u = s - v;
    if (d.z < 0.0) {
        u = 1.0 - v;
        v = 1.0 - (s - v);
    }
    
    u = asfloat(asuint(u) ^ (asuint(d.x) & 0x80000000u));
    v = asfloat(asuint(v) ^ (asuint(d.y) & 0x80000000u));
    return float2(u, v);
}


float3 cube_proj_half(float3 d) {
    float3 p = cube_proj(d);
    return float3(p.x - 1.0, p.y - 1.0, p.z);
}


float3 hash_3d_u24(float3 v) {
    uint m = 0x00ffffffu;
    uint k_mul = 0x00c083c5u;
    uint k_add = 0x3c6ef35fu;
    uint z = (asuint(v.z) & m) * k_mul + k_add;
    uint y = (asuint(v.y) & m) * k_mul + k_add;
    uint x = (asuint(v.x) & m) * k_mul + k_add;
    uint t0 = (y & m) * (z & m) + x;
    uint t1 = (t0 & m) * (z & m) + y;
    uint t2 = (t0 & m) * (t1 & m) + z;
    uint s0 = (t0 >> 12) ^ t0;
    uint s1 = (t1 >> 12) ^ t1;
    uint s2 = (t2 >> 12) ^ t2;
    uint r0 = ((s1 & m) * (s2 & m) + s0) & m;
    uint r1 = (r0 * (s2 & m) + s1) & m;
    uint r2 = (r0 * r1 + s2) & m;
    float sc = asfloat(0x33800000u);
    return float3(float(r0) * sc, float(r1) * sc, float(r2) * sc);
}


int3 pick_stochastic_corner(float3 f, float3 r, float3 d) {
    bool b0x = r.x < f.x;
    bool b0y = r.y < f.y;
    bool b0z = r.z < f.z;

    bool cx = b0x, cy = b0y, cz = b0z;
    float dz0 = ((cz ? 1.0 : 0.0) - f.z) * d.z;
    float dyz0 = mad((cy ? 1.0 : 0.0) - f.y, d.y, dz0);
    if ((((cx ? 1.0 : 0.0) - f.x) * d.x) < -dyz0) {
        cx = !b0x;
    }
    if ((((cx ? 1.0 : 0.0) - f.x) * d.x) < -dyz0) {
        cx = b0x;
        cy = !b0y;
    }
    float dyz2 = mad((cy ? 1.0 : 0.0) - f.y, d.y, dz0);
    if ((((cx ? 1.0 : 0.0) - f.x) * d.x) < -dyz2) {
        cx = b0x;
        cy = b0y;
        cz = !b0z;
    }
    float dyz3 = mad((cy ? 1.0 : 0.0) - f.y, d.y, ((cz ? 1.0 : 0.0) - f.z) * d.z);
    if ((((cx ? 1.0 : 0.0) - f.x) * d.x) < -dyz3) {
        cx = !b0x;
        cy = !b0y;
        cz = b0z;
    }
    float dyz4 = mad((cy ? 1.0 : 0.0) - f.y, d.y, ((cz ? 1.0 : 0.0) - f.z) * d.z);
    if ((((cx ? 1.0 : 0.0) - f.x) * d.x) < -dyz4) {
        cx = !b0x;
        cy = b0y;
        cz = !b0z;
    }
    float dyz5 = mad((cy ? 1.0 : 0.0) - f.y, d.y, ((cz ? 1.0 : 0.0) - f.z) * d.z);
    if ((((cx ? 1.0 : 0.0) - f.x) * d.x) < -dyz5) {
        cx = b0x;
        cy = !b0y;
        cz = !b0z;
    }
    return int3(cx ? 1 : 0, cy ? 1 : 0, cz ? 1 : 0);
}


float3 eval_sh9_fp16(uint4 q0, uint4 q1, uint4 q2, uint2 q3, float3 n, bool neg_n) {
    float c1 = neg_n ? asfloat(0xbf82fc67u) : asfloat(0x3f82fc67u);
    float s_y = c1 * n.y;
    float s_z = c1 * n.z;
    float s_x = c1 * n.x;
    float s_x2y2 = asfloat(0x3edbab79u) * mad(n.x, n.x, -(n.y * n.y));
    float s_xy = (asfloat(0x3f5bab79u) * n.x) * n.y;
    float s_xz, s_yz, s_z2;
    if (!neg_n) {
        s_xz = (asfloat(0x3f5bab79u) * n.x) * n.z;
        s_yz = (asfloat(0x3f5bab79u) * n.y) * n.z;
        s_z2 = mad(asfloat(0x3f3e3d6fu) * n.z, n.z, asfloat(0xbe7da73eu));
    } else {
        s_xz = -((asfloat(0xbf5bab79u) * n.x) * n.z);
        s_yz = -((asfloat(0xbf5bab79u) * n.y) * n.z);
        s_z2 = asfloat(0x3f490fdbu) * mad(-n.z, asfloat(0xbf723897u) * n.z, asfloat(0xbea17b0fu));
    }

    float2 h0x = unpackHalf2x16(q0.x);
    float2 h0y = unpackHalf2x16(q0.y);
    float2 h0z = unpackHalf2x16(q0.z);
    float2 h0w = unpackHalf2x16(q0.w);
    float2 h1x = unpackHalf2x16(q1.x);
    float2 h1y = unpackHalf2x16(q1.y);
    float2 h1z = unpackHalf2x16(q1.z);
    float2 h1w = unpackHalf2x16(q1.w);
    float2 h2x = unpackHalf2x16(q2.x);
    float2 h2y = unpackHalf2x16(q2.y);
    float2 h2z = unpackHalf2x16(q2.z);
    float2 h2w = unpackHalf2x16(q2.w);
    float2 h3x = unpackHalf2x16(q3.x);
    float2 h3y = unpackHalf2x16(q3.y);

    float c0 = asfloat(0x3f62dfcfu);
    float r = mad(c0, h0x.x, h0y.y * s_x);
    r = mad(h0z.x, s_y, r);
    r = mad(h1x.x, s_z, r);
    r = mad(h1z.x, s_xz, r);
    r = mad(h1w.y, s_x2y2, r);
    r = mad(h2x.x, s_yz, r);
    r = mad(h2z.x, s_xy, r);
    r = mad(h3x.x, s_z2, r);

    float g = mad(c0, h0x.y, h0z.y * s_y);
    g = mad(h0w.y, s_x, g);
    g = mad(h1x.y, s_z, g);
    g = mad(h1z.y, s_xz, g);
    g = mad(h2x.y, s_yz, g);
    g = mad(h2y.y, s_x2y2, g);
    g = mad(h2z.y, s_xy, g);
    g = mad(h3x.y, s_z2, g);

    float b = mad(c0, h0y.x, h0w.x * s_y);
    b = mad(h1y.x, s_z, b);
    b = mad(h1y.y, s_x, b);
    b = mad(h1w.x, s_xz, b);
    b = mad(h2y.x, s_yz, b);
    b = mad(h2w.x, s_xy, b);
    b = mad(h2w.y, s_x2y2, b);
    b = mad(h3y.x, s_z2, b);

    return max(((float3)(0.0)), float3(r, g, b));
}


float3 eval_sh9_sky_tex(float2 world_xy, float3 n, bool neg_n, uint4 buf_280) {
    TSharp tex_680 = table_tsharp(4u, 0x0680u);
    uint4 buf_220 = table_vsharp(4u, 0x0220u);
    float4 sky_m = sbuf_f4(buf_280, 0x07c8u);
    float2 uv = mad(((float2)(sky_m.w)), world_xy, sky_m.yz);

    float4 t0 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 0.0));
    float4 t1 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 1.0));
    float4 t2 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 2.0));
    float4 t3 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 3.0));
    float4 t4 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 4.0));
    float4 t5 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 5.0));
    float3 t6 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(uv, 6.0)).rgb;

    float exposure = sbuf_f1(buf_220, 0x0008u);
    float c1 = neg_n ? asfloat(0xbf82fc67u) : asfloat(0x3f82fc67u);
    float s_y = c1 * n.y;
    float s_z = c1 * n.z;
    float s_x = c1 * n.x;
    float s_x2y2 = asfloat(0x3edbab79u) * mad(n.x, n.x, -(n.y * n.y));
    float s_xy = (asfloat(0x3f5bab79u) * n.x) * n.y;
    float s_xz, s_yz, s_z2;
    if (!neg_n) {
        s_xz = (asfloat(0x3f5bab79u) * n.x) * n.z;
        s_yz = (asfloat(0x3f5bab79u) * n.y) * n.z;
        s_z2 = mad(asfloat(0x3f3e3d6fu) * n.z, n.z, asfloat(0xbe7da73eu));
    } else {
        s_xz = -((asfloat(0xbf5bab79u) * n.x) * n.z);
        s_yz = -((asfloat(0xbf5bab79u) * n.y) * n.z);
        s_z2 = asfloat(0x3f490fdbu) * mad(-n.z, asfloat(0xbf723897u) * n.z, asfloat(0xbea17b0fu));
    }

    float c0 = asfloat(0x3f62dfcfu);
    float r = mad(t0.x, c0, t0.w * s_x);
    r = mad(t1.x, s_y, r);
    r = mad(t2.x, s_z, r);
    r = mad(t3.x, s_xz, r);
    r = mad(t3.w, s_x2y2, r);
    r = mad(t4.x, s_yz, r);
    r = mad(t5.x, s_xy, r);
    r = mad(t6.x, s_z2, r);

    float g = mad(t0.y, c0, t1.y * s_y);
    g = mad(t1.w, s_x, g);
    g = mad(t2.y, s_z, g);
    g = mad(t3.y, s_xz, g);
    g = mad(t4.y, s_yz, g);
    g = mad(t4.w, s_x2y2, g);
    g = mad(t5.y, s_xy, g);
    g = mad(t6.y, s_z2, g);

    float b = mad(t0.z, c0, t1.z * s_y);
    b = mad(t2.z, s_z, b);
    b = mad(t2.w, s_x, b);
    b = mad(t3.z, s_xz, b);
    b = mad(t4.z, s_yz, b);
    b = mad(t5.z, s_xy, b);
    b = mad(t5.w, s_x2y2, b);
    b = mad(t6.z, s_z2, b);

    return max(((float3)(0.0)), float3(r, g, b) * exposure);
}


void eval_water_media(float2 w_xy, Cb cb_bc0, out float3 w_s, out float3 w_t) {
    uint4 w_p0 = sbuf_u4(cb_bc0, 0x0730u);
    float4 w_p1 = sbuf_f4(cb_bc0, 0x0740u);

    if (((w_p0.w >> 3) & 1u) != 0u) {
        Cb cb_c00 = table_cb(4u, 0x0c00u);
        float4 b0 = sbuf_f4(cb_c00, 0x0000u);
        float4 b1 = sbuf_f4(cb_c00, 0x0010u);
        TSharp tex_840 = table_tsharp(4u, 0x0840u);
        TSharp tex_5e0 = table_tsharp(4u, 0x05e0u);
        TSharp tex_aa0 = table_tsharp(4u, 0x0aa0u);
        TSharp tex_580 = table_tsharp(4u, 0x0580u);

        float2 uv1 = float2((w_xy.x - b1.x) * (1.0 / b1.z), mad(-(w_xy.y - b1.y), 1.0 / b1.w, 1.0));
        float2 uv0 = float2((w_xy.x - b0.x) * (1.0 / b0.z), mad(-(w_xy.y - b0.y), 1.0 / b0.w, 1.0));
        float4 s_hi = sample2D_lz(tex_840, S_CLAMP_LIN_14, uv1);
        float4 s_lo = sample2D_lz(tex_5e0, S_CLAMP_LIN_14, uv0);
        float4 t_hi = sample2D_lz(tex_aa0, S_CLAMP_LIN_14, uv1);
        float4 t_lo = sample2D_lz(tex_580, S_CLAMP_LIN_14, uv0);

        float2 h_ext = b1.zw * 0.5;
        float2 bd = abs((w_xy - h_ext) - b1.xy) * (1.0 / h_ext);
        float bf = saturate(asfloat(0x40a00001u) * (saturate(max(bd.x, bd.y)) + asfloat(0xbf4ccccdu)));
        float sm = (bf * bf) * mad(-2.0, bf, 3.0);

        float4 s_b = mad(((float4)(sm)), s_lo - s_hi, s_hi);
        float4 t_b = mad(((float4)(sm)), t_lo - t_hi, t_hi);
        w_s = s_b.rgb * s_b.a;
        w_t = t_b.rgb * t_b.a;
    } else {
        w_s = asfloat(w_p0.xyz);
        w_t = w_p1.xyz;
    }

    if ((w_p0.w & 40u) == 40u) {
        w_s *= asfloat(w_p0.xyz);
        w_t *= w_p1.xyz;
    }
    if (((w_p0.w >> 4) & 1u) != 0u) {
        float4 ov0 = sbuf_f4(cb_bc0, 0x0700u);
        float4 ov1 = sbuf_f4(cb_bc0, 0x0710u);
        w_s = mad(((float3)(ov0.w)), ov0.rgb - w_s, w_s);
        w_t = mad(((float3)(ov0.w)), ov1.rgb - w_t, w_t);
    }
    w_t = max(w_t, w_s);
}



void find_vis_cascade(float3 p, uint4 buf_280, out uint out_c, out float3 out_ndc, out float out_max) {
    float4 b0 = sbuf_f4(buf_280, 0x0634u);
    float sz = sbuf_f1(buf_280, 0x0690u);
    float3 ndc = float3(mad(b0.w, p.x, b0.x), mad(b0.w, p.y, b0.y), mad(sz, p.z, b0.z));
    uint c = 0u;
    uint c_lim = min(sbuf_u1(buf_280, 0x0730u) - 1u, 4095u);
    COMPACT while (true) {
        float m = max(abs(ndc.x), max(abs(ndc.y), abs(ndc.z)));
        if (m < 1.0 || c >= c_lim) {
            out_c = c;
            out_ndc = ndc;
            out_max = m;
            return;
        }
        float4 nb = next_f4(buf_280, 0x0644u + (c << 4), 0x0644u, c);
        float nsz = lane_f1(buf_280, 0x06a0u + (c << 4));
        c++;
        ndc = float3(mad(nb.w, p.x, nb.x), mad(nb.w, p.y, nb.y), mad(nsz, p.z, nb.z));
    }
}


float3 eval_probe_pre_A(
    float3 hit_pos,
    float3 ray_dir,
    float3 surf_albedo,
    uint interior_id,
    Cb cb_s5_220,
    uint4 buf_280,
    uint4 raw_280
) {
    float alb_bias = sbuf_f1(cb_s5_220, 0x0024u);
    float3 mod_alb = mad(((float3)(alb_bias)), 1.0 - surf_albedo, surf_albedo);
    float3 sample_pos = mad(((float3)(sbuf_f1(buf_280, 0x03e8u))), ray_dir, hit_pos);

    float3 rnd = hash_3d_u24(ray_dir);
    float2 oct_r = oct_encode_equal_area(ray_dir);

    uint c;
    float3 ndc;
    float max_c;
    find_vis_cascade(sample_pos, buf_280, c, ndc, max_c);
    uint c_last = sbuf_u1(buf_280, 0x0730u) - 1u;

    uint2 ic_grid = sbuf_u2(buf_280, 0x058cu);
    uint gx = ic_grid.x;
    uint gy = ic_grid.y;
    float inv_gx = 1.0 / float(gx);
    float inv_gy = 1.0 / float(gy);

    float3 gc = max(((float3)(0.0)), float3(
        mad(float(gx), mad(0.5, ndc.x, 0.5), -0.5),
        mad(float(gx), mad(0.5, ndc.y, 0.5), -0.5),
        mad(float(gy), mad(0.5, ndc.z, 0.5), -0.5)
    ));
    int3 c0 = pick_stochastic_corner(frac(gc), rnd, ray_dir);

    float3 rad = ((float3)(0.0));
    if (max_c < 1.0 || c != c_last) {
        int3 base_i = int3(int(gc.x), int(gc.y), int(gc.z));
        uint casc_stride = (c * gx) * gx * gy;
        int max_xy = int(gx - 1u);
        int max_z = int(gy - 1u);
        Cell srv_2c0 = table_cell(4u, 0x02c0u);
        TSharp tex_8a0 = table_tsharp(4u, 0x08a0u);
        TSharp tex_820 = table_tsharp(4u, 0x0820u);
        uint4 buf_220 = table_vsharp(4u, 0x0220u);
        float2 inv_atlas = sbuf_f2(buf_280, 0x06d4u);
        float exposure = sbuf_f1(buf_220, 0x0008u);
        uint casc_off = c << 4;
        float4 cbounds = asfloat(cell_u4(raw_280, casc_off, 1428u));
        float z_ext = asfloat(buf_u1(raw_280, casc_off + 1520u));

        float w_best = 0.0;
        COMPACT for (uint step_ = 0u; step_ < 9u; step_++) {
            int3 ofs;
            if (step_ == 0u) {
                ofs = c0;
            } else {
                uint k = step_ - 1u;
                ofs = int3(int(k >> 2), int((k >> 1) & 1u), int(k & 1u));
                if (all(ofs == c0)) continue;
            }
            int3 ci = clamp(base_i + ofs, ((int3)(0)), int3(max_xy, max_xy, max_z));
            uint idx = casc_stride + (uint(ci.x) * gy * gx) + (uint(ci.y) * gy) + uint(ci.z);
            uint pid = fmt_u1(srv_2c0, idx);

            float3 c_rad = ((float3)(0.0));
            float w = 0.0;
            if (pid != 0xffffffffu && (pid & 0x20000000u) == 0u) {
                uint p_int = (int(pid) < 0) ? 0x1ffdu : bitfieldExtract(pid, 17, 12);
                float px0 = float(((pid & 0x7fu) * 10u) | 1u);
                float py0 = float((bitfieldExtract(pid, 7, 10) * 10u) | 1u);

                float2 uv_r = float2(mad(4.0, oct_r.x, 4.0) + px0, mad(4.0, oct_r.y, 4.0) + py0) * inv_atlas;
                c_rad = sample2D_lz(tex_8a0, S_CLAMP_LIN_18, uv_r).rgb * exposure;

                float3 ppos = float3(
                    mad(cbounds.w, mad((0.5 + float(ci.x)) * 2.0, inv_gx, -1.0), cbounds.x),
                    mad(cbounds.w, mad((0.5 + float(ci.y)) * 2.0, inv_gx, -1.0), cbounds.y),
                    mad(z_ext, mad((0.5 + float(ci.z)) * 2.0, inv_gy, -1.0), cbounds.z)
                );
                float3 to_p = ppos - sample_pos;
                float dist2 = mad(to_p.z, to_p.z, mad(to_p.x, to_p.x, to_p.y * to_p.y));
                float3 dir_p = to_p * rsqrt(dist2);
                float2 oct_d = oct_encode_equal_area(mulz(-to_p, rsqrt(dist2)));
                float2 uv_d = float2(mad(4.0, oct_d.x, 4.0 + px0), mad(4.0, oct_d.y, 4.0 + py0)) * inv_atlas;
                float4 gd = gather4_2D_lz(tex_820, S_CLAMP_LIN_18, uv_d);

                float dist = sqrt(dist2);
                float2 fr = frac(mad(((float2)(4.0)), oct_d, ((float2)(3.5))));
                float g0 = (abs(gd.x) >= dist) ? 1.0 : 0.0;
                float g1 = (abs(gd.y) >= dist) ? 1.0 : 0.0;
                float g2 = (abs(gd.z) >= dist) ? 1.0 : 0.0;
                float g3 = (abs(gd.w) >= dist) ? 1.0 : 0.0;
                float top = mad(g2 - g3, fr.x, g3);
                float bot = mad(g1 - g0, fr.x, g0);
                float vis = max(0.0, mad(bot - top, fr.y, top));

                float3 h_to_p = ppos - hit_pos;
                float3 h_dir = h_to_p * rsqrt(mad(h_to_p.x, h_to_p.x, mad(h_to_p.z, h_to_p.z, h_to_p.y * h_to_p.y)));
                float nd = max(0.0, mad(h_dir.x, ray_dir.x, mad(h_dir.y, ray_dir.y, h_dir.z * ray_dir.z)));
                w = vis * nd;

                if (interior_id == 0x1fffu) {
                    bool p_valid_int = (p_int != 0u) && (p_int != 0x1ffdu);
                    w *= p_valid_int ? 0.0 : 1.0;
                } else if (interior_id != 0x1ffeu) {
                    w *= (p_int == interior_id) ? 1.0 : 0.0;
                }
                if (w < asfloat(0x3e4ccccdu)) {
                    w = (asfloat(0x41c7ffffu) * w) * w * w;
                }
            }
            rad = c_rad;
            w_best = w;
            if (!(w_best < asfloat(0x3c23d70au))) {
                break;
            }
        }
        if (!(asfloat(0x3c23d70au) < w_best)) {
            rad = ((float3)(0.0));
        }
    }
    return rad * mod_alb;
}


void eval_probe_indirect_and_vis(
    float3 sample_pos,
    float3 hit_pos,
    float3 surf_n,
    bool neg_n,
    bool want_spec,
    float3 refl_dir,
    float3 rnd,
    uint match_int_id,
    bool is_interior,
    bool allow_sky_fb,
    bool fallback_ok,
    float hit_vis_atten,
    float2 sky_world_xy,
    uint4 buf_280,
    uint4 raw_280,
    out float3 out_sh,
    out float3 out_spec,
    out float out_vis
) {
    float3 eval_n = neg_n ? -surf_n : surf_n;
    float2 oct_refl = want_spec ? oct_encode_equal_area(refl_dir) : ((float2)(0.0));

    uint c;
    float3 ndc;
    float max_c;
    find_vis_cascade(sample_pos, buf_280, c, ndc, max_c);
    uint c_last = sbuf_u1(buf_280, 0x0730u) - 1u;
    float edge_max = (c == c_last) ? max_c : 0.0;

    uint2 ic_grid = sbuf_u2(buf_280, 0x058cu);
    uint gx = ic_grid.x;
    uint gy = ic_grid.y;
    float inv_gx = 1.0 / float(gx);
    float inv_gy = 1.0 / float(gy);

    float3 gc = max(((float3)(0.0)), float3(
        mad(float(gx), mad(0.5, ndc.x, 0.5), -0.5),
        mad(float(gx), mad(0.5, ndc.y, 0.5), -0.5),
        mad(float(gy), mad(0.5, ndc.z, 0.5), -0.5)
    ));
    int3 c0 = pick_stochastic_corner(frac(gc), rnd, eval_n);

    float3 sh_acc = ((float3)(0.0));
    float3 sp_acc = ((float3)(0.0));
    bool ok_v68 = false;
    bool ok_w = false;
    bool s52_final = false;
    bool s55_final = false;

    if (edge_max < 1.0) {
        int3 base_i = int3(int(gc.x), int(gc.y), int(gc.z));
        uint casc_stride = (gx * gx * gy) * c;
        int max_xy = int(gx - 1u);
        int max_z = int(gy - 1u);
        Cell srv_2c0 = table_cell(4u, 0x02c0u);
        Cell srv_420 = table_cell(4u, 0x0420u);
        Pairs raw_100 = struct_to_raw(table_pairs(4u, 0x0100u));
        TSharp tex_8a0 = table_tsharp(4u, 0x08a0u);
        TSharp tex_820 = table_tsharp(4u, 0x0820u);
        uint4 buf_220 = table_vsharp(4u, 0x0220u);
        float2 inv_atlas = sbuf_f2(buf_280, 0x06d4u);
        float exposure = sbuf_f1(buf_220, 0x0008u);
        uint casc_off = c << 4;
        float4 cbounds = asfloat(cell_u4(raw_280, casc_off, 1428u));
        float z_ext = asfloat(buf_u1(raw_280, casc_off + 1520u));
        float max_d = (asfloat(0x405db3d7u) * cbounds.w) * inv_gx;

        float w_last = 0.0;
        float v68_last = 0.0;
        COMPACT for (uint step_ = 0u; step_ < 9u; step_++) {
            int3 ofs;
            if (step_ == 0u) {
                ofs = c0;
            } else {
                uint k = step_ - 1u;
                ofs = int3(int(k >> 2), int((k >> 1) & 1u), int(k & 1u));
                if (all(ofs == c0)) continue;
            }
            int3 ci = clamp(base_i + ofs, ((int3)(0)), int3(max_xy, max_xy, max_z));
            uint idx = casc_stride + (uint(ci.x) * gy * gx) + (uint(ci.y) * gy) + uint(ci.z);
            uint pid = fmt_u1(srv_2c0, idx);
            float vis_raw = fmt_f1(srv_420, idx);

            bool bit29 = (pid & 0x20000000u) != 0u;
            float v68 = (!bit29 && vis_raw < 1.0) ? 1.0 : 0.0;
            bool gt0 = vis_raw > 0.0;
            float3 c_sh = ((float3)(0.0));
            float3 c_sp = ((float3)(0.0));
            float w = 0.0;
            bool s52_cur = false;

            if (pid != 0xffffffffu && !bit29) {
                uint p_slot = pid & 0x0001ffffu;
                uint sh_off = p_slot * 56u;
                uint4 q0 = pair_u4(raw_100, sh_off, 0u);
                uint4 q1 = pair_u4(raw_100, sh_off, 16u);
                uint4 q2 = pair_u4(raw_100, sh_off, 32u);
                uint2 q3 = pair_u2(raw_100, sh_off, 48u);

                uint p_int = (int(pid) < 0) ? 0x1ffdu : bitfieldExtract(pid, 17, 12);
                float px0 = float(((pid & 0x7fu) * 10u) | 1u);
                float py0 = float(((p_slot >> 7) * 10u) | 1u);

                if (want_spec) {
                    float2 uv_r = float2(mad(4.0, oct_refl.x, 4.0) + px0, mad(4.0, oct_refl.y, 4.0) + py0) * inv_atlas;
                    c_sp = sample2D_lz(tex_8a0, S_CLAMP_LIN_18, uv_r).rgb * exposure;
                }

                float3 ppos = float3(
                    mad(cbounds.w, mad((0.5 + float(ci.x)) * 2.0, inv_gx, -1.0), cbounds.x),
                    mad(cbounds.w, mad((0.5 + float(ci.y)) * 2.0, inv_gx, -1.0), cbounds.y),
                    mad(z_ext, mad((0.5 + float(ci.z)) * 2.0, inv_gy, -1.0), cbounds.z)
                );
                float3 to_p = ppos - sample_pos;
                float dist2 = mad(to_p.z, to_p.z, mad(to_p.x, to_p.x, to_p.y * to_p.y));
                float3 dir_p = to_p * rsqrt(dist2);
                float2 oct_d = oct_encode_equal_area(mulz(-to_p, rsqrt(dist2)));
                float2 uv_d = float2(mad(4.0, oct_d.x, 4.0 + px0), mad(4.0, oct_d.y, 4.0 + py0)) * inv_atlas;
                float4 gd = gather4_2D_lz(tex_820, S_CLAMP_LIN_18, uv_d);

                c_sh = sqrt(eval_sh9_fp16(q0, q1, q2, q3, surf_n, neg_n) * exposure);

                float dist = sqrt(dist2);
                float2 fr = frac(mad(((float2)(4.0)), oct_d, ((float2)(3.5))));
                float vis;
                if (neg_n) {
                    float g0 = (abs(gd.x) >= dist) ? 1.0 : 0.0;
                    float g1 = (abs(gd.y) >= dist) ? 1.0 : 0.0;
                    float g2 = (abs(gd.z) >= dist) ? 1.0 : 0.0;
                    float g3 = (abs(gd.w) >= dist) ? 1.0 : 0.0;
                    float top = mad(g2 - g3, fr.x, g3);
                    float bot = mad(g1 - g0, fr.x, g0);
                    vis = max(asfloat(0x3a83126fu), mad(bot - top, fr.y, top));
                } else {
                    float4 cl = min(abs(gd), ((float4)(max_d)));
                    float top = mad(cl.z - cl.w, fr.x, cl.w);
                    float bot = mad(cl.y - cl.x, fr.x, cl.x);
                    float depth_i = mad(bot - top, fr.y, top);
                    vis = (depth_i >= dist) ? 1.0 : 0.0;
                }

                float3 h_to_p = neg_n ? (ppos - hit_pos) : to_p;
                float3 h_dir = h_to_p * rsqrt(mad(h_to_p.x, h_to_p.x, mad(h_to_p.z, h_to_p.z, h_to_p.y * h_to_p.y)));
                float nd = max(0.0, mad(h_dir.x, eval_n.x, mad(h_dir.y, eval_n.y, h_dir.z * eval_n.z)));
                w = vis * nd;

                if (match_int_id == 0x1fffu) {
                    bool p_valid_int = (p_int != 0u) && (p_int != 0x1ffdu);
                    w *= (p_valid_int == is_interior) ? 1.0 : 0.0;
                } else if (match_int_id != 0x1ffeu) {
                    w *= (p_int == match_int_id) ? 1.0 : 0.0;
                }
                if (w < asfloat(0x3e4ccccdu)) {
                    w = (asfloat(0x41c7ffffu) * w) * w * w;
                }
                v68 = w * v68;
                s52_cur = gt0;
            }

            sh_acc = c_sh;
            sp_acc = c_sp;
            w_last = w;
            v68_last = v68;
            s52_final = s52_cur;
            s55_final = gt0;
            if (!(w_last < asfloat(0x3c23d70au))) {
                break;
            }
        }
        ok_w = asfloat(0x3c23d70au) < w_last;
        ok_v68 = asfloat(0x3c23d70au) < v68_last;
        if (!ok_w) {
            sh_acc = ((float3)(0.0));
            sp_acc = ((float3)(0.0));
        }
    }

    sh_acc *= sh_acc;
    float sky_fade = saturate(asfloat(0x419ffffeu) * (edge_max + asfloat(0xbf733333u)));
    float vis_inner = ok_w ? ((ok_v68 && s52_final) ? 1.0 : 0.0) : (s55_final ? 1.0 : 0.0);
    float vis_fb = (1.0 < edge_max) ? (((fallback_ok ? 1.0 : 0.0) * hit_vis_atten) * sky_fade) : 0.0;
    out_vis = ok_v68 ? vis_inner : vis_fb;

    if (allow_sky_fb && sky_fade > 0.0) {
        float3 sky_sh = eval_sh9_sky_tex(sky_world_xy, surf_n, neg_n, buf_280);
        float att = is_interior ? 0.0 : hit_vis_atten;
        sh_acc = mad(mad(((float3)(att)), sky_sh, -sh_acc), ((float3)(sky_fade)), sh_acc);
    }
    out_sh = sh_acc;
    out_spec = sp_acc;
}


float acos_neg_approx(float x);



void eval_surface_lights(
    float3 hit_pos,
    float3 hit_pos_rel,
    float3 surf_n,
    float hit_dist,
    float water_depth,
    float hit_vis_atten,
    float sun_vis_front,
    float sun_vis_back,
    float surf_rough_clamped,
    float v39_sss,
    float v42_diff_k,
    uint v43_sss_flag,
    float v15_dist_fade,
    float v23_bias,
    float3 canopy_ao,
    uint interior_id,
    bool is_interior,
    uint s53_flags,
    float s49_shadow_scale,
    float3 world_origin,
    uint4 buf_280,
    Cb cb_bc0,
    inout float3 diff_acc
) {
    if (((s53_flags) & 1u) != 0u) {
        
        float c_scale = sbuf_f1(buf_280, 0x06f8u) * asfloat(0x3d000000u);
        float4 c_org = sbuf_f4(buf_280, 0x06d8u);
        float c_inv = sbuf_f1(buf_280, 0x0700u);
        float3 d_cl = hit_pos - c_org.yzw;
        float mx = max(abs(d_cl.x), max(abs(d_cl.y), abs(d_cl.z)));
        uint lv = f2uSat(LOG2(c_inv * mx));
        int cell_id = -1;
        if (lv <= 5u) {
            int dim = int(sbuf_u1(buf_280, 0x06ecu));
            float inv_sz = 1.0 / (c_scale * float(1u << lv));
            float fdim = float(dim);
            uint cx = f2uSat(fdim * (0.5 + (d_cl.x * inv_sz) * 0.5));
            uint cy = f2uSat(fdim * (0.5 + (d_cl.y * inv_sz) * 0.5));
            uint cz = f2uSat(fdim * (0.5 + (d_cl.z * inv_sz) * 0.5));
            cell_id = int(((lv * uint(dim) + cx) * uint(dim) + cy) * uint(dim) + cz);
        }

        Cell buf_3e0 = table_cell(4u, 0x03e0u);
        uint base_idx = (cell_id == -1) ? 0xffffffffu : (uint(cell_id) << 3);
        bool sun_ok = true;
        bool has_lights = false;
        uint word_mask = 0u;
        uint w0_hi = 0u;
        if (cell_id != -1) {
            uint hdr = fmt_u1(buf_3e0, base_idx);
            bool bit7 = (hdr & 0x80u) != 0u;
            sun_ok = bit7 || !is_interior;
            has_lights = (hdr & 0xffffff7fu) != 0u;
            word_mask = hdr & 0xffu;
            w0_hi = hdr & 0xffffff00u;
        }

        
        float sun_atten = 1.0;
        float3 sun_trans_col = ((float3)(1.0));
        if (sun_ok) {
            bool has_sss = surf_rough_clamped > 0.0;
            bool back_lit = false;
            uint4 buf_s5_020 = table_vsharp(5u, 0x0020u);
            if (has_sss) {
                float3 sdir = sbuf_f4(buf_s5_020, 0x0110u).xyz;
                back_lit = -(sdir.x * surf_n.x) < mad(sdir.y, surf_n.y, sdir.z * surf_n.z);
            }
            float cur_vis = back_lit ? sun_vis_back : sun_vis_front;

            Cb cb_s5_200 = table_cb(5u, CB_S5_SUN_OFF);
            float4 m0 = sbuf_f4(cb_s5_200, 0x0210u);
            float4 m1 = sbuf_f4(cb_s5_200, 0x0220u);
            float4 m2 = sbuf_f4(cb_s5_200, 0x0230u);
            float sh_u = mad(m0.z, hit_pos.z, mad(m0.y, hit_pos.y, mad(m0.x, hit_pos.x, m0.w)));
            float sh_v = mad(m1.z, hit_pos.z, mad(m1.y, hit_pos.y, mad(m1.x, hit_pos.x, m1.w)));
            float sh_z = mad(m2.z, hit_pos.z, mad(m2.y, hit_pos.y, mad(m2.x, hit_pos.x, m2.w)));
            float edge = max(abs(mad(2.0, sh_u, -1.0)), abs(mad(2.0, sh_v, -1.0)));

            float3 sh3 = ((float3)(0.0));
            float edge_fade = 1.0;
            if (!(1.0 < edge)) {
                TSharp tex_860 = table_tsharp(4u, 0x0860u);
                sh3 = sample2D_l(tex_860, S_CLAMP_LIN_14, float2(sh_u, sh_v), 1.0).rgb;
                edge_fade = saturate(10.0 * (edge + asfloat(0xbf666666u)));
            }
            float2 cl_p = sbuf_f2(buf_280, 0x0244u);
            uint csm_cnt = sbuf_u1(cb_s5_200, 0x003cu);
            float cloud_sh = saturate(cl_p.y + exp2(asfloat(0xbfb8aa3bu) * min(sh3.z, max(0.0, mad(sh3.y, sh_z, -sh3.x)))));
            cloud_sh = mad(cl_p.x - cloud_sh, edge_fade, cloud_sh);

            uint4 buf_2e0 = table_vsharp(4u, 0x02e0u);
            if (csm_cnt != 0u) {
                uint f70c = sbuf_u1(buf_2e0, 0x070cu);
                if (((s53_flags >> 28) & 1u) == 0u && ((f70c >> 5) & 1u) != 0u) {
                    float3 sdir = sbuf_f4(buf_s5_020, 0x0110u).xyz;
                    float3 sn_b = back_lit ? -surf_n : surf_n;
                    float h_dist0 = sqrt(mad(hit_pos.z, hit_pos.z, mad(hit_pos.x, hit_pos.x, hit_pos.y * hit_pos.y)));
                    float b_step = s49_shadow_scale * saturate(0.25 * h_dist0);
                    float3 sh_p = mad(((float3)(-b_step)), sdir, mad(((float3)(b_step)), sn_b, hit_pos));

                    bool int_1ffd = (interior_id == 0x1ffdu);
                    bool s22_int_or = int_1ffd || is_interior;

                    uint sss_flag_b = 0u;
                    bool s28_spec = false;
                    if (has_sss) {
                        uint4 buf_480 = table_vsharp(4u, 0x0480u);
                        uint4 buf_0c0 = table_vsharp(4u, 0x00c0u);
                        uint idx0c = sbuf_u1(buf_480, 0x000cu) >> 16;
                        uint w0c = lane_u1(buf_0c0, (idx0c << 5) + 0x18u);
                        sss_flag_b = bitfieldExtract(w0c, 20, 1);
                        s28_spec = (w0c & 0x00300000u) == 0x00200000u;
                    }

                    float4 r0 = sbuf_f4(cb_s5_200, 0x0000u);
                    float4 r1 = sbuf_f4(cb_s5_200, 0x0010u);
                    float4 r2 = sbuf_f4(cb_s5_200, 0x0020u);
                    float4 sc0 = sbuf_f4(cb_s5_200, 0x0090u);
                    float4 sc1 = sbuf_f4(cb_s5_200, 0x00a0u);
                    float4 sc2 = sbuf_f4(cb_s5_200, 0x00b0u);
                    float4 sc3 = sbuf_f4(cb_s5_200, 0x00c0u);
                    float4 of0 = sbuf_f4(cb_s5_200, 0x00d0u);
                    float4 of1 = sbuf_f4(cb_s5_200, 0x00e0u);
                    float4 of2 = sbuf_f4(cb_s5_200, 0x00f0u);
                    float4 of3 = sbuf_f4(cb_s5_200, 0x0100u);
                    float csm_lim = mad(sbuf_f1(cb_s5_200, 0x0178u), -0.5, 0.5);

                    float3 ls = float3(
                        mad(r2.x, sh_p.z, mad(r1.x, sh_p.y, r0.x * sh_p.x)),
                        mad(r2.y, sh_p.z, mad(r1.y, sh_p.y, r0.y * sh_p.x)),
                        mad(r2.z, sh_p.z, mad(r1.z, sh_p.y, r0.z * sh_p.x))
                    );

                    float3 c0p = mad(sc0.xyz, ls, of0.xyz);
                    float3 c1p = mad(sc1.xyz, ls, of1.xyz);
                    float3 c2p = mad(sc2.xyz, ls, of2.xyz);
                    float3 c3p = mad(sc3.xyz, ls, of3.xyz);
                    float m0p = max(abs(c0p.x), abs(c0p.y));
                    float m1p = max(abs(c1p.x), abs(c1p.y));
                    float m2p = max(abs(c2p.x), abs(c2p.y));
                    float m3p = max(abs(c3p.x), abs(c3p.y));

                    uint mask_c = 8u;
                    if (m0p < csm_lim) {
                        mask_c = (sbuf_u1(buf_2e0, 0x052cu) == 0x3f800000u) ? 9u : 8u;
                    }
                    if (m1p < csm_lim) mask_c |= 2u;
                    if (m2p < csm_lim) mask_c |= 4u;

                    float4 f_m0 = sbuf_f4(cb_s5_200, 0x0250u);
                    float4 f_m1 = sbuf_f4(cb_s5_200, 0x0260u);
                    float4 f_m2 = sbuf_f4(cb_s5_200, 0x0270u);
                    float4 f_m3 = sbuf_f4(cb_s5_200, 0x0280u);
                    if (asuint(f_m3.w) != 0u) {
                        float4 fp = mad(f_m2, ((float4)(sh_p.z)), mad(f_m1, ((float4)(sh_p.y)), mad(f_m0, ((float4)(sh_p.x)), f_m3)));
                        if (!(0.0 <= fp.z && abs(fp.x) < fp.w && abs(fp.y) < fp.w)) {
                            mask_c = 8u;
                        }
                    }

                    uint ci_sel = uint(firstbitlow(mask_c));
                    float3 cp = (ci_sel == 0u) ? c0p : ((ci_sel == 1u) ? c1p : ((ci_sel == 2u) ? c2p : c3p));
                    float mp = (ci_sel == 0u) ? m0p : ((ci_sel == 1u) ? m1p : ((ci_sel == 2u) ? m2p : m3p));

                    Cb raw_s5_200 = struct_to_raw(cb_s5_200);
                    uint coff = ci_sel << 2;
                    float b_const = asfloat(buf_u1(raw_s5_200, coff + 272u));
                    float b_slope = asfloat(buf_u1(raw_s5_200, coff + 288u));
                    if (s22_int_or) {
                        float b_mul = asfloat(buf_u1(raw_s5_200, coff + 320u));
                        b_slope *= b_mul;
                        b_const *= b_mul;
                    }
                    float b_max = asfloat(buf_u1(raw_s5_200, coff + 304u));

                    float ndl_raw = mad(sdir.x, surf_n.x, mad(sdir.y, surf_n.y, sdir.z * surf_n.z));
                    float2 csm_uv = float2(0.5 + cp.x, 0.25 * ((0.5 + float(int(ci_sel))) + cp.y));

                    TSharp tex_720 = table_tsharp(4u, 0x0720u);
                    TSharp tex_5a0 = table_tsharp(4u, 0x05a0u);
                    float t_depth = sample2D_lz(tex_720, S_CLAMP_POINT_14, csm_uv).x;

                    float scale_1ffd = int_1ffd ? 0.25 : 1.0;
                    b_slope *= scale_1ffd;
                    b_const *= scale_1ffd;
                    bool use_spec_b = (ci_sel == 0u) && s28_spec && (ndl_raw > 0.0);
                    float one_m_ndl = 1.0 - abs(ndl_raw);
                    float k_b = use_spec_b ? mad(7.0, one_m_ndl, 2.25) : 0.25;
                    float b_c_use = use_spec_b ? (mad(7.0, one_m_ndl, 2.0) * b_const) : b_const;
                    float inv_p150 = 1.0 / sbuf_f1(cb_s5_200, 0x0150u);
                    float b_tot = min(mad(b_slope, saturate(1.0 + ndl_raw) * inv_p150, b_const), b_max) * k_b;
                    float dref = (cp.z - b_c_use) - b_tot;

                    float csm_s = sample2D_c_lz(tex_5a0, S_CMP_CLAMP_18, csm_uv, dref);
                    if (t_depth < dref) {
                        TSharp tex_6a0 = table_tsharp(4u, 0x06a0u);
                        sun_trans_col = sample2D_lz(tex_6a0, S_CLAMP_LIN_14, csm_uv).rgb;
                    }
                    if (sss_flag_b != 0u) {
                        float sn = saturate(5.0 * ndl_raw);
                        csm_s *= saturate(mad(-(sn * sn), mad(-2.0, sn, 3.0), 1.0));
                    }

                    bool out_last = (float(int(ci_sel)) == (asfloat(csm_cnt) - 1.0)) && (0.5 < mp);
                    if (!out_last) {
                        bool c3_f = (ci_sel == 3u) && ((sbuf_u1(cb_s5_200, 0x01c8u) & 1u) != 0u);
                        bool keep_v = (16.0 < h_dist0 && is_interior) || c3_f;
                        cur_vis = min(csm_s, keep_v ? cur_vis : csm_s);
                    }
                }
            }

            float v56_s = (cloud_sh * hit_vis_atten) * cur_vis;
            if (((s53_flags >> 11) & 1u) != 0u) {
                uint f70c = sbuf_u1(buf_2e0, 0x070cu);
                float sv = (((s53_flags >> 7) & 1u) != 0u) ? v56_s : (v56_s * (is_interior ? 0.0 : 1.0));
                sun_atten = (((f70c >> 6) & 1u) == 0u) ? 0.0 : sv;
            } else {
                sun_atten = 0.0;
            }
        }

        
        float l_fade = sbuf_f1(buf_280, 0x06fcu) * (1.0 - v15_dist_fade);
        float sun_scale = sbuf_f1(buf_280, 0x0710u) * (sun_ok ? 1.0 : 0.0);
        bool local_en = ((s53_flags >> 1) & 1u) != 0u;
        float local_scale = (has_lights && local_en) ? l_fade : 0.0;

        float3 w_s_hit, w_t_hit;
        eval_water_media(hit_pos_rel.xy, cb_bc0, w_s_hit, w_t_hit);
        float v23_l = (surf_rough_clamped > 0.0) ? max(v23_bias, 0.5 * hit_dist) : v23_bias;

        
        float3 direct_acc = ((float3)(0.0));
        if (sun_ok && sun_scale > 0.0) {
            TSharp tex_a60 = table_tsharp(4u, 0x0a60u);
            uint4 buf_340 = table_vsharp(4u, 0x0340u);
            TSharp tex_780 = table_tsharp(4u, 0x0780u);
            uint4 buf_s5_020 = table_vsharp(5u, 0x0020u);

            float lut_u = exp2(0.25 * LOG2(asfloat(0x3903126fu) * hit_pos_rel.z));
            float3 sun_t = sample1D_lz(tex_a60, S_CLAMP_LIN_14, lut_u).rgb;
            float sun_b4 = sbuf_f1(buf_340, 0x00b4u);
            float4 sun_c4 = sbuf_f4(buf_s5_020, 0x013cu);
            float3 sun_d = sbuf_f4(buf_s5_020, 0x0120u).xyz;
            float2 tint_yz = sbuf_f2(buf_s5_020, 0x014cu);

            float ndl = mad(-sun_d.x, surf_n.x, mad(-sun_d.y, surf_n.y, -(sun_d.z * surf_n.z)));
            float sn = sqrt(abs(ndl));
            sn = (0.0 <= ndl) ? sn : -sn;
            float2 brdf_lut = sample2D_lz(tex_780, S_CLAMP_LIN_14, float2(mad(0.5, sn, 0.5), 1.0)).xy;

            float f_int = is_interior ? 1.0 : 0.0;
            float f_ext = 1.0 - f_int;
            float3 int_tint = float3(
                mad(sun_c4.w, f_int, f_ext),
                mad(tint_yz.x, f_int, f_ext),
                mad(tint_yz.y, f_int, f_ext)
            );
            float3 s_col = (((((sun_trans_col * sun_atten) * sun_scale) * sun_b4) * sun_c4.xyz) * sun_t) * int_tint;

            if (water_depth > 0.0 && max(s_col.x, max(s_col.y, s_col.z)) > 0.0) {
                float w_len = max(0.0, water_depth * (1.0 / max(asfloat(0x38d1b717u), -sun_d.z)));
                float nd_w = clamp(mad(sun_d.x, -0.0, mad(sun_d.y, -0.0, -sun_d.z)), asfloat(0x38d1b717u), 1.0);
                float om = 1.0 - nd_w;
                float om2 = om * om;
                float fw = mad(-(asfloat(0x3f7ae148u) * om2) * om2, om, asfloat(0x3f7ae148u));
                s_col = (exp2((asfloat(0xbfb8aa3bu) * w_t_hit) * w_len) * s_col) * fw;
            }

            bool use_sss = (v43_sss_flag == 16u) && (v39_sss > 0.0);
            float k_diff = use_sss ? (asfloat(0x3ea2f983u) * v42_diff_k) : asfloat(0x3ea2f983u);
            float k_sss = use_sss ? (asfloat(0x3f747643u) * v39_sss) : 0.0;
            direct_acc = s_col * mad(k_sss, brdf_lut.y, k_diff * brdf_lut.x);
        }

        
        if (has_lights && local_en && local_scale > 0.0) {
            Rows buf_320 = table_rows(4u, 0x0320u);
            Rows buf_360 = table_rows(4u, 0x0360u);
            Pairs buf_000 = table_pairs(4u, 0x0000u);
            TSharp tex_780 = table_tsharp(4u, 0x0780u);

            EACH_LIGHT(w, bit, w0_hi, word_mask, buf_3e0, base_idx)

                    uint lidx = (w << 5) + bit;
                    uint lbase = (lidx << 9) + 0xfffff000u;
                    uint4 ld0 = row_u4(buf_320, lbase, 0x00u);
                    uint4 ld1 = row_u4(buf_320, lbase, 0x10u);
                    uint4 ld2 = row_u4(buf_320, lbase, 0x20u);

                    float3 l_vec = asfloat(ld0.xyz) - hit_pos;
                    float l_dist2 = mad(l_vec.z, l_vec.z, mad(l_vec.x, l_vec.x, l_vec.y * l_vec.y));
                    float3 l_dir = l_vec * rsqrt(l_dist2);

                    float2 d0_xy = unpackHalf2x16(ld1.y);
                    float d0_z = unpackHalf2x16(ld1.z).x;
                    float3 ax0 = float3(d0_xy.x, d0_xy.y, d0_z) * rsqrt(mad(d0_xy.x, d0_xy.x, mad(d0_z, d0_z, d0_xy.y * d0_xy.y)));

                    float2 d1_xy = unpackHalf2x16(ld2.x);
                    float d1_z = unpackHalf2x16(ld2.y).x;
                    float3 ax1 = float3(d1_xy.x, d1_xy.y, d1_z) * rsqrt(mad(d1_xy.x, d1_xy.x, mad(d1_z, d1_z, d1_xy.y * d1_xy.y)));

                    float3 ax2 = float3(
                        mad(-ax1.y, ax0.z, ax1.z * ax0.y),
                        mad(-ax1.z, ax0.x, ax1.x * ax0.z),
                        mad(-ax1.x, ax0.y, ax1.y * ax0.x)
                    );
                    float rad_x = unpackHalf2x16(ld2.w).x;

                    float clip_w = 0.0;
                    if (((ld1.z >> 17) & 1u) == 0u) {
                        uint4 ld60 = row_u4(buf_320, lbase, 0x60u);
                        if (((ld60.w >> 24) & 1u) == 0u) {
                            uint l_int = ld60.z >> 16;
                            bool int_mismatch = (interior_id != 0x1ffeu)
                                && (l_int != interior_id)
                                && ((interior_id != 0x1ffdu) || (l_int != 0u && l_int != 0x1fffu && l_int != 0x1ffdu));
                            bool skip_light = false;
                            if (int_mismatch) {
                                uint sh_idx = bitfieldExtract(ld1.x, 9, 9);
                                bool portal_ok = false;
                                if (((ld60.w >> 25) & 1u) == 0u && sh_idx != 0x1ffu
                                    && (float(ld60.x >> 24) * asfloat(0x3b808081u) > asfloat(0x3f7d70a4u))) {
                                    portal_ok = ((lane_u1(buf_000, sh_idx * 0x88u) >> 7) & 1u) != 0u;
                                }
                                skip_light = !portal_ok;
                            }
                            if (!skip_light) {
                                bool b20_z = ((ld1.z >> 20) & 1u) == 0u;
                                bool b21_o = ((ld1.z >> 21) & 1u) != 0u;
                                float base_w = b21_o ? ((b20_z && !is_interior) ? 1.0 : 0.0) : ((b20_z || is_interior) ? 1.0 : 0.0);
                                float cw = base_w;
                                if (((ld1.z >> 24) & 1u) != 0u) {
                                    uint cnt = lane_u1(buf_320, lbase + 0x3cu) >> 24;
                                    float mask = 1.0;
                                    if (cnt > 0u) {
                                        uint n = min(cnt, 8u);
                                        COMPACT for (uint i = 0u; i < n; i++) {
                                            float4 pl = plane_f4(buf_320, lbase, i);
                                            float dp = saturate(mad(-pl.x, l_vec.x, mad(-pl.y, l_vec.y, mad(-pl.z, l_vec.z, pl.w))));
                                            float dp2 = dp * dp;
                                            mask = (i == 0u) ? dp2 : (dp2 * mask);
                                        }
                                        if (cnt > 8u) mask = 0.0 * mask;
                                    }
                                    if (((ld1.z >> 27) & 1u) != 0u) mask = 1.0 - mask;
                                    cw = mask * base_w;
                                }
                                float lum_s = unpackHalf2x16((ld1.x >> 17) & 0x7fe0u).x;
                                float r_f = saturate(rad_x * (1.0 / max(asfloat(0x38d1b717u), asfloat(0x3851b717u) * v23_l)));
                                clip_w = (lum_s * cw) * r_f;
                            }
                        }
                    }

                    if (clip_w == 0.0) continue;

                    
                    uint sh_idx = bitfieldExtract(ld1.x, 9, 9);
                    float sh_vis = 1.0;
                    if (sh_idx != 0x1ffu) {
                        uint sb = sh_idx * 0x88u;
                        uint2 sh_h = head_u2(buf_000, sb);
                        float ndl_s = mad(surf_n.x, l_dir.x, mad(surf_n.y, l_dir.y, surf_n.z * l_dir.z));
                        float s_bias = (v43_sss_flag != 0u && ndl_s <= 0.0) ? asfloat(0x3d99999au) : 0.0;

                        Picked sh_tex = bindless_tsharp(sh_h.y);
                        float4 sh_30 = pair_f4(buf_000, sb, 0x30u);
                        float4 sh_org = sbuf_f4(buf_280, 0x00d8u);
                        float4 sh_m0 = pair_f4(buf_000, sb, 0x10u);
                        float4 sh_m1 = pair_f4(buf_000, sb, 0x20u);
                        float sh_5c = lane_f1(buf_000, sb + 0x5cu);
                        float sh_64 = lane_f1(buf_000, sb + 0x64u);

                        float3 sp = (hit_pos + sh_30.yzw) + sh_org.yzw;
                        if ((sh_h.x & 3u) == 3u) {
                            float sx = mad(sh_m0.x, sp.x, mad(sh_m0.y, sp.y, sh_m0.z * sp.z)) * 0.5;
                            float sy = mad(sh_m0.w, sp.x, mad(sh_m1.x, sp.y, sh_m1.y * sp.z)) * 0.5;
                            float sz = mad(sh_m1.z, sp.x, mad(sh_m1.w, sp.y, sh_30.x * sp.z));
                            float inv_neg_z = 1.0 / (-sz);
                            float dist_s = sqrt(mad(sp.z, sp.z, mad(sp.x, sp.x, sp.y * sp.y))) - s_bias;
                            float dref = mad(sh_5c, dist_s, -sh_64);
                            sh_vis = sample2D_c_lz(sh_tex, S_CMP_CLAMP_18, float2(mad(sx, inv_neg_z, 0.5), mad(-sy, inv_neg_z, 0.5)), dref);
                        } else {
                            float3 lp = float3(
                                mad(sh_m0.x, sp.x, mad(sh_m0.y, sp.y, sh_m0.z * sp.z)),
                                mad(sh_m0.w, sp.x, mad(sh_m1.x, sp.y, sh_m1.y * sp.z)),
                                mad(sh_m1.z, sp.x, mad(sh_m1.w, sp.y, sh_30.x * sp.z))
                            );
                            float l2 = mad(lp.z, lp.z, mad(lp.x, lp.x, lp.y * lp.y));
                            float3 ld_n = lp * rsqrt(l2);
                            float dist_s = sqrt(l2) - s_bias;
                            float3 cp = cube_proj_half(-ld_n);
                            uint layer = f2uSat(cp.z) >> bitfieldExtract(sh_h.x, 6, 1);
                            float dref = mad(sh_5c, dist_s, -sh_64);
                            sh_vis = sample2DArr_c_lz(sh_tex, S_CMP_CLAMP_18, float3(cp.xy, float(layer)), dref);
                        }
                        float sh_str = float(lane_u1(buf_320, lbase + 0x60u) >> 24);
                        sh_vis = mad((sh_vis - 1.0) * asfloat(0x3b808081u), sh_str, 1.0);
                    }
                    uint2 ld60_2 = row_u2(buf_320, lbase, 0x60u);
                    sh_vis = mad((sh_vis - 1.0) * asfloat(0x3b808081u), float(ld60_2.x >> 24), 1.0);
                    float sh_w = sh_vis * clip_w;
                    if (sh_w == 0.0) continue;

                    
                    uint4 ld50 = row_u4(buf_320, lbase, 0x50u);
                    uint4 ld30 = row_u4(buf_320, lbase, 0x30u);
                    uint4 ld40 = row_u4(buf_320, lbase, 0x40u);
                    uint4 ld70 = row_u4(buf_320, lbase, 0x70u);

                    uint ltype = ld1.z >> 30;
                    float rad_x2 = rad_x * rad_x;
                    float l_dot_ax0 = mad(l_vec.x, ax0.x, mad(l_vec.y, ax0.y, l_vec.z * ax0.z));
                    float ndl_l = mad(surf_n.x, l_dir.x, mad(surf_n.y, l_dir.y, surf_n.z * l_dir.z));
                    float mip_bias = float(bitfieldExtract(ld1.x, 18, 4));

                    uint tex_gobo = ld30.x & 0x00ffffffu;
                    uint tex_ies = ld40.w & 0x00ffffffu;
                    float s78_f = asfloat(ld50.z);
                    float inv_r2 = unpackHalf2x16(ld0.w).x;
                    float att_b = asfloat(ld30.z);
                    float att_a = unpackHalf2x16(ld30.w).x;

                    float l_att = 0.0;
                    float w_diff = 0.0;
                    float w_sss = 0.0;
                    float3 gobo_col = ((float3)(1.0));
                    float3 ies_col = ((float3)(1.0));
                    float fade_d2 = l_dist2;

                    if (ltype == 1u) {
                        float off_d = float(ld40.x >> 24) * asfloat(0x3b808081u);
                        float3 lv_off = mad(((float3)(off_d)), ax0, l_vec);
                        float d2_off = mad(v23_l, 0.25, mad(lv_off.x, lv_off.x, mad(lv_off.z, lv_off.z, lv_off.y * lv_off.y)) + rad_x2);
                        float inv_d2 = 1.0 / d2_off;
                        float r_rat = rad_x2 * inv_d2;
                        float sn = sqrt(abs(ndl_l));
                        sn = (0.0 <= ndl_l) ? sn : -sn;
                        float r_v = sqrt(saturate(mad(asfloat(0x3c257eb5u), rsqrt(r_rat), -asfloat(0x3c257eb5u))));
                        float2 lut = sample2D_lz(tex_780, S_CLAMP_LIN_14, float2(mad(0.5, sn, 0.5), r_v)).xy;

                        float r_f = saturate(mad(-inv_r2 * l_dist2, inv_r2 * l_dist2, 1.0));
                        float dist_att = saturate(mad(att_a, l_dist2, att_b));
                        float cone_c = saturate(mad(-l_dir.x, ax0.x, mad(-l_dir.y, ax0.y, -(l_dir.z * ax0.z))));
                        float2 cp = unpackHalf2x16(ld1.w);
                        cone_c = saturate(mad(cone_c, cp.x, cp.y));
                        float c2 = cone_c * cone_c;
                        float smooth_c = mad(c2 * c2, mad(-2.0, c2, 3.0), cone_c - c2);

                        float3 perp = mad(((float3)(l_dot_ax0)), ax0, -l_vec);
                        float perp_len = sqrt(mad(perp.z, perp.z, mad(perp.x, perp.x, perp.y * perp.y)));
                        float2 p59 = unpackHalf2x16(ld50.w);
                        float t_s = saturate(max(0.0, mad(1.0, -p59.y, -l_dot_ax0)) * p59.x);
                        float2 p85 = unpackHalf2x16(ld40.y);
                        float t_sm = mad((t_s * t_s) * (p85.x - p85.y), mad(-2.0, t_s, 3.0), p85.y);
                        float rad_s = saturate(t_sm * perp_len);
                        float rad_att = mad(-(rad_s * rad_s), mad(-2.0, rad_s, 3.0), 1.0);

                        l_att = (s78_f * r_rat) * (((((r_f * r_f) * sh_w) * dist_att) * cone_c) * smooth_c * rad_att);
                        w_diff = l_att * lut.x;
                        w_sss = l_att * lut.y;

                        if (tex_gobo != 0u) {
                            float2 g_s = unpackHalf2x16(ld70.x) * 0.5;
                            float2 g_f = unpackHalf2x16(ld2.z);
                            float dz = mad(l_dir.x, ax0.x, mad(l_dir.y, ax0.y, l_dir.z * ax0.z)) * g_f.y;
                            float dx = mad(l_dir.x, ax2.x, mad(l_dir.y, ax2.y, l_dir.z * ax2.z)) * g_f.x;
                            float dy = mad(l_dir.x, ax1.x, mad(l_dir.y, ax1.y, l_dir.z * ax1.z)) * g_f.x;
                            float inv_dz = 1.0 / dz;
                            float2 guv = float2(mad(g_s.x, dx * inv_dz, 0.5), mad(-(dy * inv_dz), g_s.y, 0.5));
                            gobo_col = sample2D_lz(bindless_tsharp(tex_gobo), S_BORDER_LIN_18, guv).rgb;
                        }
                        if (tex_ies != 0u) {
                            float d_ax = -l_dot_ax0 - off_d;
                            float inv_1d = 1.0 / (1.0 + d_ax);
                            float lod_i = saturate(d_ax * unpackHalf2x16(ld50.x).x) * mip_bias;
                            float2 s45 = unpackHalf2x16(ld70.y);
                            float2 s46 = unpackHalf2x16(ld70.z);
                            float px = mad(-lv_off.x, ax2.x, mad(-lv_off.y, ax2.y, -(lv_off.z * ax2.z))) * s45.x;
                            float py = mad(-lv_off.x, ax1.x, mad(-lv_off.y, ax1.y, -(lv_off.z * ax1.z))) * s45.y;
                            ies_col = sample2D_l(bindless_tsharp(tex_ies), S_CLAMP_LIN_18, float2(mad(px, inv_1d, s46.x), mad(-py, inv_1d, s46.y)), lod_i).rgb;
                        }
                    } else if (ltype == 0u) {
                        float r_rat = (1.0 / mad(v23_l, 0.25, l_dist2)) * rad_x2;
                        float sn = sqrt(abs(ndl_l));
                        sn = (0.0 <= ndl_l) ? sn : -sn;
                        float r_v = sqrt(saturate(mad(asfloat(0x3c257eb5u), rsqrt(r_rat), -asfloat(0x3c257eb5u))));
                        float2 lut = sample2D_lz(tex_780, S_CLAMP_LIN_14, float2(mad(0.5, sn, 0.5), r_v)).xy;

                        float r_f = saturate(mad(-inv_r2 * l_dist2, inv_r2 * l_dist2, 1.0));
                        float dist_att = saturate(mad(att_a, l_dist2, att_b));
                        l_att = (s78_f * r_rat) * (((r_f * r_f) * sh_w) * dist_att);
                        w_diff = l_att * lut.x;
                        w_sss = l_att * lut.y;

                        float3 cdir = float3(
                            mad(l_dir.x, ax2.x, mad(l_dir.y, ax2.y, l_dir.z * ax2.z)),
                            -mad(l_dir.x, ax1.x, mad(l_dir.y, ax1.y, l_dir.z * ax1.z)),
                            mad(l_dir.x, ax0.x, mad(l_dir.y, ax0.y, l_dir.z * ax0.z))
                        );
                        if (tex_gobo != 0u) {
                            gobo_col = sampleCube_lz(bindless_tsharp(tex_gobo), S_CLAMP_LIN_14, cube_at(cdir)).rgb;
                        }
                        if (tex_ies != 0u) {
                            ies_col = sampleCube_l(bindless_tsharp(tex_ies), S_WRAP_LIN_18, cube_at(cdir), 40.0 * rad_x).rgb;
                        }
                    } else if (ltype == 2u) {
                        float len_y = unpackHalf2x16(ld2.w).y;
                        float half_l = 0.5 * len_y;
                        float3 p0 = mad(((float3)(-half_l)), ax0, asfloat(ld0.xyz));
                        float3 seg = ax0 * len_y;
                        float3 to_w = hit_pos - p0;
                        float seg_len2 = mad(seg.x, seg.x, mad(seg.z, seg.z, seg.y * seg.y));
                        float t_seg = saturate(mad(to_w.x, seg.x, mad(to_w.y, seg.y, to_w.z * seg.z)) * (1.0 / seg_len2));
                        float3 cl_p = mad(((float3)(t_seg)), seg, p0);
                        float3 cl_v = cl_p - hit_pos;
                        float cl_d2 = mad(cl_v.x, cl_v.x, mad(cl_v.z, cl_v.z, cl_v.y * cl_v.y));
                        float3 cl_dir = cl_v * rsqrt(cl_d2);
                        float ndl_c = mad(surf_n.x, cl_dir.x, mad(surf_n.y, cl_dir.y, surf_n.z * cl_dir.z));

                        float r_rat = rad_x2 * (1.0 / mad(v23_l, 0.25, cl_d2));
                        float sn = sqrt(abs(ndl_c));
                        sn = (0.0 <= ndl_c) ? sn : -sn;
                        float r_v = sqrt(saturate(mad(asfloat(0x3c257eb5u), rsqrt(r_rat), -asfloat(0x3c257eb5u))));
                        float2 lut = sample2D_lz(tex_780, S_CLAMP_LIN_14, float2(mad(0.5, sn, 0.5), r_v)).xy;

                        float r_f = saturate(mad(-(cl_d2 * inv_r2), cl_d2 * inv_r2, 1.0));
                        float dist_att = saturate(mad(cl_d2, att_a, att_b));
                        l_att = (s78_f * r_rat) * (((r_f * r_f) * sh_w) * dist_att);
                        w_diff = l_att * lut.x;
                        w_sss = l_att * lut.y;
                        fade_d2 = cl_d2;

                        float k_c = float(ld30.x >> 24) * asfloat(0x3b808081u);
                        float3 c_v = mad(((float3)(k_c)), asfloat(ld0.xyz) - cl_p, cl_v);
                        float3 cdir = float3(
                            mad(c_v.x, ax2.x, mad(c_v.y, ax2.y, c_v.z * ax2.z)),
                            -mad(c_v.x, ax1.x, mad(c_v.y, ax1.y, c_v.z * ax1.z)),
                            mad(c_v.x, ax0.x, mad(c_v.y, ax0.y, c_v.z * ax0.z))
                        );
                        if (tex_gobo != 0u) {
                            gobo_col = sampleCube_lz(bindless_tsharp(tex_gobo), S_CLAMP_LIN_14, cube_at(cdir)).rgb;
                        }
                        if (tex_ies != 0u) {
                            ies_col = sampleCube_l(bindless_tsharp(tex_ies), S_WRAP_LIN_18, cube_at(cdir), 40.0 * rad_x).rgb;
                        }
                    } else if (l_dot_ax0 < 0.0) {
                        float r_f = saturate(mad(-(inv_r2 * l_dist2), inv_r2 * l_dist2, 1.0));
                        float dist_att = saturate(mad(att_a, l_dist2, att_b));
                        float proj_u = mad(-l_vec.x, ax1.x, mad(-l_vec.y, ax1.y, -(l_vec.z * ax1.z)));
                        float proj_v = mad(-l_vec.x, ax2.x, mad(-l_vec.y, ax2.y, -(l_vec.z * ax2.z)));
                        float half_u = rad_x;
                        float half_v = unpackHalf2x16(ld2.w).y;

                        float su = (0.0 <= proj_u) ? half_u : -half_u;
                        float sv = (0.0 <= proj_v) ? half_v : -half_v;

                        float3 e_u = mad(((float3)(-su)), ax1, mad(((float3)(-proj_v)), ax2, -l_vec));
                        e_u *= rsqrt(mad(e_u.x, e_u.x, mad(e_u.z, e_u.z, e_u.y * e_u.y)));
                        float du_s = mad(e_u.x, ax1.x, mad(e_u.y, ax1.y, e_u.z * ax1.z));
                        du_s = (0.0 <= proj_u) ? -du_s : du_s;
                        float2 cp_u = unpackHalf2x16(ld1.w);
                        float w_u = saturate(mad(du_s, cp_u.x, cp_u.y));

                        float3 e_v = mad(((float3)(-sv)), ax2, mad(((float3)(-proj_u)), ax1, -l_vec));
                        e_v *= rsqrt(mad(e_v.x, e_v.x, mad(e_v.z, e_v.z, e_v.y * e_v.y)));
                        float dv_s = mad(e_v.x, ax2.x, mad(e_v.y, ax2.y, e_v.z * ax2.z));
                        dv_s = (0.0 <= proj_v) ? -dv_s : dv_s;
                        float2 cp_v = unpackHalf2x16(ld2.z);
                        float w_v = saturate(mad(dv_s, cp_v.x, cp_v.y));

                        float3 ux = ax1 * half_u;
                        float3 vx = ax2 * half_v;
                        float3 c0 = normalize(l_vec - ux - vx);
                        float3 c1 = normalize(l_vec + ux - vx);
                        float3 c2 = normalize(l_vec + ux + vx);
                        float3 c3 = normalize(l_vec - ux + vx);

                        float3 n0 = normalize(cross(c0, c1));
                        float3 n1 = normalize(cross(c1, c2));
                        float3 n2 = normalize(cross(c2, c3));
                        float3 n3 = normalize(cross(c3, c0));

                        float sa = max(0.0, asfloat(0xc0c90fdbu)
                                 + acos_neg_approx(dot(n0, n1))
                                 + acos_neg_approx(dot(n1, n2))
                                 + acos_neg_approx(dot(n2, n3))
                                 + acos_neg_approx(dot(n3, n0)));

                        float d_c0 = dot(surf_n, c0);
                        float d_c1 = dot(surf_n, c1);
                        float d_c2 = dot(surf_n, c2);
                        float d_c3 = dot(surf_n, c3);
                        float pos_s = saturate(d_c0) + saturate(d_c1)
                                    + saturate(d_c2) + saturate(d_c3)
                                    + saturate(ndl_l) * 4.0;
                        float neg_s = saturate(-d_c0) + saturate(-d_c1)
                                    + saturate(-d_c2) + saturate(-d_c3);

                        float f_uv = (r_f * w_u) * w_v;
                        l_att = (((((s78_f * sh_w) * dist_att) * mad(-2.0, w_u, 3.0)) * mad(-2.0, w_v, 3.0)) * (f_uv * f_uv)) * sa;
                        w_diff = (asfloat(0x3d22f983u) * l_att) * pos_s;
                        w_sss = (asfloat(0x3da2f983u) * l_att) * neg_s;

                        if (tex_gobo != 0u) {
                            float2 g76 = unpackHalf2x16(ld50.x);
                            float2 g44 = unpackHalf2x16(ld70.x);
                            float inv_1d = (1.0 / (1.0 - l_dot_ax0)) * 0.5;
                            float2 guv = float2(
                                mad((proj_v * g76.y) * g44.x, inv_1d, 0.5),
                                mad(-((proj_u * g76.x) * g44.y), inv_1d, 0.5)
                            );
                            gobo_col = sample2D_lz(bindless_tsharp(tex_gobo), S_CLAMP_LIN_14, guv).rgb;
                        }
                        if (tex_ies != 0u) {
                            float2 s45 = unpackHalf2x16(ld70.y);
                            float2 s46 = unpackHalf2x16(ld70.z);
                            float2 g76 = unpackHalf2x16(ld50.x);
                            float inv_1d = 1.0 / (1.0 - l_dot_ax0);
                            float lod_i = saturate((-l_dot_ax0 * (g76.x + g76.y)) * 0.5) * mip_bias;
                            ies_col = sample2D_l(bindless_tsharp(tex_ies), S_CLAMP_LIN_18,
                                                 float2(mad(proj_v * s45.x, inv_1d, s46.x), mad(-(proj_u * s45.y), inv_1d, s46.y)),
                                                 lod_i).rgb;
                        }
                    }

                    
                    float ies_w = float(bitfieldExtract(ld50.y, 9, 8)) * asfloat(0x3b808081u);
                    ies_col = mad(ies_col, ((float3)(ies_w)), ((float3)(1.0 - ies_w)));
                    float4 c4 = light_colour(buf_360, ld1.x & 0x1ffu);
                    float3 lcol = c4.rgb * c4.w;

                    if (tex_gobo != 0u) {
                        uint g_tint = ld40.x & 0x00ffffffu;
                        if (g_tint != 0u) {
                            float3 gt = float3(float(g_tint & 0xffu), float((g_tint >> 8) & 0xffu), float((g_tint >> 16) & 0xffu));
                            gobo_col = clamp(mad(gt, ((float3)(asfloat(0x3b808081u))), ((float3)(1.0 - gobo_col.y))), ((float3)(0.0)), ((float3)(1.0))) * gobo_col.x;
                        }
                        float g_fade = saturate(mad(unpackHalf2x16(ld30.y).x, fade_d2, asfloat(ld60_2.y)));
                        gobo_col = mad(((float3)(g_fade)), 1.0 - gobo_col, gobo_col);
                        lcol *= gobo_col;
                    }

                    bool hit_uw = water_depth > 0.0;
                    bool light_uw = ((ld1.z >> 18) & 1u) != 0u;
                    float3 w_att = ((float3)(1.0));
                    if (hit_uw || light_uw) {
                        float d_l = sqrt(l_dist2);
                        float path_w = hit_uw ? min(max(0.1, water_depth * (1.0 / max(asfloat(0x38d1b717u), l_dir.z))), d_l) : d_l;
                        w_att = exp2((asfloat(0xbfb8aa3bu) * w_t_hit) * path_w);
                        if (hit_uw != light_uw) {
                            float nz_w = max(0.0, light_uw ? -l_dir.z : l_dir.z);
                            if (light_uw) {
                                w_att *= (nz_w * nz_w) * nz_w;
                            } else {
                                float om = 1.0 - nz_w;
                                float om2 = om * om;
                                w_att *= mad(-(asfloat(0x3f7ae148u) * om2) * om2, om, asfloat(0x3f7ae148u));
                            }
                        }
                    }

                    lcol *= w_att;
                    if (tex_ies != 0u) {
                        lcol *= ies_col;
                    }
                    w_sss = (w_sss * asfloat(0x3b808081u)) * float((ld30.w >> 16) & 0xffu);

                    if (l_att > 0.0) {
                        lcol *= local_scale;
                        bool use_sss = (v43_sss_flag == 16u) && (v39_sss > 0.0);
                        float k_diff = use_sss ? (asfloat(0x3ea2f983u) * v42_diff_k) : asfloat(0x3ea2f983u);
                        float k_sss = use_sss ? (asfloat(0x3f747643u) * v39_sss) : 0.0;
                        direct_acc = mad(((float3)(mad(k_sss, w_sss, k_diff * w_diff))), lcol, direct_acc);
                    }
            EACH_LIGHT_END
        }

        diff_acc += direct_acc;

        
        if (local_en) {
            uint4 buf_2e0 = table_vsharp(4u, 0x02e0u);
            if (((sbuf_u1(buf_2e0, 0x070cu) >> 4) & 1u) != 0u && !is_interior) {
                int gx_i = int(ceil((mad(-16.0, trunc(world_origin.x * -0.0625), (hit_pos.x - 8.0) - world_origin.x)) * 0.0625)) + 15;
                int gy_i = int(ceil((mad(-16.0, trunc(world_origin.y * -0.0625), (hit_pos.y - 8.0) - world_origin.y)) * 0.0625)) + 15;
                int gz_i = int(ceil(hit_pos_rel.z * 0.0625)) + 1;
                if (((gx_i | gy_i | gz_i) >= 0) && max(gx_i, gy_i) < 30 && gz_i < 15) {
                    uint4 raw_1c0 = struct_to_raw(table_vsharp(4u, 0x01c0u));
                    uint cell_u = uint(gz_i) * 900u + uint(gy_i) * 30u + uint(gx_i);
                    uint n_items = min(buf_u1(raw_1c0, cell_u * 20u + 16u), 4096u);
                    int best_id = -1;
                    float best_w = 0.0;
                    if (n_items != 0u) {
                        Rows raw_080 = struct_to_raw(table_rows(4u, 0x0080u));
                        float best_score = 0.0;
                        uint cell5 = cell_u * 5u;
                        COMPACT for (uint i = 0u; i < n_items; i++) {
                            uint packed_id = buf_u1(raw_1c0, (cell5 + (i >> 1)) << 2);
                            uint id = bitfieldExtract(packed_id, int((i << 4) & 16u), 11);
                            uint off = id * 92u;
                            float4 f0 = asfloat(rec_u4(raw_080, off, 0u));
                            float3 f1 = asfloat(rec_u3(raw_080, off, 16u));
                            float f44 = asfloat(rec_u1(raw_080, off, 44u));
                            float2 f52 = asfloat(rec_u2(raw_080, off, 52u));
                            float4 f64 = asfloat(rec_u4(raw_080, off, 64u));

                            float3 dv = f0.xyz - hit_pos;
                            float d2 = mad(dv.x, dv.x, mad(dv.z, dv.z, dv.y * dv.y));
                            float inv_d = rsqrt(d2);
                            float3 dn = dv * inv_d;
                            float rf = d2 * (1.0 / (abs(f0.w) * abs(f0.w)));
                            float att = saturate(mad(-rf, rf, 1.0));
                            att *= att;

                            float pl_s = 1.0;
                            if ((abs(f64.x) + abs(f64.y) + abs(f64.z)) != 0.0) {
                                float p = saturate(mad(-dv.x, f64.x, mad(-dv.y, f64.y, mad(-dv.z, f64.z, f64.w))));
                                pl_s = p * p;
                            }
                            float cone = saturate((saturate(mad(-dn.x, f1.x, mad(-dn.y, f1.y, -(dn.z * f1.z)))) - f44) * f52.x);
                            float c2 = cone * cone;
                            float sm_c = mad(c2 * c2, mad(-2.0, c2, 3.0), cone - c2);
                            float w = ((att * cone) * sm_c) * pl_s;
                            float score = w * f52.y;
                            if (best_score < score) {
                                best_score = score;
                                best_id = int(id);
                                best_w = w;
                            }
                        }
                    }

                    if (best_id != -1 && best_w != 0.0) {
                        Rows raw_080 = struct_to_raw(table_rows(4u, 0x0080u));
                        TSharp tex_780 = table_tsharp(4u, 0x0780u);
                        uint off = uint(best_id) * 92u;
                        float3 lpos = asfloat(rec_u3(raw_080, off, 0u));
                        uint3 d80 = rec_u3(raw_080, off, 80u);
                        uint d28 = rec_u1(raw_080, off, 28u);
                        float d56 = asfloat(rec_u1(raw_080, off, 56u));

                        float3 dv = lpos - hit_pos;
                        float d2 = mad(dv.x, dv.x, mad(dv.z, dv.z, dv.y * dv.y));
                        float3 dn = dv * rsqrt(d2);
                        float rad_c = max(asfloat(0x3727c5acu), min(5.0, v23_l));
                        float rad2 = rad_c * rad_c;
                        float ndl_b = mad(surf_n.x, dn.x, mad(surf_n.y, dn.y, surf_n.z * dn.z));
                        float r_rat = rad2 * (1.0 / ((d2 + v23_l) + rad2));
                        float sn = sqrt(abs(ndl_b));
                        sn = (0.0 <= ndl_b) ? sn : -sn;
                        float r_v = sqrt(saturate(mad(asfloat(0x3c257eb5u), rsqrt(r_rat), -asfloat(0x3c257eb5u))));
                        float2 lut = sample2D_lz(tex_780, S_CLAMP_LIN_14, float2(mad(0.5, sn, 0.5), r_v)).xy;

                        float3 col = float3(float(d80.x & 0xffu), float((d80.x >> 8) & 0xffu), float((d80.x >> 16) & 0xffu)) * asfloat(0x3b808081u);
                        float scale_b = ((1.0 / rad2) * best_w) * r_rat;
                        float wd = scale_b * lut.x;
                        float ws = scale_b * lut.y;

                        if ((d28 & 0xffu) != 0xffu) {
                            TSharp tex_s5_180 = table_tsharp(5u, TEX_S5_PROJ_OFF);
                            float3 v70 = asfloat(rec_u3(raw_080, off, 16u));
                            float4 v76 = asfloat(rec_u4(raw_080, off, 32u));
                            float v33_s = asfloat(rec_u1(raw_080, off, 48u));
                            float3 v80 = float3(
                                mad(-v76.y, v70.z, v76.z * v70.y),
                                mad(-v76.z, v70.x, v76.x * v70.z),
                                mad(-v76.x, v70.y, v76.y * v70.x)
                            );
                            float inv_dz = 1.0 / (mad(v70.x, dn.x, mad(v70.y, dn.y, v70.z * dn.z)) * v33_s);
                            float dx = (mad(v80.x, dn.x, mad(v80.y, dn.y, v80.z * dn.z)) * 0.5) * v76.w;
                            float dy = (v76.w * mad(v76.x, dn.x, mad(v76.y, dn.y, v76.z * dn.z))) * 0.5;
                            float3 g3 = sample2DArr_lz(tex_s5_180, S_CLAMP_LIN_14, float3(mad(dx, inv_dz, 0.5), mad(-dy, inv_dz, 0.5), float(d28 & 0xffu))).rgb;
                            col *= g3;
                        }
                        if ((d80.y | d80.z) != 0u) {
                            TSharp tex_960 = table_tsharp(4u, 0x0960u);
                            TSharp tex_6c0 = table_tsharp(4u, 0x06c0u);
                            float2 uv_p = asfloat(d80.yz);
                            float3 c960 = sample2D_normal(tex_960, S_WRAP_LIN_14, uv_p).rgb;
                            float m6c0 = sample2D_normal(tex_6c0, S_WRAP_LIN_14, uv_p).x;
                            col = (c960 * col) * m6c0;
                        }

                        col *= (d56 * l_fade);
                        bool use_sss = (v43_sss_flag == 16u) && (v39_sss > 0.0);
                        float k_diff = use_sss ? (asfloat(0x3ea2f983u) * v42_diff_k) : asfloat(0x3ea2f983u);
                        float k_sss = use_sss ? (asfloat(0x3f747643u) * v39_sss) : 0.0;
                        diff_acc += col * mad(k_sss, ws, k_diff * wd);
                    }
                }
            }
        }
    }

    
    float4 f768 = sbuf_f4(buf_280, 0x0768u);
    float4 f7e0 = sbuf_f4(buf_280, 0x07e0u);
    float2 f748 = sbuf_f2(buf_280, 0x0748u);
    float dist_h = sqrt(mad(hit_pos.z, hit_pos.z, mad(hit_pos.x, hit_pos.x, hit_pos.y * hit_pos.y)));
    float d_att = saturate(mad(f768.z, dist_h, f768.w)) * saturate(mad(f768.x, dist_h, f768.y));
    diff_acc = mad(f7e0.rgb, ((float3)(is_interior ? d_att : 0.0)), diff_acc);

    if (interior_id == 0u && f748.x > 0.0) {
        float2 f760 = sbuf_f2(buf_280, 0x0760u);
        TSharp tex_8c0 = table_tsharp(4u, 0x08c0u);
        uint4 buf_2e0 = table_vsharp(4u, 0x02e0u);
        float4 uv_m = sbuf_f4(cb_bc0, 0x08b0u);
        float3 b_col = sample2D_lz(tex_8c0, S_BORDER_LIN_18, mad(uv_m.zw, hit_pos_rel.xy, uv_m.xy)).rgb;
        float4 b_add = sbuf_f4(cb_bc0, 0x0b40u);
        float4 b_rad = sbuf_f4(cb_bc0, 0x08d0u);

        float nz_up = saturate(surf_n.z + 0.0) * exp2(f748.y * LOG2(saturate(mad(f760.x, hit_pos_rel.z, f760.y))));
        b_col = mad(b_col, ((float3)(f748.x * d_att)), b_add.yzw);
        float rad_f = 1.0;
        if (b_rad.z != -1.0) {
            float2 dr = hit_pos_rel.xy - b_rad.xy;
            float t = saturate(mad(b_rad.z, sqrt(mad(dr.x, dr.x, dr.y * dr.y)), -b_rad.w) * (1.0 / (1.0 - b_rad.w)));
            rad_f = mad(t * t, mad(-2.0, t, 3.0), asfloat(0x38d1b717u));
        }
        float4 f4f8 = sbuf_f4(buf_2e0, 0x04f8u);
        diff_acc = mad(((b_col * canopy_ao) * f4f8.yzw) * nz_up, ((float3)(rad_f)), diff_acc);
    }
}


float acos_neg_approx(float x) {
    float ax = abs(x);
    float s = sqrt(1.0 - ax);
    float p = mad(-asfloat(0x3b8edf71u), ax, asfloat(0x3c9f7a3du));
    p = mad(p, ax, asfloat(0xbd38da84u));
    p = mad(p, ax, asfloat(0x3db42b3cu));
    p = mad(p, ax, asfloat(0xbe5bae85u));
    p = mad(p, ax, asfloat(0x3fc90fdbu));
    p = p * s;
    return (x < 0.0) ? p : (asfloat(0x40490fdbu) - p);
}


float eval_clip_planes(Rows buf_320, uint light_base, uint flags_s70, float3 l_vec) {
    float base_w = (((flags_s70 >> 20) & 1u) == 0u) ? 1.0 : 0.0;
    if (((flags_s70 >> 24) & 1u) == 0u) {
        return base_w;
    }
    uint cnt = lane_u1(buf_320, light_base + 0x3cu) >> 24;
    float mask = 1.0;
    if (cnt > 0u) {
        uint n = min(cnt, 8u);
        COMPACT for (uint i = 0u; i < n; i++) {
            float4 pl = plane_f4(buf_320, light_base, i);
            float d = saturate(mad(-pl.x, l_vec.x, mad(-pl.y, l_vec.y, mad(-pl.z, l_vec.z, pl.w))));
            float d2 = d * d;
            mask = (i == 0u) ? d2 : (d2 * mask);
        }
        if (cnt > 8u) {
            mask = 0.0 * mask;
        }
    }
    if (((flags_s70 >> 27) & 1u) != 0u) {
        mask = 1.0 - mask;
    }
    return base_w * mask;
}


void eval_atmo_segment(
    float3 pos_start,
    float3 ray_dir,
    float t_start,
    float step_len,
    float t_end,
    float dir_dot_sun,
    float2 cam_xy,
    float planet_r,
    float4 atmo,
    float3 world_origin,
    Cb cb_b80,
    Cb cb_bc0,
    Cb cb_ba0,
    uint4 buf_280,
    uint4 buf_2e0,
    float4 b80_e0,
    float4 b80_b0,
    float2 b80_c0,
    out float3 out_L,
    out float3 out_T
) {
    float t_mid = min(mad(0.5, step_len, t_start), t_end);
    float3 mid_pos = mad(((float3)(t_mid)), ray_dir, pos_start);
    float2 dxy = mid_pos.xy - cam_xy;
    float rz = planet_r + mid_pos.z;
    float mid_r = sqrt(mad(rz, rz, mad(dxy.x, dxy.x, dxy.y * dxy.y)));
    float mid_h = mid_r - planet_r;

    float u_c = saturate(b80_e0.x * t_start);
    float du = b80_b0.z - u_c;
    float curve_v;
    if (b80_b0.z > u_c) {
        curve_v = (b80_b0.z * u_c) * (1.0 / mad(b80_b0.w, du, u_c));
    } else {
        curve_v = mad((u_c - 1.0) * (1.0 - b80_b0.z),
                      1.0 / mad(-b80_b0.w, du, asfloat(0x3f800008u) - u_c),
                      1.0);
    }
    curve_v = saturate(curve_v + 0.0);

    TSharp tex_660 = table_tsharp(4u, 0x0660u);
    float h_u = sqrt(saturate(asfloat(0x3983126fu) * mid_h));
    float3 s_em = sample2D_lz(tex_660, S_CLAMP_LIN_14, float2(h_u, 0.125)).rgb;
    float3 ray_s = sample2D_lz(tex_660, S_CLAMP_LIN_14, float2(h_u, 0.375)).rgb;
    float3 sigma_t = sample2D_lz(tex_660, S_CLAMP_LIN_14, float2(h_u, 0.625)).rgb;

    float2 cb_480 = sbuf_f2(cb_bc0, 0x0480u);
    float hm_z_lim = sbuf_f1(buf_2e0, 0x06dcu);

    float d_scale = mad(b80_c0.y - b80_c0.x, saturate(mad(b80_e0.y, mid_r, b80_e0.z)), b80_c0.x)
                  * mad(b80_b0.y, curve_v, 1.0 - curve_v);
    s_em *= d_scale;
    ray_s *= d_scale;
    sigma_t *= d_scale;

    float v50 = max(ray_s.x, max(ray_s.y, ray_s.z));
    float v51 = cb_480.x * v50;

    
    float3 mie_s = ((float3)(0.0));
    float mie_max = 0.0;
    bool above_hm = true;
    if (hm_z_lim > mid_pos.z) {
        float2 hm_s = sbuf_f2(cb_bc0, 0x0210u);
        float2 hm_o = sbuf_f2(cb_bc0, 0x0220u);
        TSharp tex_5c0 = table_tsharp(4u, 0x05c0u);
        float2 hm_uv = float2(mad(hm_s.x, mid_pos.x, hm_o.x), mad(-hm_s.y, mid_pos.y, 1.0 - hm_o.y));
        float3 hm3 = sample2D_lz(tex_5c0, S_BORDER_LIN_18, hm_uv).rgb;
        float inv_th = 1.0 / (sbuf_f1(cb_bc0, 0x0a7cu) + asfloat(0x33d6bf95u));
        float hm_occ = hm3.y - sbuf_f1(cb_bc0, 0x0b30u);
        float gf = saturate((hm3.x - mid_pos.z) * inv_th) * hm3.z;
        if (gf > 0.0) {
            mie_s = sbuf_f4(cb_bc0, 0x0330u).rgb * gf;
            sigma_t = mad(sbuf_f4(cb_bc0, 0x0390u).rgb, ((float3)(gf)), sigma_t);
            mie_max = max(mie_s.x, max(mie_s.y, mie_s.z));
        }
        above_hm = !(mid_pos.z < hm_occ);
    }

    
    TSharp tex_640 = table_tsharp(4u, 0x0640u);
    float4 hf0 = sbuf_f4(cb_bc0, 0x0420u);
    float4 hf1 = sbuf_f4(cb_bc0, 0x0430u);
    float3 hf_col_s = sbuf_f4(cb_bc0, 0x0320u).rgb;
    float3 hf_col_t = sbuf_f4(cb_bc0, 0x0380u).rgb;
    float2 wind_xy = sbuf_f2(cb_bc0, 0x0848u);
    float noise_scale = sbuf_f1(cb_bc0, 0x03f0u);

    float h_inv = 1.0 - saturate(mid_h * (1.0 / atmo.x));
    float2 n_uv = mad(((float2)(noise_scale)), mad(wind_xy, ((float2)(h_inv)), mid_pos.xy), ((float2)(0.5)));
    float n_val = sample2D_lz(tex_640, S_WRAP_LIN_14, n_uv).x;

    float f0 = 1.0 - saturate(hf0.y * (mid_h - hf0.x));
    float f1 = 1.0 - saturate(hf1.y * (mid_h - hf1.x));
    float hf = mad(hf1.z, (f1 * f1) * f1, hf0.z * ((f0 * f0) * f0));
    sigma_t = mad(hf_col_t, ((float3)(hf)), sigma_t);
    float3 hf_s = hf_col_s * hf;
    mie_s += hf_s;
    float v57 = max(hf_s.x, max(hf_s.y, hf_s.z)) + mie_max;

    float cn_d = 0.0;
    if (n_val != 0.0) {
        float c_cut = sbuf_f1(cb_bc0, 0x083cu) + asfloat(0xbd4ccccdu);
        float c_mul = sbuf_f1(cb_bc0, 0x0a9cu);
        float c_h = saturate(atmo.z * (mid_h - atmo.x));
        cn_d = c_mul * ((1.0 - saturate(20.0 * (c_h - c_cut))) * n_val);
    }
    float3 cn_col_s = sbuf_f4(cb_bc0, 0x0340u).rgb;
    float3 cn_col_t = sbuf_f4(cb_bc0, 0x03a0u).rgb;
    sigma_t = mad(cn_col_t, ((float3)(cn_d)), sigma_t);
    float3 cn_s = cn_col_s * cn_d;
    mie_s += cn_s;
    v57 += max(cn_s.x, max(cn_s.y, cn_s.z));
    v51 = mad(cb_480.y, v57, v51);
    v57 += v50;

    
    float3 mid_world = mid_pos + world_origin;
    float2 g_info = sbuf_f2(cb_ba0, 0x5a20u);
    float inv_half = 1.0 / (g_info.y * 0.5);
    float gcx = saturate(0.5 + (mid_world.x * inv_half) * 0.5);
    float gcy = saturate(0.5 + (mid_world.y * inv_half) * 0.5);
    float gcz_raw = 0.5 + (mid_world.z * inv_half) * 0.5;
    float gcz = saturate(gcz_raw + 0.0);
    float gmax = max(0.0, max(gcz_raw, max(gcx, gcy)));
    float gmin = min(gcx, min(gcy, gcz));

    float v33 = 0.0;
    float v34_w = v57;
    if (gmax < 1.0 && gmin > 0.0) {
        TSharp tex_7e0 = table_tsharp(4u, 0x07e0u);
        Cell buf_180 = table_cell(4u, 0x0180u);
        float max_i = g_info.x - 1.0;
        int ix = int(f2uSat(min(max_i, float(f2uSat(g_info.x * gcx)))));
        int iy = int(f2uSat(min(max_i, float(f2uSat(g_info.x * gcy)))));
        int iz0 = int(f2uSat(min(max_i, float(f2uSat(g_info.x * gcz))) * 2.0));

        COMPACT for (uint batch = 0u; batch < 2u; batch++) {
            uint cell_mask = fetchVolume(tex_7e0, int3(ix, iy, iz0 + int(batch)));
            EACH_VOLUME(bit, cell_mask)
                uint vol_idx = (batch << 5) + bit;
                uint vbase = 0x5a30u + vol_idx * 0x90u;

                float3 vcol = fmt_f3(buf_180, (vol_idx << 1) | 1u);
                uint4 q0a = row_u4(cb_ba0, vbase, 0x00u);
                uint4 q0b = row_u4(cb_ba0, vbase, 0x10u);
                uint4 q1a = row_u4(cb_ba0, vbase, 0x4cu);
                uint4 q1b = row_u4(cb_ba0, vbase, 0x5cu);
                float4 q2a = row_f4(cb_ba0, vbase, 0x70u);
                float4 q2b = row_f4(cb_ba0, vbase, 0x80u);

                float3 dp = mid_world - asfloat(q0a.xyz);
                float lx = mad(q2a.x, dp.z, mad(asfloat(q1b.y), dp.y, asfloat(q1a.y) * dp.x));
                float ly = mad(q2a.y, dp.z, mad(asfloat(q1b.z), dp.y, asfloat(q1a.z) * dp.x));
                float lz = mad(q2a.z, dp.z, mad(asfloat(q1b.w), dp.y, asfloat(q1a.w) * dp.x));

                float v_ext = mad(0.0, unpackHalf2x16(q0b.x).x, -0.0);
                float v_ph = mad(0.0, unpackHalf2x16(q0b.z).y, -0.0);
                float v_dens = float(q1a.x & 0xffu);
                uint v_flags = q0b.w;

                float t_s58 = (q2b.z == 0.0) ? asfloat(0x38d1b717u) : q2b.z;
                float b_q = mad(-q2b.z, ly, mad(q2b.y, lz, 1.0));
                float ny = (sqrt(mad(b_q, b_q, (ly * t_s58) * 4.0)) - b_q) * (1.0 / (t_s58 * 2.0));
                float nz = lz * (1.0 / mad(q2b.z, ny, 1.0));
                float nx = lx * (1.0 / mad(q2b.x, nz, mad(q2b.w, ny, 1.0)));

                bool inside;
                if (((v_flags >> 2) & 1u) != 0u) {
                    inside = (abs(nx) < 1.0) && (abs(ny) < 1.0) && (abs(nz) < 1.0);
                } else {
                    inside = sqrt(mad(nx, nx, mad(ny, ny, nz * nz))) < 1.0;
                }
                float alpha = (inside ? asfloat(0x3b808081u) : 0.0) * v_dens;
                vcol *= alpha;

                float d_w = 0.0;
                if ((v_flags & 3u) != 0u) {
                    mie_s = mad(((float3)(-alpha)), mie_s, mie_s);
                    ray_s *= (1.0 - alpha);
                    vcol = (vcol - sigma_t) * alpha;
                    v_ext = (v_ext - v57) * alpha;
                    v_ph = (v_ph - v51) * alpha;
                    d_w = (0.0 - v34_w) * alpha;
                }
                v57 += v_ext;
                v51 += v_ph;
                sigma_t += vcol;
                v34_w += d_w;

                float u_w = float(bitfieldExtract(v_flags, 8, 5));
                v33 = mad(mad((v33 - 1.0) * asfloat(0x3d042108u), u_w, 1.0 - v33), alpha, v33);
            EACH_VOLUME_END
        }
    }

    float v37 = 1.0;
    if (v34_w > 0.0) {
        float inv_w = 1.0 / v34_w;
        v51 = inv_w * v51;
        v37 = inv_w * v57;
    }

    
    float3 L_scat = ((float3)(0.0));
    if (v33 == 0.0) {
        Cb cb_s5_200 = table_cb(5u, CB_S5_SUN_OFF);
        float4 m0 = sbuf_f4(cb_s5_200, 0x0210u);
        float4 m1 = sbuf_f4(cb_s5_200, 0x0220u);
        float4 m2 = sbuf_f4(cb_s5_200, 0x0230u);
        float sh_u = mad(m0.z, mid_world.z, mad(m0.y, mid_world.y, mad(m0.x, mid_world.x, m0.w)));
        float sh_v = mad(m1.z, mid_world.z, mad(m1.y, mid_world.y, mad(m1.x, mid_world.x, m1.w)));
        float sh_z = mad(m2.z, mid_world.z, mad(m2.y, mid_world.y, mad(m2.x, mid_world.x, m2.w)));
        float edge = max(abs(mad(2.0, sh_u, -1.0)), abs(mad(2.0, sh_v, -1.0)));

        float3 sh3 = ((float3)(0.0));
        float edge_fade = 1.0;
        if (!(1.0 < edge)) {
            TSharp tex_860 = table_tsharp(4u, 0x0860u);
            sh3 = sample2D_l(tex_860, S_CLAMP_LIN_14, float2(sh_u, sh_v), 1.0).rgb;
            edge_fade = saturate(10.0 * (edge + asfloat(0xbf666666u)));
        }

        float2 sh_p = sbuf_f2(cb_bc0, 0x0444u);
        uint4 buf_s5_020 = table_vsharp(5u, 0x0020u);
        float3 tint_148 = sbuf_f4(buf_s5_020, 0x0148u).rgb;
        TSharp tex_a60 = table_tsharp(4u, 0x0a60u);
        float lut_u = exp2(0.25 * LOG2(asfloat(0x3903126fu) * mid_pos.z));
        float3 sun_t = sample1D_lz(tex_a60, S_CLAMP_LIN_14, lut_u).rgb;

        float v30_inv = 1.0 - v33;
        float3 sun_tint = mad(tint_148, ((float3)(v33)), ((float3)(v30_inv)));

        float sh_val = saturate(sh_p.x + exp2(asfloat(0xbfb8aa3bu) * min(sh3.z, max(0.0, mad(sh3.y, sh_z, -sh3.x)))));
        sh_val = mad(sh_p.y - sh_val, edge_fade, sh_val);

        uint4 buf_340 = table_vsharp(4u, 0x0340u);
        float sun_int = sbuf_f1(buf_340, 0x00f0u);
        float4 sky_m = sbuf_f4(buf_280, 0x07c8u);
        float2 sky_uv = mad(((float2)(sky_m.w)), mid_world.xy, sky_m.yz);

        TSharp tex_680 = table_tsharp(4u, 0x0680u);
        TSharp tex_620 = table_tsharp(4u, 0x0620u);
        float3 sky0 = sample2DArr_lz(tex_680, S_CLAMP_LIN_14, float3(sky_uv, 0.0)).rgb;
        float3 sky1 = sample2DArr_lz(tex_620, S_CLAMP_LIN_14, float3(sky_uv, 0.0)).rgb;

        uint4 buf_220 = table_vsharp(4u, 0x0220u);
        float exposure = sbuf_f1(buf_220, 0x0008u);
        float c_sh = asfloat(0x3f62dfcfu);
        float3 amb0 = (sky0 * c_sh) * exposure;
        float3 amb_d = ((sky1 - sky0) * c_sh) * exposure;

        float z_f = saturate(sbuf_f1(cb_bc0, 0x086cu) * mid_pos.z);
        float hm_f = above_hm ? 1.0 : 0.0;
        float amb_mul = sbuf_f1(cb_bc0, 0x0a18u) * hm_f;
        float3 amb = (mad(amb_d, ((float3)(z_f)), amb0) * v37) * amb_mul;

        float3 sun_col = sbuf_f4(cb_bc0, 0x0450u).rgb;
        float3 sun_l = ((sun_col * (sh_val * hm_f)) * sun_tint) * sun_t * sun_int;

        float g_base = saturate(mad(-sbuf_f1(cb_bc0, 0x0948u), max(mie_s.x, max(mie_s.y, mie_s.z)), 1.0) * 2.0);
        float g = g_base * v51;
        float hg = (asfloat(0x3da2f983u) * mad(-g, g, 1.0))
                 * exp2(-(1.5 * LOG2(mad(g, g, 1.0) - (dir_dot_sun * g) * 2.0)));

        float em_max = sbuf_f1(buf_2e0, 0x04c8u);
        float sh_em = saturate(asfloat(0x3faaaaabu) * (sh_val + (-0.25)));
        float3 s_em_c = clamp(s_em * sh_em, ((float3)(0.0)), ((float3)(em_max))) * hm_f;
        ray_s *= sbuf_f1(cb_bc0, 0x0a2cu);
        float v37_em = (sbuf_u1(cb_s5_200, 0x003cu) == 0u) ? v37 : 1.0;

        L_scat = mad(s_em_c, ((float3)(v37_em)), mad(ray_s, amb, mad(sun_l, ((float3)(hg)), amb) * mie_s));
    }

    float neg_step = asfloat(0xbfb8aa3bu) * step_len;
    out_T = exp2(neg_step * sigma_t);
    out_L = ((1.0 - out_T) * L_scat) * (1.0 / max(((float3)(asfloat(0x358637bdu))), sigma_t));
}


float3 eval_water_cluster_lights(float3 wpos, uint4 buf_280) {
    float dist2 = mad(wpos.z, wpos.z, mad(wpos.x, wpos.x, wpos.y * wpos.y));
    float c_scale = sbuf_f1(buf_280, 0x06f8u) * asfloat(0x3d000000u);
    float4 c_org = sbuf_f4(buf_280, 0x06d8u);
    float c_inv = sbuf_f1(buf_280, 0x0700u);

    float3 d = wpos - c_org.yzw;
    float mx = max(abs(d.x), max(abs(d.y), abs(d.z)));
    uint lv = f2uSat(LOG2(c_inv * mx));
    int cell_id = -1;
    if (lv <= 5u) {
        int dim = int(sbuf_u1(buf_280, 0x06ecu));
        float inv_sz = 1.0 / (c_scale * float(1u << lv));
        float fdim = float(dim);
        uint cx = f2uSat(fdim * (0.5 + (d.x * inv_sz) * 0.5));
        uint cy = f2uSat(fdim * (0.5 + (d.y * inv_sz) * 0.5));
        uint cz = f2uSat(fdim * (0.5 + (d.z * inv_sz) * 0.5));
        cell_id = int(((lv * uint(dim) + cx) * uint(dim) + cy) * uint(dim) + cz);
    }

    Cell buf_3e0 = table_cell(4u, 0x03e0u);
    uint w0_hi = 0u;
    uint word_mask = 0u;
    uint base_idx = (cell_id == -1) ? 0xffffffffu : (uint(cell_id) << 3);
    bool has_any = false;
    if (cell_id != -1) {
        uint hdr = fmt_u1(buf_3e0, base_idx);
        has_any = (hdr & 0xffffff7fu) != 0u;
        word_mask = hdr & 0xffu;
        w0_hi = hdr & 0xffffff00u;
    }

    float3 acc = ((float3)(0.0));
    if (!has_any) {
        return acc;
    }

    Rows buf_320 = table_rows(4u, 0x0320u);
    Rows buf_360 = table_rows(4u, 0x0360u);
    float dist = sqrt(dist2);

    EACH_LIGHT(w, bit, w0_hi, word_mask, buf_3e0, base_idx)
            uint lidx = (w << 5) + bit;
            uint lbase = (lidx << 9) + 0xfffff000u;

            uint4 ld0 = row_u4(buf_320, lbase, 0x00u);
            uint4 ld1 = row_u4(buf_320, lbase, 0x10u);
            uint4 ld2 = row_u4(buf_320, lbase, 0x20u);

            float3 l_vec = asfloat(ld0.xyz) - wpos;
            float l_dist2 = mad(l_vec.z, l_vec.z, mad(l_vec.x, l_vec.x, l_vec.y * l_vec.y));
            float inv_ld = rsqrt(l_dist2);
            float3 l_dir = l_vec * inv_ld;

            float2 d0_xy = unpackHalf2x16(ld1.y);
            float d0_z = unpackHalf2x16(ld1.z).x;
            float inv_a0 = rsqrt(mad(d0_xy.x, d0_xy.x, mad(d0_z, d0_z, d0_xy.y * d0_xy.y)));
            float3 ax0 = float3(d0_xy.x, d0_xy.y, d0_z) * inv_a0;

            float2 d1_xy = unpackHalf2x16(ld2.x);
            float d1_z = unpackHalf2x16(ld2.y).x;
            float inv_a1 = rsqrt(mad(d1_xy.x, d1_xy.x, mad(d1_z, d1_z, d1_xy.y * d1_xy.y)));
            float3 ax1 = float3(d1_xy.x, d1_xy.y, d1_z) * inv_a1;

            float3 ax2 = float3(
                mad(-ax1.y, ax0.z, ax1.z * ax0.y),
                mad(-ax1.z, ax0.x, ax1.x * ax0.z),
                mad(-ax1.x, ax0.y, ax1.y * ax0.x)
            );
            
            
            
            

            float rad_x = unpackHalf2x16(ld2.w).x;
            float clip_w = 0.0;
            if (((ld1.z >> 17) & 1u) == 0u) {
                clip_w = eval_clip_planes(buf_320, lbase, ld1.z, l_vec);
                float lum_s = unpackHalf2x16((ld1.x >> 17) & 0x7fe0u).x;
                float r_f = saturate(rad_x * (1.0 / max(asfloat(0x38d1b717u), asfloat(0x36a7c5acu) * dist)));
                clip_w = (lum_s * clip_w) * r_f;
            }

            float contrib = 0.0;
            float3 lcol = ((float3)(0.0));
            if (clip_w != 0.0) {
                uint2 ld58 = row_u2(buf_320, lbase, 0x58u);
                uint4 ld38 = half_row_u4(buf_320, lbase, 0x38u);
                float s58_f = asfloat(ld58.x);
                float rad_x2 = rad_x * rad_x;
                float l_dot_ax0 = mad(l_vec.x, ax0.x, mad(l_vec.y, ax0.y, l_vec.z * ax0.z));
                uint ltype = ld1.z >> 30;

                float inv_r2 = unpackHalf2x16(ld0.w).x;
                float att_a = unpackHalf2x16(ld38.y).x;
                float att_b = asfloat(ld38.x);

                if (ltype == 1u) {
                    
                    float r_f = saturate(mad(-inv_r2 * l_dist2, inv_r2 * l_dist2, 1.0));
                    r_f = (r_f * r_f) * clip_w;
                    float cone_c = saturate(mad(-l_dir.x, ax0.x, mad(-l_dir.y, ax0.y, -(l_dir.z * ax0.z))));
                    float2 cone_p = unpackHalf2x16(ld1.w);
                    cone_c = saturate(mad(cone_c, cone_p.x, cone_p.y));
                    float c2 = cone_c * cone_c;
                    float smooth_c = mad(c2 * c2, mad(-2.0, c2, 3.0), cone_c - c2);

                    float3 perp = mad(((float3)(l_dot_ax0)), ax0, -l_vec);
                    float perp_len = sqrt(mad(perp.z, perp.z, mad(perp.x, perp.x, perp.y * perp.y)));
                    float dist_att = saturate(mad(att_a, l_dist2, att_b));

                    float2 p59 = unpackHalf2x16(ld58.y);
                    float t_s = saturate(max(0.0, mad(1.0, -p59.y, -l_dot_ax0)) * p59.x);
                    float2 p55 = unpackHalf2x16(ld38.w);
                    float t_sm = mad((t_s * t_s) * (p55.x - p55.y), mad(-2.0, t_s, 3.0), p55.y);
                    float rad_s = saturate(t_sm * perp_len);
                    float rad_att = mad(-(rad_s * rad_s), mad(-2.0, rad_s, 3.0), 1.0);

                    float off_d = float(ld38.z >> 24) * asfloat(0x3b808081u);
                    float3 lv_off = mad(((float3)(off_d)), ax0, l_vec);
                    float d2_off = mad(lv_off.x, lv_off.x, mad(lv_off.z, lv_off.z, lv_off.y * lv_off.y)) + rad_x2;
                    d2_off = mad(dist, asfloat(0x3ccccccdu), d2_off);

                    float w_sp = (((r_f * dist_att) * cone_c) * smooth_c) * rad_att;
                    contrib = (s58_f * (rad_x2 * (1.0 / d2_off))) * w_sp;
                } else if (ltype == 0u) {
                    
                    float r_f = saturate(mad(-inv_r2 * l_dist2, inv_r2 * l_dist2, 1.0));
                    float dist_att = saturate(mad(att_a, l_dist2, att_b));
                    float d2 = mad(dist, asfloat(0x3ccccccdu), l_dist2);
                    contrib = (s58_f * ((1.0 / d2) * rad_x2)) * (((r_f * r_f) * clip_w) * dist_att);
                } else if (ltype == 2u) {
                    
                    float len_y = unpackHalf2x16(ld2.w).y;
                    float half_l = 0.5 * len_y;
                    float3 p0 = mad(((float3)(-half_l)), ax0, asfloat(ld0.xyz));
                    float3 seg = ax0 * len_y;
                    float3 to_w = wpos - p0;
                    float3 from_w = p0 - wpos;
                    float seg_len2 = mad(seg.x, seg.x, mad(seg.z, seg.z, seg.y * seg.y));
                    float t_seg = saturate(mad(to_w.x, seg.x, mad(to_w.y, seg.y, to_w.z * seg.z)) * (1.0 / seg_len2));
                    float3 cl = mad(((float3)(t_seg)), seg, from_w);
                    float cl_d2 = mad(cl.y, cl.y, mad(cl.x, cl.x, cl.z * cl.z));
                    float dist_att = saturate(mad(cl_d2, att_a, att_b));
                    float r_f = saturate(mad(-(cl_d2 * inv_r2), cl_d2 * inv_r2, 1.0));
                    float d2 = mad(dist, asfloat(0x3ccccccdu), cl_d2);
                    contrib = (s58_f * (rad_x2 * (1.0 / d2))) * (((r_f * r_f) * clip_w) * dist_att);
                } else if (l_dot_ax0 < 0.0) {
                    
                    float r_f = saturate(mad(-(inv_r2 * l_dist2), inv_r2 * l_dist2, 1.0));
                    float dist_att = saturate(mad(att_a, l_dist2, att_b));

                    float proj_u = mad(-l_vec.x, ax1.x, mad(-l_vec.y, ax1.y, -(l_vec.z * ax1.z)));
                    float proj_v = mad(-l_vec.x, ax2.x, mad(-l_vec.y, ax2.y, -(l_vec.z * ax2.z)));
                    float half_u = rad_x;
                    float half_v = unpackHalf2x16(ld2.w).y;

                    float su = (0.0 <= proj_u) ? half_u : -half_u;
                    float sv = (0.0 <= proj_v) ? half_v : -half_v;

                    float3 e_u = mad(((float3)(-su)), ax1, mad(((float3)(-proj_v)), ax2, -l_vec));
                    e_u *= rsqrt(mad(e_u.x, e_u.x, mad(e_u.z, e_u.z, e_u.y * e_u.y)));
                    float du_s = mad(e_u.x, ax1.x, mad(e_u.y, ax1.y, e_u.z * ax1.z));
                    du_s = (0.0 <= proj_u) ? -du_s : du_s;
                    float2 cp_u = unpackHalf2x16(ld1.w);
                    float w_u = saturate(mad(du_s, cp_u.x, cp_u.y));

                    float3 e_v = mad(((float3)(-sv)), ax2, mad(((float3)(-proj_u)), ax1, -l_vec));
                    e_v *= rsqrt(mad(e_v.x, e_v.x, mad(e_v.z, e_v.z, e_v.y * e_v.y)));
                    float dv_s = mad(e_v.x, ax2.x, mad(e_v.y, ax2.y, e_v.z * ax2.z));
                    dv_s = (0.0 <= proj_v) ? -dv_s : dv_s;
                    float2 cp_v = unpackHalf2x16(ld2.z);
                    float w_v = saturate(mad(dv_s, cp_v.x, cp_v.y));

                    float3 ux = ax1 * half_u;
                    float3 vx = ax2 * half_v;
                    float3 c0 = normalize(l_vec - ux - vx);
                    float3 c1 = normalize(l_vec + ux - vx);
                    float3 c2 = normalize(l_vec + ux + vx);
                    float3 c3 = normalize(l_vec - ux + vx);

                    float3 n0 = normalize(cross(c0, c1));
                    float3 n1 = normalize(cross(c1, c2));
                    float3 n2 = normalize(cross(c2, c3));
                    float3 n3 = normalize(cross(c3, c0));

                    float sa = asfloat(0xc0c90fdbu)
                             + acos_neg_approx(dot(n0, n1))
                             + acos_neg_approx(dot(n1, n2))
                             + acos_neg_approx(dot(n2, n3))
                             + acos_neg_approx(dot(n3, n0));
                    sa = max(0.0, sa);

                    float f_uv = ((r_f * w_u) * w_v);
                    f_uv = f_uv * f_uv;
                    float att_q = ((((s58_f * clip_w) * dist_att) * mad(-2.0, w_u, 3.0)) * mad(-2.0, w_v, 3.0)) * f_uv;
                    contrib = att_q * sa;
                }

                float4 c4 = light_colour(buf_360, ld1.x & 0x1ffu);
                lcol = c4.rgb * c4.w;
            }

            if (contrib > 0.0) {
                acc = mad(((float3)(asfloat(0x3da2f983u) * contrib)), lcol, acc);
            }
    EACH_LIGHT_END
    return acc;
}




float3 eval_sky_ray(
    float3 pos_rel,
    float3 world_pos,
    float3 dir,
    float cos_ang,
    float sin_ang,
    float rad_xy,
    float dist_from_origin,
    Cb cb_bc0,
    uint4 buf_280,
    float s20_fade_base,
    float2 s22_planet,
    float4 s28_atmo
);

float3 apply_atmosphere(
    float3 color,
    float3 probe_pos,
    float3 pos_rel,
    float3 ray_dir,
    float cos_a,
    float sin_a,
    float rad_xy,
    float max_dist,
    float water_h,
    bool under_water,
    bool hit_under_water,
    uint flags,
    bool is_sky,
    float hit_vis_atten,
    float3 hit_pos_rel,
    float3 world_origin,
    Cb cb_bc0,
    uint4 buf_280
) {
    if ((flags & 0x00400020u) == 0u) {
        return color;
    }

    float inv_dz = (ray_dir.z != 0.0) ? (1.0 / ray_dir.z) : 0.0;
    float t_water = max(asfloat(0x38d1b717u), (is_sky ? ((water_h + world_origin.z) - probe_pos.z) : (water_h - pos_rel.z)) * inv_dz);

    float3 L_air = ((float3)(0.0));
    float3 T_air = ((float3)(1.0));
    float dist0 = sqrt(mad(probe_pos.z, probe_pos.z, mad(probe_pos.x, probe_pos.x, probe_pos.y * probe_pos.y)));

    if (((flags >> 5) & 1u) != 0u) {
        float4 fade_p = sbuf_f4(cb_bc0, 0x0b70u);
        float f_atmo = saturate(mad(fade_p.x, max_dist, fade_p.y))
                     * saturate(mad(fade_p.z, dist0, fade_p.w));

        if (!(under_water && hit_under_water) && (f_atmo != 0.0)) {
            float2 cam_xy = sbuf_f2(buf_280, 0x0258u);
            float2 planet = sbuf_f2(cb_bc0, 0x0918u);
            float4 atmo = sbuf_f4(cb_bc0, 0x03e0u);

            float3 p_air_w = under_water ? mad(((float3)(t_water)), ray_dir, probe_pos) : probe_pos;
            float t_max_air = (!under_water && hit_under_water) ? t_water : max_dist;

            float d2 = mad(ray_dir.x, ray_dir.x, mad(ray_dir.z, ray_dir.z, ray_dir.y * ray_dir.y));
            float inv_2d2 = 1.0 / (2.0 * d2);
            float2 dxy0 = pos_rel.xy - cam_xy;
            float rz0 = planet.x + pos_rel.z;
            float r2_0 = mad(dxy0.x, dxy0.x, mad(dxy0.y, dxy0.y, rz0 * rz0));
            float len2_0 = r2_0;
            float b0 = mad(dxy0.x, ray_dir.x, mad(dxy0.y, ray_dir.y, rz0 * ray_dir.z)) * 2.0;
            float R_top = atmo.x + planet.x;
            float disc0 = mad(b0, b0, -(4.0 * d2) * mad(-R_top, R_top, r2_0));
            bool bad0 = (d2 == 0.0) || (disc0 < 0.0);
            float sq0 = sqrt(disc0);
            float t0a = bad0 ? -1.0 : ((-b0 - sq0) * inv_2d2);
            float t0b = bad0 ? -1.0 : ((sq0 - b0) * inv_2d2);
            float t_lo = min(t0a, t0b);
            float t_hi = max(t0a, t0b);

            float h0 = (sqrt(len2_0) - planet.x - atmo.x) * atmo.z;
            bool above_top = h0 > 0.0;
            float t_miss = max_dist;
            float t_start = above_top ? min((!(0.0 > t_lo)) ? t_lo : t_miss, t_max_air) : 0.0;
            float t_end_lim = min(above_top ? t_max_air : t_hi, t_max_air);

            if (t_start < t_end_lim) {
                Cb cb_b80 = table_cb(4u, 0x0b80u);
                float4 b80_20 = sbuf_f4(cb_b80, 0x0020u);
                float3 p_start = p_air_w - world_origin;

                float2 dxy1 = p_start.xy - cam_xy;
                float rz1 = planet.x + p_start.z;
                float r2_1 = mad(dxy1.x, dxy1.x, mad(dxy1.y, dxy1.y, rz1 * rz1));
                float b1 = mad(dxy1.x, ray_dir.x, mad(dxy1.y, ray_dir.y, rz1 * ray_dir.z)) * 2.0;
                float R_bot = atmo.y + planet.x;
                float disc1 = mad(b1, b1, -(4.0 * d2) * mad(-R_bot, R_bot, r2_1));
                bool bad1 = (d2 == 0.0) || (disc1 < 0.0);
                float sq1 = sqrt(disc1);
                float t1a = bad1 ? -1.0 : ((-b1 - sq1) * inv_2d2);
                float t1b = bad1 ? -1.0 : ((sq1 - b1) * inv_2d2);

                float3 p_km = float3(
                    mad(asfloat(0x3a83126fu), p_start.x, -b80_20.y),
                    mad(asfloat(0x3a83126fu), p_start.y, -b80_20.z),
                    b80_20.x + mad(asfloat(0x3a83126fu), p_start.z, -b80_20.w)
                );
                float r2_km = mad(p_km.x, p_km.x, mad(p_km.z, p_km.z, p_km.y * p_km.y));
                float b_km = mad(p_km.x, ray_dir.x, mad(p_km.y, ray_dir.y, p_km.z * ray_dir.z)) * 2.0;
                float disc_km = mad(b_km, b_km, -(4.0 * d2) * mad(-b80_20.x, b80_20.x, r2_km));
                bool bad_km = (d2 == 0.0) || (disc_km < 0.0);
                float sq_km = sqrt(disc_km);
                float t_km0 = bad_km ? -1000.0 : ((1000.0 * (-b_km - sq_km)) * inv_2d2);
                float t_km1 = bad_km ? -1000.0 : ((1000.0 * (sq_km - b_km)) * inv_2d2);

                float t_end;
                bool use_km = false;
                if (t_km0 > 0.0 && t_km1 > 0.0) {
                    uint4 buf_s5_0e0 = table_vsharp(5u, 0x00e0u);
                    if (sbuf_f1(buf_s5_0e0, 0x0038u) < t_end_lim) {
                        t_end = min(t_km0, min(t_km1, t_end_lim));
                        use_km = true;
                    }
                }
                if (!use_km) {
                    float t_bot = max(t1a, t1b);
                    t_end = (t_bot > 0.0) ? min(t_end_lim, t_bot) : 0.0;
                }

                float max_r_end = sbuf_f1(cb_bc0, 0x0808u);
                float3 sun_dir = sbuf_f4(cb_bc0, 0x0490u).xyz;
                float4 b80_e0 = sbuf_f4(cb_b80, 0x00e0u);
                float4 b80_b0 = sbuf_f4(cb_b80, 0x00b0u);
                float2 b80_c0 = sbuf_f2(cb_b80, 0x00c0u);
                Cb cb_ba0 = table_cb(4u, 0x0ba0u);
                uint4 buf_2e0 = table_vsharp(4u, 0x02e0u);

                float inv_len = rsqrt(d2);
                float dir_dot_sun = clamp(mad(sun_dir.x, inv_len * ray_dir.x,
                                          mad(sun_dir.y, inv_len * ray_dir.y,
                                              sun_dir.z * (inv_len * ray_dir.z))), -1.0, 1.0);

                t_end = min(max_r_end, t_end);
                float seg_tot = t_end - t_start;
                float n_steps = max(1.0, round(asfloat(0x3ba3d70au) * seg_tot));
                float step1 = min(max(asfloat(0x358637bdu), seg_tot * (1.0 / n_steps)),
                                  max(asfloat(0x3c23d70au), seg_tot));

                float3 L1 = ((float3)(0.0));
                float3 T1 = ((float3)(1.0));
                float rem2 = (t_end_lim + (-200.0)) - t_start;
                uint n_seg = (rem2 > 0.0) ? 2u : 1u;
                COMPACT for (uint seg = 0u; seg < n_seg; seg++) {
                    float seg_ts = (seg == 0u) ? t_start : (200.0 + t_start);
                    float seg_st = (seg == 0u) ? step1 : min(rem2, max(asfloat(0x3c23d70au), t_end - seg_ts));
                    float3 Ls, Ts;
                    eval_atmo_segment(
                        p_start, ray_dir, seg_ts, seg_st, t_end, dir_dot_sun,
                        cam_xy, planet.x, atmo, world_origin,
                        cb_b80, cb_bc0, cb_ba0, buf_280, buf_2e0,
                        b80_e0, b80_b0, b80_c0,
                        Ls, Ts
                    );
                    if (seg == 0u) {
                        L1 = Ls;
                        T1 = Ts;
                    } else {
                        L1 = mad(Ls, T1, L1);
                        T1 = Ts * T1;
                    }
                }

                L_air = L1 * f_atmo;
                T_air = mad(T1, ((float3)(f_atmo)), ((float3)(1.0 - f_atmo)));
            }
        }

        if (max_dist < 10000.0) {
            float2 m_fade = sbuf_f2(cb_bc0, 0x0a10u);
            float mf = saturate(max(asfloat(0x3d4ccccdu), mad(m_fade.x, max_dist, m_fade.y)));
            T_air *= mf;
        }

        if (!is_sky) {
            float sky_lim = sbuf_f1(cb_bc0, 0x0870u);
            if (dist0 < abs(sky_lim)) {
                TSharp tex_8e0 = table_tsharp(4u, 0x08e0u);
                TSharp tex_a40 = table_tsharp(4u, 0x0a40u);
                float3 cproj = cube_at(ray_dir);
                float3 inscat = sampleCube_lz(tex_8e0, S_CLAMP_LIN_14, cproj).rgb;
                float3 trans = sampleCube_lz(tex_a40, S_CLAMP_LIN_14, cproj).rgb;

                uint4 buf_220 = table_vsharp(4u, 0x0220u);
                float exposure = sbuf_f1(buf_220, 0x0008u);
                float2 cam_xy = sbuf_f2(buf_280, 0x0258u);
                float pr = sbuf_f1(cb_bc0, 0x0918u);
                float4 atmo = sbuf_f4(cb_bc0, 0x03e0u);

                float2 d_hit = hit_pos_rel.xy - cam_xy;
                float2 d_st = pos_rel.xy - cam_xy;
                float h_hit = (sqrt(mad(pr + hit_pos_rel.z, pr + hit_pos_rel.z, mad(d_hit.x, d_hit.x, d_hit.y * d_hit.y))) - pr - atmo.x) * atmo.z;
                float h_st = (sqrt(mad(pr + pos_rel.z, pr + pos_rel.z, mad(d_st.x, d_st.x, d_st.y * d_st.y))) - pr - atmo.x) * atmo.z;
                bool hit_ab = h_hit > 0.0;
                bool st_ab = h_st > 0.0;
                inscat *= exposure;
                if (hit_ab != st_ab) {
                    float3 L_ab = mad(trans, L_air, inscat);
                    float3 L_bl = mad(inscat, T_air, L_air);
                    L_air = st_ab ? L_ab : L_bl;
                    T_air = trans * T_air;
                }
            }
            L_air *= hit_vis_atten;
            T_air = mad(T_air, ((float3)(hit_vis_atten)), ((float3)(1.0 - hit_vis_atten)));
        }
    }

    
    float3 L_wat = ((float3)(0.0));
    float3 T_wat = ((float3)(1.0));
    if (((flags >> 22) & 1u) != 0u && (under_water || hit_under_water)) {
        float w_len_a = (ray_dir.z > 0.0) ? min(max_dist, t_water) : max_dist;
        float w_len_b = hit_under_water ? max(asfloat(0x38d1b717u), max_dist - t_water) : 0.0;
        float w_len = under_water ? w_len_a : w_len_b;
        float t_w0 = (!under_water && hit_under_water) ? t_water : 0.0;
        float2 w_xy = mad(((float2)(t_w0)), ray_dir.xy, pos_rel.xy);
        float w_z_rel = mad(t_w0, ray_dir.z, pos_rel.z);

        float3 w_s, w_t;
        eval_water_media(w_xy, cb_bc0, w_s, w_t);

        float3 w_pos = float3(w_xy.x + world_origin.x, w_xy.y + world_origin.y, w_z_rel + world_origin.z);

        
        float n_sign = under_water ? -1.0 : 1.0;
        float n_sign2 = under_water ? -2.0 : 2.0;
        float dot_nr = mad(n_sign, ray_dir.z, 0.0 * ray_dir.y) + 0.0 * ray_dir.x;
        float refl_z = mad(-n_sign2, dot_nr, ray_dir.z);
        float tilt_z = (under_water ? asfloat(0xbe99999au) : asfloat(0x3e99999au)) + refl_z;
        float inv_tl = rsqrt(mad(tilt_z, tilt_z, ray_dir.y * ray_dir.y) + ray_dir.x * ray_dir.x);
        float3 probe_dir = float3(inv_tl * ray_dir.x, inv_tl * ray_dir.y, inv_tl * tilt_z);
        float2 oct_p = oct_encode_equal_area(probe_dir);

        float3 rnd_w = hash_3d_u24(w_pos);

        uint wc;
        float3 wndc;
        float wmax;
        find_vis_cascade(w_pos, buf_280, wc, wndc, wmax);
        uint c_last = sbuf_u1(buf_280, 0x0730u) - 1u;
        float w_edge = (wc == c_last) ? wmax : 0.0;

        uint2 ic_grid = sbuf_u2(buf_280, 0x058cu);
        uint ic_gx = ic_grid.x;
        uint ic_gy = ic_grid.y;

        float3 wgc = max(((float3)(0.0)), float3(
            mad(float(ic_gx), mad(0.5, wndc.x, 0.5), -0.5),
            mad(float(ic_gx), mad(0.5, wndc.y, 0.5), -0.5),
            mad(float(ic_gy), mad(0.5, wndc.z, 0.5), -0.5)
        ));
        int3 wc0 = pick_stochastic_corner(frac(wgc), rnd_w, float3(0.0, 0.0, n_sign));

        float3 w_sh0 = ((float3)(0.0));
        float3 w_refl = ((float3)(0.0));
        uint w_pid = 0u;
        bool w_found = false;
        bool w_vis_ok = false;
        bool w_gt0 = false;
        bool w_vis_and_gt0 = false;

        if (w_edge < 1.0) {
            int3 base_i = int3(int(wgc.x), int(wgc.y), int(wgc.z));
            uint casc_stride = (ic_gx * ic_gx * ic_gy) * wc;
            int max_xy = int(ic_gx - 1u);
            int max_z = int(ic_gy - 1u);
            Cell srv_2c0 = table_cell(4u, 0x02c0u);
            Cell srv_420 = table_cell(4u, 0x0420u);
            Pairs raw_100 = struct_to_raw(table_pairs(4u, 0x0100u));
            TSharp tex_8a0 = table_tsharp(4u, 0x08a0u);
            uint4 buf_220 = table_vsharp(4u, 0x0220u);
            float2 inv_atlas = sbuf_f2(buf_280, 0x06d4u);
            float exposure = sbuf_f1(buf_220, 0x0008u);

            COMPACT for (uint step_ = 0u; step_ < 9u; step_++) {
                int3 ofs;
                if (step_ == 0u) {
                    ofs = wc0;
                } else {
                    uint k = step_ - 1u;
                    ofs = int3(int(k >> 2), int((k >> 1) & 1u), int(k & 1u));
                    if (all(ofs == wc0)) continue;
                }
                int3 ci = clamp(base_i + ofs, ((int3)(0)), int3(max_xy, max_xy, max_z));
                uint idx = casc_stride + (uint(ci.x) * ic_gy * ic_gx) + (uint(ci.y) * ic_gy) + uint(ci.z);
                uint pid = fmt_u1(srv_2c0, idx);
                float vis_raw = fmt_f1(srv_420, idx);

                bool bit29 = (pid & 0x20000000u) != 0u;
                w_vis_ok = !bit29 && (vis_raw < 1.0);
                w_gt0 = vis_raw > 0.0;

                if (pid != 0xffffffffu && !bit29) {
                    uint p_slot = pid & 0x0001ffffu;
                    uint2 q0 = head_u2b(raw_100, p_slot * 56u);
                    w_sh0 = float3(
                        mad(asfloat(0x3f62dfcfu), unpackHalf2x16(q0.x).x, -0.0),
                        mad(asfloat(0x3f62dfcfu), unpackHalf2x16(q0.x).y, -0.0),
                        mad(asfloat(0x3f62dfcfu), unpackHalf2x16(q0.y).x, -0.0)
                    ) * exposure;

                    float px0 = float(((pid & 0x7fu) * 10u) | 1u);
                    float py0 = float(((p_slot >> 7) * 10u) | 1u);
                    float2 uv_r = float2(mad(4.0, oct_p.x, 4.0) + px0, mad(4.0, oct_p.y, 4.0) + py0) * inv_atlas;
                    w_refl = sample2D_lz(tex_8a0, S_CLAMP_LIN_18, uv_r).rgb * exposure;
                    w_pid = p_slot;
                    w_vis_and_gt0 = w_gt0;
                    w_found = true;
                    break;
                }
            }
            if (!w_found) {
                w_sh0 = ((float3)(0.0));
                w_refl = ((float3)(0.0));
                w_pid = 0u;
            }
        }

        float vis_f = (w_vis_ok && w_vis_and_gt0) ? 1.0 : 0.0;
        float vis_g = w_gt0 ? 1.0 : 0.0;
        float vis_inner_w = w_found ? vis_f : vis_g;
        float vis_edge_w = (1.0 < w_edge) ? saturate(asfloat(0x419ffffeu) * (w_edge + asfloat(0xbf733333u))) : 0.0;
        float sun_vis_w = w_vis_ok ? vis_inner_w : vis_edge_w;

        
        float3 w_surf_refl = ((float3)(0.0));
        if (!under_water) {
            float2 inv_atlas = sbuf_f2(buf_280, 0x06d4u);
            TSharp tex_820 = table_tsharp(4u, 0x0820u);
            float px0 = float(((w_pid & 0x7fu) * 10u) | 1u);
            float py0 = float(((w_pid >> 7) * 10u) | 1u);
            float2 uv_d = float2(mad(4.0, oct_p.x, 4.0) + px0, mad(4.0, oct_p.y, 4.0) + py0) * inv_atlas;
            float d_raw = sample2D_lz(tex_820, S_CLAMP_LIN_14, uv_d).x;
            float d_sky = (1.0 <= w_edge) ? 1.0 : saturate((d_raw + asfloat(0xc47a0000u)) * asfloat(0x3a83126fu));
            float3 base_r = (d_sky < 1.0) ? ((1.0 - d_sky) * w_refl) : ((float3)(0.0));
            if (d_sky > 0.0) {
                float w_dist = sqrt(mad(w_pos.z, w_pos.z, mad(w_pos.x, w_pos.x, w_pos.y * w_pos.y)));
                float3 sky_r = eval_sky_ray(
                    float3(w_xy, w_z_rel), w_pos, float3(ray_dir.x, ray_dir.y, refl_z),
                    cos_a, sin_a, rad_xy, w_dist, cb_bc0, buf_280,
                    sbuf_f1(buf_280, 0x071cu), sbuf_f2(cb_bc0, 0x0918u), sbuf_f4(cb_bc0, 0x03e0u)
                );
                base_r = mad(sky_r, ((float3)(d_sky)), base_r);
            }
            float dist_r = sqrt(mad(w_pos.z, w_pos.z, mad(w_pos.x, w_pos.x, w_pos.y * w_pos.y)));
            float rf = saturate((dist_r + asfloat(0xc1a00000u)) * asfloat(0x3d4ccccdu));
            w_surf_refl = base_r * rf;
        }

        float3 w_l = under_water ? eval_water_cluster_lights(w_pos, buf_280) : ((float3)(0.0));

        
        Cb cb_s5_1e0 = table_cb(5u, CB_S5_SUN_OFF);
        float4 wm0 = sbuf_f4(cb_s5_1e0, 0x0210u);
        float4 wm1 = sbuf_f4(cb_s5_1e0, 0x0220u);
        float4 wm2 = sbuf_f4(cb_s5_1e0, 0x0230u);
        float3 sh_p = float3(
            mad(wm0.z, w_z_rel, mad(wm0.y, w_xy.y, mad(wm0.x, w_xy.x, wm0.w))),
            mad(wm1.z, w_z_rel, mad(wm1.y, w_xy.y, mad(wm1.x, w_xy.x, wm1.w))),
            mad(wm2.z, w_z_rel, mad(wm2.y, w_xy.y, mad(wm2.x, w_xy.x, wm2.w)))
        );
        float sh_edge = max(abs(mad(2.0, sh_p.x, -1.0)), abs(mad(2.0, sh_p.y, -1.0)));
        float3 sh_t = ((float3)(0.0));
        float sh_f = 1.0;
        if (!(1.0 < sh_edge)) {
            TSharp tex_860 = table_tsharp(4u, 0x0860u);
            sh_t = sample2D_l(tex_860, S_CLAMP_LIN_14, sh_p.xy, 1.0).rgb;
            sh_f = saturate((sh_edge + asfloat(0xbf666666u)) * asfloat(0x41200000u));
        }

        
        TSharp tex_a60 = table_tsharp(4u, 0x0a60u);
        float u_lut = exp2(0.25 * LOG2(world_origin.z * asfloat(0xb903126fu)));
        float3 lut_col = sample1D_lz(tex_a60, S_CLAMP_LIN_14, u_lut).rgb;

        float3 sun_col = sbuf_f4(table_vsharp(5u, 0x0020u), 0x0128u).yzw;
        float sun_s34 = sbuf_f1(table_vsharp(4u, 0x0340u), 0x0054u);
        float3 w_sun_dir = sbuf_f4(buf_280, 0x00e8u).yzw;
        float2 w_sh_p = sbuf_f2(buf_280, 0x0244u);
        float3 hg_g = sbuf_f4(cb_bc0, 0x0750u).xyz;

        float w_depth = max(0.0, water_h - w_z_rel);
        float w_cl = min(150.0, w_len);
        float3 w_albedo = w_s * (1.0 / w_t);
        float3 wt_ln2 = asfloat(0xbfb8aa3bu) * w_t;

        float sh_occ = min(sh_t.z, max(0.0, mad(sh_t.y, sh_p.z, -sh_t.x)));
        float sh_vis = saturate(w_sh_p.y + exp2(asfloat(0xbfb8aa3bu) * sh_occ));
        sh_vis = mad(w_sh_p.x - sh_vis, sh_f, sh_vis) * sun_vis_w;
        float3 sun_rad = lut_col * (sun_s34 * (sun_col * sh_vis));

        T_wat = exp2(wt_ln2 * w_cl);

        float inv_rlen = rsqrt(mad(ray_dir.x, ray_dir.x, mad(ray_dir.z, ray_dir.z, ray_dir.y * ray_dir.y)));
        float3 rn = ray_dir * inv_rlen;
        float two_cos = mad(w_sun_dir.x, rn.x, mad(w_sun_dir.y, rn.y, w_sun_dir.z * rn.z)) * 2.0;

        float inv_sz = 1.0 / max(asfloat(0x38d1b717u), w_sun_dir.z);
        float d_sun = w_depth * inv_sz;
        float k_sun = mad(-ray_dir.z, inv_sz, 1.0);
        float3 sun_int = saturate((exp2(wt_ln2 * d_sun) * (1.0 - exp2(wt_ln2 * (k_sun * w_cl)))) * (1.0 / k_sun));

        float k_amb = 1.0 - ray_dir.z;
        float3 amb_int = saturate((exp2(wt_ln2 * w_depth) * (1.0 - exp2(wt_ln2 * (w_cl * k_amb)))) * (1.0 / k_amb));
        float3 cl_int = saturate(1.0 - T_wat);

        float3 g1 = hg_g;
        float3 g2 = hg_g * 0.5;
        float3 g3 = hg_g * 0.25;
        float3 p1 = (asfloat(0x3da2f983u) * mad(-g1, g1, ((float3)(1.0)))) * exp2(-1.5 * LOG2(mad(-g1, ((float3)(two_cos)), mad(g1, g1, ((float3)(1.0))))));
        float3 p2 = (asfloat(0x3d22f983u) * mad(-g2, g2, ((float3)(1.0)))) * exp2(-1.5 * LOG2(mad(-g2, ((float3)(two_cos)), mad(g2, g2, ((float3)(1.0))))));
        float3 p3 = (asfloat(0x3ca2f983u) * mad(-g3, g3, ((float3)(1.0)))) * exp2(-1.5 * LOG2(mad(-g3, ((float3)(two_cos)), mad(g3, g3, ((float3)(1.0))))));
        float3 phase = mad(p3, ((float3)(1.0)), mad(p2, ((float3)(1.0)), p1));

        float3 sh0_s = asfloat(0x3d35914bu) * w_sh0;
        L_wat = mad(sh0_s, amb_int, mad(cl_int, w_l, (sun_rad * phase) * sun_int)) * w_albedo;

        if (under_water && !hit_under_water) {
            float c0 = mad(0.0, ray_dir.x, mad(0.0, ray_dir.y, -ray_dir.z));
            float k = mad(asfloat(0xbfa947aeu), mad(-c0, c0, 1.0), 1.0);
            float r_z = mad(asfloat(0xbf933333u), ray_dir.z, -mad(c0, asfloat(0x3f933333u), sqrt(k)));
            float tir = (0.0 <= k && r_z != 0.0) ? 1.0 : 0.0;
            T_wat *= tir;
        }
        if (!under_water) {
            float nd = max(asfloat(0x38d1b717u), mad(-0.0, ray_dir.x, mad(-0.0, ray_dir.y, -ray_dir.z)));
            float om = 1.0 - nd;
            float om2 = om * om;
            float c_f = (asfloat(0x3f7ae148u) * om2) * om2;
            float f_w = mad(-c_f, om, asfloat(0x3f7ae148u));
            float f_r = mad(c_f, om, asfloat(0x3ca3d70au));
            L_wat = mad(((float3)(f_r)), w_surf_refl, f_w * L_wat);
        }
    }

    
    float3 L_tot = under_water ? mad(T_wat, L_air, L_wat) : mad(L_wat, T_air, L_air);
    if (is_sky) {
        float3 T_tot = T_wat * T_air;
        if (hit_under_water) {
            float2 cam_xy = sbuf_f2(buf_280, 0x0258u);
            float2 planet = sbuf_f2(cb_bc0, 0x0918u);
            float4 atmo = sbuf_f4(cb_bc0, 0x03e0u);
            float2 dxy = pos_rel.xy - cam_xy;
            float rz = planet.x + pos_rel.z;
            float h = (sqrt(mad(dxy.x, dxy.x, dxy.y * dxy.y) + rz * rz) - planet.x - atmo.x) * atmo.z;
            if (h > 0.0) {
                TSharp tex_8e0 = table_tsharp(4u, 0x08e0u);
                TSharp tex_a40 = table_tsharp(4u, 0x0a40u);
                float3 cproj = cube_at(ray_dir);
                uint4 buf_220 = table_vsharp(4u, 0x0220u);
                float exposure = sbuf_f1(buf_220, 0x0008u);
                float3 inscat = sampleCube_lz(tex_8e0, S_CLAMP_LIN_14, cproj).rgb * exposure;
                float3 trans = sampleCube_lz(tex_a40, S_CLAMP_LIN_14, cproj).rgb;
                L_tot = mad(trans, L_tot, inscat);
                T_tot = trans * T_tot;
            }
        }
        return mad(T_tot, color, L_tot);
    } else {
        return mad(T_air * color, T_wat, L_tot);
    }
}





float3 eval_sky_ray(
    float3 pos_rel,
    float3 world_pos,
    float3 dir,
    float cos_ang,
    float sin_ang,
    float rad_xy,
    float dist_from_origin,
    Cb cb_bc0,
    uint4 buf_280,
    float s20_fade_base,
    float2 s22_planet,
    float4 s28_atmo
) {
    float r_z = s22_planet.x + pos_rel.z;
    float r_z2 = r_z * r_z;

    if (dir.z < 0.0) {
        uint4 buf_2e0 = table_vsharp(4u, 0x02e0u);
        TSharp tex_520 = table_tsharp(4u, 0x0520u);
        uint4 buf_220 = table_vsharp(4u, 0x0220u);

        float4 oc_uv = sbuf_f4(buf_2e0, 0x06e0u);
        float oc_voff = sbuf_f1(buf_2e0, 0x06f0u);
        float inv_neg_dz = 1.0 / (-dir.z);
        float t_oc = max(0.0, pos_rel.z) * inv_neg_dz;
        float2 hit_xy = float2(mad(t_oc, dir.x, pos_rel.x), mad(t_oc, dir.y, pos_rel.y));
        float2 uv = float2(mad(oc_uv.x, hit_xy.x, oc_uv.w), mad(oc_uv.y, hit_xy.y, oc_voff));
        float3 col = sample2D_lz(tex_520, S_CLAMP_LIN_14, uv).rgb;

        float exposure = sbuf_f1(buf_220, 0x0008u);
        float2 cam_xy = sbuf_f2(buf_280, 0x0258u);
        float2 dxy = pos_rel.xy - cam_xy;
        float h = (sqrt(mad(dxy.x, dxy.x, dxy.y * dxy.y) + r_z2) - s22_planet.x - s28_atmo.x) * s28_atmo.z;
        col *= exposure;
        if (h > 0.0) {
            TSharp tex_8e0 = table_tsharp(4u, 0x08e0u);
            TSharp tex_a40 = table_tsharp(4u, 0x0a40u);
            float3 cproj = cube_at(dir);
            float3 inscat = sampleCube_lz(tex_8e0, S_CLAMP_LIN_14, cproj).rgb * exposure;
            float3 trans = sampleCube_lz(tex_a40, S_CLAMP_LIN_14, cproj).rgb;
            col = mad(trans, col, inscat);
        }
        return col;
    } else {
        float2 cam_xy = sbuf_f2(buf_280, 0x0258u);
        float2 dxy = pos_rel.xy - cam_xy;
        float h = (sqrt(mad(dxy.x, dxy.x, dxy.y * dxy.y) + r_z2) - s22_planet.x - s28_atmo.x) * s28_atmo.z;
        float blend = saturate((dist_from_origin - 100.0) * asfloat(0x3ca3d70au));
        if (h > 0.0) blend = 0.0;

        float3 col = ((float3)(0.0));
        if (blend > 0.0) {
            uint2 grid_p = sbuf_u2(cb_bc0, 0x0adcu);
            uint grid_n = grid_p.x;
            float grid_rad = asfloat(grid_p.y);
            float fn = float(grid_n);
            float max_xy = max(abs(world_pos.x), abs(world_pos.y));
            float limit = grid_rad * mad(0.5, 1.0 / fn, 1.0);
            if (!(limit < max_xy)) {
                uint tile_px = sbuf_u1(cb_bc0, 0x0b10u);
                TSharp tex_880 = table_tsharp(4u, 0x0880u);
                uint4 buf_220 = table_vsharp(4u, 0x0220u);
                float inv_rad = 1.0 / grid_rad;
                float gx = mad(fn, mad(pos_rel.x, inv_rad, 1.0), -0.5);
                float gy = mad(fn, mad(pos_rel.y, inv_rad, 1.0), -0.5);
                float fx = frac(gx);
                float fy = frac(gy);
                int ix0 = f2iSat(gx);
                int iy0 = f2iSat(gy);
                uint ux0 = uint(ix0) % grid_n;
                uint uy0 = uint(iy0) % grid_n;
                uint ux1 = uint(ix0 + 1) % grid_n;
                uint uy1 = uint(iy0 + 1) % grid_n;

                float inv_l1 = 1.0 / ((abs(dir.x) + dir.z) + abs(dir.y));
                float half_r = 0.5 * rad_xy;
                float ou = mad(half_r * (sin_ang + cos_ang), inv_l1, 0.5);
                float ov = mad((dir.x - dir.y) * 0.5, inv_l1, 0.5);
                float ftile = float(tile_px);
                float inv_atlas = 1.0 / float(tile_px * grid_n);
                float hi_clamp = ftile - 0.5;
                float tu = clamp(ou * ftile, 0.5, hi_clamp);
                float tv = clamp(ov * ftile, 0.5, hi_clamp);

                float u0 = mad(ftile, float(int(ux0)), tu) * inv_atlas;
                float v0 = mad(ftile, float(int(uy0)), tv) * inv_atlas;
                float u1 = mad(ftile, float(int(ux1)), tu) * inv_atlas;
                float v1 = mad(ftile, float(int(uy1)), tv) * inv_atlas;

                float3 c00 = sample2D_lz(tex_880, S_CLAMP_LIN_14, float2(u0, v0)).rgb;
                float3 c10 = sample2D_lz(tex_880, S_CLAMP_LIN_14, float2(u1, v0)).rgb;
                float3 c01 = sample2D_lz(tex_880, S_CLAMP_LIN_14, float2(u0, v1)).rgb;
                float3 c11 = sample2D_lz(tex_880, S_CLAMP_LIN_14, float2(u1, v1)).rgb;

                float exposure = sbuf_f1(buf_220, 0x0008u);
                float w00 = (1.0 - fy) * (1.0 - fx);
                float w10 = (1.0 - fy) * fx;
                float w01 = fy * (1.0 - fx);
                float w11 = fy * fx;
                col = mad(c11, ((float3)(w11)), mad(c01, ((float3)(w01)), mad(c10, ((float3)(w10)), c00 * w00))) * exposure;
            }
            col *= blend;
        }
        if ((abs(col.x) + abs(col.y) + abs(col.z)) == 0.0) {
            blend = 0.0;
        }
        if (blend < 1.0) {
            TSharp tex_b40 = table_tsharp(4u, 0x0b40u);
            uint4 buf_220 = table_vsharp(4u, 0x0220u);
            float3 cproj = cube_at(dir);
            float3 sky_c = sampleCube_lz(tex_b40, S_CLAMP_LIN_14, cproj).rgb;
            float exposure = sbuf_f1(buf_220, 0x0008u);
            col = mad(((float3)(exposure)), sky_c * (1.0 - blend), col);
        }
        float fade_dist = sbuf_f1(buf_280, 0x0720u);
        float sky_scale = sbuf_f1(buf_280, 0x0728u);
        float f = saturate(rcp_posinf(fade_dist) * dist_from_origin);
        float att = mad(f, 1.0 - s20_fade_base, s20_fade_base);
        return (col * att) * sky_scale;
    }
}








void body() {
    Cell srv_s5_0 = table_cell(5u, 0x0000u);
    Cb cb_s5_220 = table_cb(5u, 0x0220u);
    Cb cb_s5_200 = table_cb(5u, 0x0200u);
    Cell srv_s5_100 = table_cell(5u, 0x0100u);
    TSharp tex_s5_120 = table_tsharp(5u, 0x0120u);
    uint4 buf_s4_280 = table_vsharp(4u, 0x0280u);
    Cell srv_s4_4a0 = table_cell(4u, 0x04a0u);

    uint probe_res = sbuf_u1(buf_s4_280, 0x0588u);
    uint groups_per_probe = (probe_res * probe_res) >> 5;
    uint probe_slot = groupId.x / groups_per_probe;
    uint rem_group = groupId.x - probe_slot * groups_per_probe;

    uint2 item = fmt_u2(srv_s5_0, probe_slot);
    uint packed = WaveReadLaneFirst(item.x);
    uint probe_id = WaveReadLaneFirst(item.y);
    uint cascade = packed >> 29;
    uint probe_in_casc = packed & 0x0fffffffu;

    uint4 cb_08 = sbuf_u4(cb_s5_220, 0x0008u);
    float jitter_scale = asfloat(cb_08.x);
    float cb220_0c = asfloat(cb_08.y);
    uint s14_div = cb_08.z;

    uint flat_slot = cascade * s14_div + probe_in_casc;
    uint v4_raw = WaveReadLaneFirst(fmt_u1(srv_s4_4a0, flat_slot));

    uint lane = (laneId.y << 3) | laneId.x;
    uint lx = (bitfieldExtract(lane, 2, 2) << 1) | (lane & 1u);
    uint ly = ((lane >> 4) << 1) | bitfieldExtract(lane, 1, 1);

    uint tiles_x = probe_res >> 3;
    uint tile_y = rem_group / tiles_x;
    uint tile_x = rem_group - tile_y * tiles_x;
    uint cx = (tile_x << 3) + lx;
    uint cy = (tile_y << 2) + ly;

    uint tile_px = probe_id & 0x7fu;
    uint tile_py = probe_id >> 7;

    uint vb_base = ((probe_id * probe_res) * probe_res + probe_res * cy + cx) * 6u;
    uint b0 = fmt_u1(srv_s5_100, vb_base + 0u);
    uint b1 = fmt_u1(srv_s5_100, vb_base + 1u);
    uint b2 = fmt_u1(srv_s5_100, vb_base + 2u);
    uint b3 = fmt_u1(srv_s5_100, vb_base + 3u);
    uint b4 = fmt_u1(srv_s5_100, vb_base + 4u);
    uint b5 = fmt_u1(srv_s5_100, vb_base + 5u);

    uint atlas_stride = probe_res + 2u;
    uint depth_x = tile_px * atlas_stride + 1u + cx;
    uint depth_y = tile_py * atlas_stride + 1u + cy;
    float hit_dist_raw = fetchPlane(tex_s5_120, int2(int(depth_x), int(depth_y))).x;

    uint casc_off = cascade << 4;
    uint2 grid_xy = sbuf_u2(buf_s4_280, 0x0408u);
    float4 casc_bounds = sbuf_f4(buf_s4_280, casc_off + 0x0410u);
    float casc_z_ext = sbuf_f1(buf_s4_280, casc_off + 0x046cu);
    float4 world_origin = sbuf_f4(cb_s5_200, 0x00c0u);
    uint4 raw_s4_280 = struct_to_raw(buf_s4_280);

    uint gx = grid_xy.x;
    uint gy = grid_xy.y;
    uint gxy = gx * gy;
    uint px_i = probe_in_casc / gxy;
    uint pyz_q = probe_in_casc / gy;
    uint pz_i = probe_in_casc - pyz_q * gy;
    uint py_i = pyz_q % gx;

    float inv_gx = 1.0 / float(gx);
    float inv_gy = 1.0 / float(gy);
    float3 probe_pos;
    probe_pos.x = mad(casc_bounds.w, mad((0.5 + float(px_i)) * 2.0, inv_gx, -1.0), casc_bounds.x);
    probe_pos.y = mad(casc_bounds.w, mad((0.5 + float(py_i)) * 2.0, inv_gx, -1.0), casc_bounds.y);
    probe_pos.z = mad(casc_z_ext, mad((0.5 + float(pz_i)) * 2.0, inv_gy, -1.0), casc_bounds.z);

    
    uint m24 = 0x00ffffffu;
    uint k_mul = 0x00c083c5u;
    uint k_add = 0x3c6ef35fu;
    uint v14_hash = ((probe_res * cx + cy) & m24) * k_mul + k_add;
    uint hx = (asuint(floor((probe_pos.x - 0.25) - world_origin.x)) & m24) * k_mul + k_add;
    uint hy = (asuint(floor((probe_pos.y - 0.25) - world_origin.y)) & m24) * k_mul + k_add;
    uint hz = (asuint(floor((probe_pos.z - 0.25) - world_origin.z)) & m24) * k_mul + k_add;
    uint t30 = (hy & m24) * (v14_hash & m24) + hx;
    uint t31 = (t30 & m24) * (hz & m24) + hy;
    uint t32 = (t30 & m24) * (t31 & m24) + hz;
    uint t33 = (t31 & m24) * (t32 & m24) + v14_hash;
    uint t35 = (t30 >> 12) ^ t30;
    uint t36 = (t31 >> 12) ^ t31;
    uint t37 = ((t32 >> 12) ^ t32) & m24;
    uint t38 = ((t33 >> 12) ^ t33) & m24;
    uint t39 = ((t36 & m24) * t38 + t35) & m24;
    uint t37b = (t39 * t37 + t36) & m24;

    float inv_res = 1.0 / float(probe_res);
    float jx = mad(asfloat(0x33800000u), float(t39), -0.5);
    float jy = mad(asfloat(0x33800000u), float(t37b), -0.5);
    float ou = mad(mad(jitter_scale, jx, 0.5 + float(cx)) * 2.0, inv_res, -1.0);
    float ov = mad(mad(jitter_scale, jy, 0.5 + float(cy)) * 2.0, inv_res, -1.0);

    
    float oz = (1.0 - abs(ou)) - abs(ov);
    float rad = 1.0 - abs(oz);
    float phi = (rad == 0.0) ? 0.0 : (mad(abs(ov) - abs(ou), 1.0 / rad, 1.0) * asfloat(0x3e000000u));
    float rad_xy = sqrt(mad(-rad, rad, 2.0)) * rad;
    float dz_mag = mad(-rad, rad, 1.0);
    float cos_a = cosine_turns(phi);
    float sin_a = sine_turns(phi);
    cos_a = (ou >= 0.0) ? abs(cos_a) : -abs(cos_a);
    sin_a = (ov >= 0.0) ? abs(sin_a) : -abs(sin_a);
    float3 ray_dir = float3(cos_a * rad_xy, sin_a * rad_xy, (oz >= 0.0) ? abs(dz_mag) : -abs(dz_mag));

    
    uint w01 = (b1 << 8) | b0;
    uint w012 = (b2 << 16) | w01;
    uint w0123 = (b3 << 24) | w012;

    float3 surf_n = ((float3)(0.0));
    float3 surf_albedo = ((float3)(0.0));
    float3 emissive = ((float3)(0.0));
    float surf_rough = 0.0;
    uint flag15 = 0u, flag17 = 0u;
    bool active_sample = false;

    if ((b0 & 1u) == 0u) {
        float nx = mad(asfloat(0x3d842108u), float(bitfieldExtract(w01, 6, 5)), -1.0);
        float ny = mad(asfloat(0x3d842108u), float(bitfieldExtract(w01, 11, 5)), -1.0);
        float nz = (1.0 - abs(ny)) - abs(nx);
        float fold = saturate(-nz);
        float fnx = nx + ((nx >= 0.0) ? -fold : fold);
        float fny = ny + ((ny >= 0.0) ? -fold : fold);
        float inv_n = rsqrt(mad(fny, fny, mad(nz, nz, fnx * fnx)));
        surf_n = float3(fny * inv_n, fnx * inv_n, nz * inv_n);
        surf_albedo = float3(
            float(bitfieldExtract(w012, 16, 5)) * asfloat(0x3d042108u),
            float(bitfieldExtract(w0123, 21, 5)) * asfloat(0x3d042108u),
            float(bitfieldExtract(w0123, 26, 5)) * asfloat(0x3d042108u)
        );
        surf_rough = float(bitfieldExtract(b0, 3, 3)) * asfloat(0x3e124925u);
        flag17 = bitfieldExtract(b0, 1, 1);
        flag15 = bitfieldExtract(b0, 2, 1);
        active_sample = int(w0123) < 0;
    } else {
        uint4 buf_220 = table_vsharp(4u, 0x0220u);
        float exposure = sbuf_f1(buf_220, 0x0008u);
        float em_scale = sbuf_f1(buf_s4_280, 0x0724u);
        uint er = (w0123 >> 17) & 0x7fe0u;
        uint eg = (w012 >> 7) & 0x7fe0u;
        uint eb = (w01 << 3) & 0x7fe0u;
        emissive = float3(
            mad(exposure, unpackHalf2x16(er).x, -0.0),
            mad(exposure, unpackHalf2x16(eg).x, -0.0),
            mad(exposure, unpackHalf2x16(eb).x, -0.0)
        ) * em_scale;
        active_sample = (abs(emissive.x) + abs(emissive.y) + abs(emissive.z)) != 0.0;
    }

    uint interior_id = ((b5 << 6) & 0x1fc0u) | (b4 & 63u);
    bool is_interior = (interior_id != 0u) && (interior_id != 0x1ffdu);
    uint s87_probe_int = bitfieldExtract(v4_raw, 17, 12);

    float3 out_rgb = ((float3)(0.0));

    if (active_sample) {
        Cell srv_s5_060 = table_cell(5u, 0x0060u);
        float water_h = unpackHalf2x16(probeHeight(srv_s5_060, probe_id)).x;
        if (water_h == asfloat(0xc47a0000u)) {
            water_h = sbuf_f1(cb_s5_220, 0x013cu);
        }
        uint hmap_idx = sbuf_u1(buf_s4_280, 0x07ecu);
        float pos_z_rel = probe_pos.z - world_origin.z;
        bool under_water = (water_h != asfloat(0xc47a0000u)) && (pos_z_rel < water_h);

        Cb cb_bc0 = table_cb(4u, 0x0bc0u);
        float vis_atten = 1.0;
        if (!under_water && hmap_idx != 0u) {
            float2 hm_scale = sbuf_f2(cb_bc0, 0x0210u);
            float2 hm_off = sbuf_f2(cb_bc0, 0x0220u);
            Picked tex_hm = bindless_tsharp(hmap_idx);
            float2 uv = float2(
                mad(hm_scale.x, probe_pos.x - world_origin.x, hm_off.x),
                mad(-hm_scale.y, probe_pos.y - world_origin.y, 1.0 - hm_off.y)
            );
            float hm_z = sample2D_lz(tex_hm, S_BORDER_LIN_18, uv).x;
            float hm_fade = sbuf_f1(cb_bc0, 0x0b30u);
            vis_atten = saturate(rcp_posinf_mul2(hm_fade) * (hm_fade + (pos_z_rel - hm_z)));
        }

        uint s41_flags = sbuf_u1(cb_s5_220, 0x0054u);
        bool tint_flag = s87_probe_int != 0u;
        float hit_dist = max(0.0, hit_dist_raw);
        float3 pos_rel = float3(probe_pos.x - world_origin.x, probe_pos.y - world_origin.y, pos_z_rel);

        float3 atmo_col = ((float3)(0.0));
        float atmo_max_dist = 0.0;
        bool atmo_hit_uw = false;
        bool atmo_is_sky = false;
        float atmo_hit_vis = 1.0;
        float3 atmo_hit_pos_rel = ((float3)(0.0));
        uint shading_kind = 2u; 

        if (hit_dist < 10000.0) {
            float3 hit_pos = mad(((float3)(hit_dist)), ray_dir, probe_pos);
            float3 hit_pos_rel = hit_pos - world_origin.xyz;

            bool hit_water_valid = (water_h != asfloat(0xc47a0000u)) && (((b4 & 0x40u) != 0u) || under_water);
            float water_depth = hit_water_valid ? max(0.0, water_h - hit_pos_rel.z) : 0.0;
            bool hit_under_water = water_depth > 0.0;

            float rdotn = mad(ray_dir.x, surf_n.x, mad(ray_dir.y, surf_n.y, ray_dir.z * surf_n.z));
            float ndotv = mad(-ray_dir.x, surf_n.x, mad(-ray_dir.y, surf_n.y, -(ray_dir.z * surf_n.z)));
            float3 refl_dir = mad(((float3)(-(2.0 * rdotn))), surf_n, ray_dir);

            float v23_bias = 0.0;
            if (((s41_flags >> 20) & 1u) != 0u) {
                v23_bias = max(sbuf_f1(cb_s5_220, 0x0214u), sbuf_f1(cb_s5_220, 0x0064u) * hit_dist);
            }

            float surf_rough_c = 0.0;
            float v39_sss = 0.0;
            float v42_diff_k = 0.0;
            uint v43_sss_flag = 0u;
            if (surf_rough > 0.0) {
                surf_rough_c = saturate(surf_rough + 0.0);
                float r02 = asfloat(0x3e4ccccdu) * surf_rough_c;
                float r2 = saturate(2.0 * surf_rough_c);
                if (r02 > 0.0) {
                    float e = exp2((1.0 / max(asfloat(0x38d1b717u), r02))
                                 * mad(asfloat(0x3dbb208eu) * r2, r2, asfloat(0xbdc4f9d9u)));
                    v39_sss = (0.25 * e) * mad(e, e, 3.0);
                }
                v42_diff_k = mad(asfloat(0xbf19999au), r2, 1.0);
                v43_sss_flag = 16u;
            }

            float s34_d = sbuf_f1(cb_s5_220, 0x0030u);
            float v15_dist_fade = saturate(rcp_posinf_mul2(s34_d) * mad(s34_d, -0.5, hit_dist));

            bool fast_foliage = (flag15 != 0u) && !is_interior;
            atmo_max_dist = hit_dist;
            atmo_hit_uw = hit_under_water;
            atmo_hit_pos_rel = hit_pos_rel;

            if (fast_foliage) {
                shading_kind = 0u;
                atmo_col = eval_probe_pre_A(
                    hit_pos, ray_dir, surf_albedo, interior_id,
                    cb_s5_220, buf_s4_280, raw_s4_280
                );
                if ((s41_flags & 0x00400020u) != 0u && !hit_under_water && hmap_idx != 0u) {
                    float2 hm_s = sbuf_f2(cb_bc0, 0x0210u);
                    float2 hm_o = sbuf_f2(cb_bc0, 0x0220u);
                    Picked tex_hm = bindless_tsharp(hmap_idx);
                    float2 uv = float2(mad(hm_s.x, hit_pos_rel.x, hm_o.x), mad(-hm_s.y, hit_pos_rel.y, 1.0 - hm_o.y));
                    float hm_z = sample2D_lz(tex_hm, S_BORDER_LIN_18, uv).x;
                    float hm_fade = sbuf_f1(cb_bc0, 0x0b30u);
                    atmo_hit_vis = saturate(rcp_posinf_mul2(hm_fade) * (hm_fade + (hit_pos_rel.z - hm_z)));
                }
            } else {
                shading_kind = 1u;
                float bias_d = min(hit_dist, mad(asfloat(0x3e4ccccdu), saturate(4.0 * hit_dist), asfloat(0x3d4ccccdu)));
                float3 n_m_r = surf_n - ray_dir;
                float3 p_bias = mad(((float3)(rsqrt(mad(n_m_r.x, n_m_r.x, mad(n_m_r.z, n_m_r.z, n_m_r.y * n_m_r.y))))), n_m_r * bias_d, hit_pos);
                float3 rnd = hash_3d_u24(-ray_dir);

                float hit_vis = 1.0;
                if (!under_water && hmap_idx != 0u) {
                    float2 hm_s = sbuf_f2(cb_bc0, 0x0210u);
                    float2 hm_o = sbuf_f2(cb_bc0, 0x0220u);
                    Picked tex_hm = bindless_tsharp(hmap_idx);
                    float2 uv = float2(mad(hm_s.x, hit_pos_rel.x, hm_o.x), mad(-hm_s.y, hit_pos_rel.y, 1.0 - hm_o.y));
                    float hm_z = sample2D_lz(tex_hm, S_BORDER_LIN_18, uv).x;
                    float hm_fade = sbuf_f1(cb_bc0, 0x0b30u);
                    hit_vis = saturate(rcp_posinf_mul2(hm_fade) * (hm_fade + (hit_pos_rel.z - hm_z)));
                }
                atmo_hit_vis = hit_vis;

                float3 sh_front, spec_front;
                float sun_vis_front;
                eval_probe_indirect_and_vis(
                    p_bias, hit_pos, surf_n, false, true, refl_dir, rnd,
                    interior_id, is_interior, (interior_id == 0u) && !under_water,
                    interior_id != 0x1ffdu, hit_vis, p_bias.xy,
                    buf_s4_280, raw_s4_280, sh_front, spec_front, sun_vis_front
                );

                float3 canopy_ao = ((float3)(1.0));
                float3 diff_acc = ((float3)(0.0));
                float3 spec_acc = ((float3)(0.0));
                float sun_vis_back = 0.0;

                if (((s41_flags >> 2) & 1u) != 0u) {
                    TSharp tex_900 = table_tsharp(4u, 0x0900u);
                    float3 brdf3 = sample2D_lz(tex_900, S_CLAMP_LIN_18, float2(clamp(ndotv, asfloat(0x38d1b717u), 1.0), 0.5)).rgb;
                    float3 sh_scaled = sh_front * asfloat(0x3ea2f983u);
                    diff_acc = sh_scaled * brdf3.z;

                    if (v43_sss_flag != 0u && sbuf_f1(buf_s4_280, 0x07dcu) < surf_rough_c) {
                        float3 p_back = mad(ray_dir - surf_n, ((float3)(0.25)), hit_pos);
                        uint back_int_id = (flag17 != 0u) ? 0x1ffeu : interior_id;
                        float3 sh_back, unused_sp;
                        eval_probe_indirect_and_vis(
                            p_back, hit_pos, surf_n, true, false, ((float3)(0.0)), rnd,
                            back_int_id, is_interior, !is_interior && (back_int_id == 0u) && !under_water,
                            back_int_id != 0x1ffdu, hit_vis, hit_pos.xy,
                            buf_s4_280, raw_s4_280, sh_back, unused_sp, sun_vis_back
                        );
                        diff_acc = mad(((float3)(asfloat(0x3d9ba11bu) * v39_sss)), sh_back, diff_acc);
                    }

                    uint4 buf_2e0 = table_vsharp(4u, 0x02e0u);
                    TSharp tex_4c0 = table_tsharp(4u, 0x04c0u);
                    TSharp tex_a00 = table_tsharp(4u, 0x0a00u);
                    float ao_scale = sbuf_f1(buf_s4_280, 0x06e8u);
                    float4 c7b8 = sbuf_f4(buf_s4_280, 0x07b8u);
                    float4 c798 = sbuf_f4(buf_s4_280, 0x0798u);
                    float4 c7a8 = sbuf_f4(buf_s4_280, 0x07a8u);
                    float4 e6d8 = sbuf_f4(buf_2e0, 0x06d8u);
                    float2 e6ec = sbuf_f2(buf_2e0, 0x06ecu);
                    float2 ao_uv = float2(mad(e6d8.z, hit_pos_rel.x, e6ec.x), mad(e6d8.w, hit_pos_rel.y, e6ec.y));
                    float s4c0 = sample2D_lz(tex_4c0, S_CLAMP_LIN_14, ao_uv).x;
                    float sa00 = sample2D_lz(tex_a00, S_CLAMP_LIN_14, ao_uv).x;
                    float e6d0 = sbuf_f1(buf_2e0, 0x06d0u);

                    float f0_spec = asfloat(0x3d23d70au) * (brdf3.y - brdf3.x);
                    spec_acc = mad(((float3)(0.0)), spec_front - sh_scaled, sh_scaled) * f0_spec;
                    diff_acc *= (1.0 - f0_spec);

                    float dist_h = sqrt(mad(hit_pos.z, hit_pos.z, mad(hit_pos.x, hit_pos.x, hit_pos.y * hit_pos.y)));
                    float ext_w = saturate((is_interior ? 0.0 : 1.0) - saturate(mad(c798.x, dist_h, c798.y)));
                    float3 ao_base = float3(
                        mad(c7a8.w - c7a8.x, ext_w, c7a8.x),
                        mad(c7b8.x - c7a8.y, ext_w, c7a8.y),
                        mad(c7b8.y - c7a8.z, ext_w, c7a8.z)
                    );
                    float h_diff = mad(-c798.z, sa00, mad(-(e6d8.y - e6d0), s4c0, hit_pos_rel.z - e6d0) - c7b8.w);
                    float h_f = saturate(rcp_posinf(c798.z) * h_diff);
                    float cov = saturate(c7b8.z * sa00);
                    canopy_ao = mad(mad(1.0 - ao_base, ((float3)(h_f)), ao_base - 1.0), ((float3)(cov)), ((float3)(1.0))) * ao_scale;
                    diff_acc *= canopy_ao;
                    spec_acc *= canopy_ao;
                }

                eval_surface_lights(
                    hit_pos, hit_pos_rel, surf_n, hit_dist, water_depth, hit_vis,
                    sun_vis_front, sun_vis_back, surf_rough_c, v39_sss, v42_diff_k, v43_sss_flag,
                    v15_dist_fade, v23_bias, canopy_ao, interior_id, is_interior, s41_flags,
                    cb220_0c, world_origin.xyz, buf_s4_280, cb_bc0, diff_acc
                );

                atmo_col = mad(diff_acc, surf_albedo, spec_acc);
            }
        } else {
            float s20_fade_base = sbuf_f1(buf_s4_280, 0x071cu);
            float2 s22_planet = sbuf_f2(cb_bc0, 0x0918u);
            float4 s28_atmo = sbuf_f4(cb_bc0, 0x03e0u);
            float dist0 = sqrt(mad(probe_pos.z, probe_pos.z, mad(probe_pos.x, probe_pos.x, probe_pos.y * probe_pos.y)));

            atmo_col = eval_sky_ray(
                pos_rel, probe_pos, ray_dir, cos_a, sin_a, rad_xy, dist0,
                cb_bc0, buf_s4_280, s20_fade_base, s22_planet, s28_atmo
            );
            atmo_max_dist = s22_planet.y * 2.0;
            atmo_hit_uw = ray_dir.z < 0.0;
            atmo_is_sky = true;
        }

        
        atmo_col = apply_atmosphere(
            atmo_col, probe_pos, pos_rel, ray_dir, cos_a, sin_a, rad_xy, atmo_max_dist,
            water_h, under_water, atmo_hit_uw, s41_flags, atmo_is_sky,
            atmo_hit_vis, atmo_hit_pos_rel, world_origin.xyz, cb_bc0, buf_s4_280
        );

        out_rgb = atmo_col;
        if (shading_kind == 1u) {
            if (tint_flag) {
                uint4 buf_s5_020 = table_vsharp(5u, 0x0020u);
                float3 tint_v = sbuf_f4(buf_s5_020, 0x0148u).rgb;
                float tf = is_interior ? 0.0 : 1.0;
                out_rgb *= mad(tint_v, ((float3)(tf)), ((float3)(1.0 - tf)));
            }
        } else if (shading_kind == 2u) {
            uint4 buf_s5_020 = table_vsharp(5u, 0x0020u);
            float4 tint_v = sbuf_f4(buf_s5_020, 0x0148u);
            float tf = tint_flag ? 1.0 : 0.0;
            float tf_inv = 1.0 - tf;
            float3 tinted = float3(
                mad(tint_v.x, tf, tf_inv) * atmo_col.x,
                mad(tint_v.y, tf, tf_inv) * atmo_col.y,
                mad(tint_v.z, tf, tf_inv) * atmo_col.z
            );

            if (ray_dir.z < 0.0 && !under_water) {
                float s20_fade_base = sbuf_f1(buf_s4_280, 0x071cu);
                float2 s22_planet = sbuf_f2(cb_bc0, 0x0918u);
                float4 s28_atmo = sbuf_f4(cb_bc0, 0x03e0u);
                float3 refl_dir = float3(ray_dir.x, ray_dir.y, mad(-2.0, ray_dir.z, ray_dir.z));
                float3 refl_pos_rel = ((float3)(10000.0)) - world_origin.xyz;
                float3 refl_col = eval_sky_ray(
                    refl_pos_rel, ((float3)(10000.0)), refl_dir, cos_a, sin_a, rad_xy,
                    asfloat(0x46875104u),
                    cb_bc0, buf_s4_280, s20_fade_base, s22_planet, s28_atmo
                );
                float ndotv = clamp(-ray_dir.z, asfloat(0x38d1b717u), 1.0);
                float om = 1.0 - ndotv;
                float om2 = om * om;
                float fresnel = mad((asfloat(0x3f7ae148u) * om2) * om2, om, asfloat(0x3ca3d70au));
                tinted = mad(((float3)(fresnel)), refl_col - tinted, tinted);
            }

            out_rgb = (surf_albedo * vis_atten) * tinted;
        }
        if (shading_kind != 2u && ((s41_flags >> 6) & 1u) != 0u && (abs(emissive.x) + abs(emissive.y) + abs(emissive.z)) != 0.0) {
            out_rgb = emissive;
        }
    }

    
    uint4 buf_220 = table_vsharp(4u, 0x0220u);
    float inv_exp = sbuf_f1(buf_220, 0x000cu);
    float3 final_rgb = out_rgb * inv_exp;

    uint out_x = tile_px * probe_res + cx;
    uint out_y = tile_py * probe_res + cy;

    if (sbuf_u1(cb_s5_220, 0x0138u) == 0u) {
        TSharp uav_1a0 = table_tsharp(5u, 0x01a0u);
        storePlane(uav_1a0, int2(int(out_x), int(out_y)), float4(final_rgb, 0.0));
    } else {
        TSharp uav_1c0 = table_tsharp(5u, 0x01c0u);
        float3 c = clamp(final_rgb, ((float3)(0.0)), ((float3)(asfloat(0x477f8000u))));
        float m = max(max(asfloat(0x37800000u), max(c.y, c.x)), c.z);
        uint e_bits = (asuint(m) + 0x07804000u) & 0x7f800000u;
        float bias = asfloat(e_bits);
        uint r = asuint(bias + c.x);
        uint g = asuint(bias + c.y);
        uint b = asuint(bias + c.z);
        uint rgb9e5 = ((e_bits << 4) + 0x10000000u) | (b << 18) | (g << 9) | (r & 0x1ffu);
        storeWords(uav_1c0, int2(int(out_x), int(out_y)), ((uint4)(rgb9e5)));
    }

    if (active_sample) {
        TSharp tex_760 = table_tsharp(4u, 0x0760u);
        float exp_scale = fetchPlane(tex_760, int2(0, 0)).x;
        uint score = bitfieldExtract(b5, 7, 1) + ((s87_probe_int != interior_id) ? 1u : 0u);
        float em_lum = mad(asfloat(0x3e59999au) * exp_scale, emissive.x,
                       mad(asfloat(0x3f372474u) * exp_scale, emissive.y,
                           (asfloat(0x3d93a92au) * exp_scale) * emissive.z));
        score += (0.25 < em_lum) ? 1u : 0u;
        if (score != 0u) {
            uint wave_sum = WaveActiveSum(score);
            if (WaveIsFirstLane()) {
                uint4 uav_180 = table_vsharp(5u, 0x0180u);
                addRecord(uav_180, probe_id, wave_sum);
            }
        }
    }
}

[WaveSize(32)] [numthreads(32, 1, 1)] void main(uint3 g : SV_GroupID, uint3 l : SV_GroupThreadID) { groupId = g; laneId = uint3(l.x & 7, l.x >> 3, 0); groupId.x += user[1].w; body(); }