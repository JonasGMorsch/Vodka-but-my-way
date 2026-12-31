// The strands of hair, combed before the upscaler (src/render/combed.rs).
//
//   dxc -T cs_6_6 -E main -O3 -Fo combed.dxil combed.hlsl
//
// The engine draws hair by numbers: which strand a pixel shows, by dice where a strand is thinner than a pixel. Programs behind that write each such pixel's
// surface, with the direction of its strand, for the light on hair. Here each pixel of hair, and each beside one, takes the mean along that direction: of the
// hair, of what is behind it, and of how much of the line is hair. So dice become strands one can see through. All else is copied.
#define ROOT "RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), RootConstants(num32BitConstants = 20, b0), StaticSampler(s0, filter = FILTER_MIN_MAG_MIP_POINT, addressU = TEXTURE_ADDRESS_CLAMP, addressV = TEXTURE_ADDRESS_CLAMP)"

cbuffer C : register(b0) {
    uint first;             // of five views: the picture, the strands' numbers, the normals, the directions, what is written
    uint width, height;
    uint reach;             // pixels along a strand to either side
    float2 opens;           // how much wider than its distance the view is, turned around: across, up
    float along;            // the Gauss along it, in pixels
    float unused;
    float4 right, up, ahead;
};
SamplerState nearest : register(s0);

static Texture2D<float4> picture = ResourceDescriptorHeap[first];
static Texture2D<uint2> strands = ResourceDescriptorHeap[first + 1];
static Texture2D<float4> normals = ResourceDescriptorHeap[first + 2];
static Texture2D<float4> directions = ResourceDescriptorHeap[first + 3];

bool is_hair(int2 p) { return strands.Load(int3(p, 0)).x != 0; }

// The direction of a strand in the picture. The normal: 24 bits, an octahedron of 12 and 12. The strand is across it: the smaller of its two parts along two axes
// made of the normal, which of them that is, and their signs.
float2 direction(int2 p) {
    uint3 b = uint3(normals.Load(int3(p, 0)).yzw * 255 + 0.5);
    uint bits = b.x | b.y << 8 | b.z << 16;
    float2 o = float2(bits >> 12, bits & 4095) * (2.0 / 4095) - 1;
    float3 n = float3(o, 1 - abs(o.x) - abs(o.y));
    float fold = max(-n.z, 0);
    n.xy += select(n.xy >= 0, -fold, fold);
    n = normalize(n);
    float2 packed = directions.Load(int3(p, 0)).xy;
    uint says = uint(packed.y * 255 + 0.5) >> 4;
    float small = packed.x * 0.70710678, large = sqrt(max(1 - small * small, 0));
    float2 along = (says & 1) ? float2(small, large) : float2(large, small);
    along = select(bool2(says & 4, says & 2), -along, along);
    float s = n.z >= 0 ? 1 : -1, k = 1 / (s + n.z);
    float3 t = along.x * float3(n.x * n.x * k - s, n.x * n.y * k, n.x) + along.y * float3(s * n.x * n.y * k, s * n.y * n.y * k - 1, s * n.y);
    float3 seen = float3(dot(t, right.xyz), dot(t, up.xyz), -dot(t, ahead.xyz));
    float2 at = (float2(p) + 0.5) / float2(width, height) * 2 - 1;
    float2 d = float2(opens.x * seen.x + at.x * seen.z, -(opens.y * seen.y - at.y * seen.z)) * float2(width, height);
    return d * rsqrt(max(dot(d, d), 1e-20));
}

struct Sums { float4 hair, behind; };

void add(inout Sums sums, int2 p, float w) {
    float3 c = picture.Load(int3(clamp(p, 0, int2(width, height) - 1), 0)).xyz;
    // (By its bits: a compiler may take a comparison to be always true.)
    if (any((asuint(c) & 0x7fffffff) >= 0x7f800000)) return;
    if (is_hair(p)) sums.hair += w * float4(c, 1); else sums.behind += w * float4(c, 1);
}

[RootSignature(ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    if (any(id.xy >= uint2(width, height))) return;
    RWTexture2D<float4> to = ResourceDescriptorHeap[first + 4];
    float4 here = picture.Load(int3(p, 0));
    // Hair among the nine around it: four times four pixels, one of each on it.
    float2 size = 1 / float2(width, height), corner = float2(p) * size;
    uint4 a = strands.GatherRed(nearest, corner), b = strands.GatherRed(nearest, corner + float2(size.x, 0));
    uint4 c = strands.GatherRed(nearest, corner + float2(0, size.y)), d = strands.GatherRed(nearest, corner + size);
    if (all((a | b | c | d) == 0)) {
        to[p] = here;
        return;
    }

    // One line for all strands around it: as lines, which have no front, by twice their angle.
    float2 lines = 0;
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            int2 q = p + int2(x, y);
            if (!is_hair(q)) continue;
            float2 v = direction(q);
            lines += exp(-float(x * x + y * y) / 1.3) * float2(v.x * v.x - v.y * v.y, 2 * v.x * v.y);
        }
    }
    float l = length(lines);
    float2 twice = l > 1e-6 ? lines / l : float2(-1, 0);
    // (Half of an angle.)
    float2 way = twice.x > -0.5 ? normalize(float2(1 + twice.x, twice.y)) : normalize(float2(twice.y, 1 - twice.x));

    Sums sums = (Sums)0;
    add(sums, p, 1);
    for (int k = 1; k <= int(reach); ++k) {
        float w = exp(-0.5 * float(k * k) / (along * along));
        for (int side = -1; side <= 1; side += 2) {
            float2 q = float2(p) + way * float(k * side), f = frac(q);
            int2 o = int2(floor(q));
            add(sums, o, w * (1 - f.x) * (1 - f.y));
            add(sums, o + int2(1, 0), w * f.x * (1 - f.y));
            add(sums, o + int2(0, 1), w * (1 - f.x) * f.y);
            add(sums, o + int2(1, 1), w * f.x * f.y);
        }
    }
    if (sums.hair.w < 1e-3) {
        to[p] = here;
        return;
    }
    float share = sums.hair.w / (sums.hair.w + sums.behind.w);
    float3 hair = sums.hair.xyz / sums.hair.w;
    // (What is no hair keeps its own colour behind the strands: it stays as sharp as it is.)
    bool sound = all((asuint(here.xyz) & 0x7fffffff) < 0x7f800000);
    float3 behind = !is_hair(p) && sound ? here.xyz : sums.behind.xyz / max(sums.behind.w, 1e-6);
    to[p] = float4(sums.behind.w < 1e-3 ? hair : lerp(behind, hair, share), here.w);
}
