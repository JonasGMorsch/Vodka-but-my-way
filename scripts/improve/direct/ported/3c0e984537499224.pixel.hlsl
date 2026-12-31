// 3c0e984537499224, pixel: PS_SingleDrawBlurLowMaskUpscale2x_cf680297. The title's hair blur, over the finished picture, after the upscaler: where hair is (stencil & 7 == 5
// in the small picture, or beside it) a Gauss of 5 x 5 pixels hides that strands are thinned out by dice. It goes across the strands as well as along them, and the
// hair looks as if it were drawn small. Here it goes along them: the direction is that in which the picture around the pixel changes least; where there is none it is the title's.
// The look around is wide (36 corners, five pixels apart, each the mean of four pixels): strands run straight for long, and what an upscaler leaves of noise while the hair moves does
// not; a look of eight pixels followed the noise and drew worms and ladders. The four pixels of a quad have one direction and read a quarter of it each.
cbuffer Own : register(b0, space0) { uint4 own[4]; };
ByteAddressBuffer view : register(t128, space1);
Texture2D<float4> picture : register(t0, space2);
Texture2D<uint2> marks : register(t1, space2);
Texture2D<float4> mask : register(t2, space2);
Texture2D<float4> depth : register(t3, space2);

static const int REACH = 8;           // pixels of the finished picture to either side, along
static const float ALONG = 4.0f;      // the Gauss along, in pixels
float3 at(int2 p, int2 last) { return picture.Load(int3(clamp(p, 0, last), 0)).xyz; }
// (Light as an eye has it, so that a bright strand does not decide alone.)
float grey(float3 c) { float l = dot(max(c, 0.0f), float3(0.2126f, 0.7152f, 0.0722f)); return sqrt(l); }
float3 between(float2 p, int2 last)
{
    float2 q = floor(p); float2 f = p - q; int2 i = int2(q);
    return lerp(lerp(at(i, last), at(i + int2(1, 0), last), f.x), lerp(at(i + int2(0, 1), last), at(i + int2(1, 1), last), f.x), f.y);
}

// The changes of the picture around a quad: across squared, down squared, both.
float3 around(int2 p, int2 last)
{
    int2 origin = p & ~1; uint own_part = uint(p.x & 1) + 2u * uint(p.y & 1);
    float mine[9]; float g[36];
    [unroll] for (uint k = 0u; k < 9u; ++k)
    {
        uint c = 4u * k + own_part; int2 q = origin + int2(int(c % 6u) * 5 - 13, int(c / 6u) * 5 - 13);
        mine[k] = grey(at(q, last)) + grey(at(q + int2(2, 1), last)) + grey(at(q + int2(1, 3), last)) + grey(at(q + int2(3, 2), last));
    }
    [unroll] for (uint n = 0u; n < 9u; ++n)
    {
        g[4u * n] = QuadReadLaneAt(mine[n], 0u); g[4u * n + 1u] = QuadReadLaneAt(mine[n], 1u); g[4u * n + 2u] = QuadReadLaneAt(mine[n], 2u); g[4u * n + 3u] = QuadReadLaneAt(mine[n], 3u);
    }
    float3 sum = 0.0f;
    [unroll] for (uint b = 0u; b < 5u; ++b) [unroll] for (uint a = 0u; a < 5u; ++a)
    {
        float w = exp(-(float(a) - 2.0f) * (float(a) - 2.0f) / 8.0f - (float(b) - 2.0f) * (float(b) - 2.0f) / 8.0f);
        float tl = g[b * 6u + a], tr = g[b * 6u + a + 1u], bl = g[b * 6u + a + 6u], br = g[b * 6u + a + 7u], dx = tr + br - tl - bl, dy = bl + br - tl - tr;
        sum += w * float3(dx * dx, dy * dy, dx * dy);
    }
    return sum;
}

float3 main(float4 position : SV_Position) : SV_Target
{
    int2 p = int2(position.xy);
    int2 large = int2(own[2].w & 0xffffu, own[2].w >> 16), small = int2(own[3].x & 0xffffu, own[3].x >> 16);
    float3 here = picture.Load(int3(p, 0)).xyz;
    float3 runs = around(p, large - 1);    // (before anything leaves: all four of a quad)
    float2 ratio = float2(small) / float2(large);
    int2 s = int2(float2(p) * ratio + 0.5f);
    if (!(mask.Load(int3(s / 16, 0)).x >= 0.5f)) return here;
    // the hair nearest to it in the small picture: 0 here, 1 beside, 2 at a corner
    uint best = 65535u; int2 found = 0;
    [unroll] for (int y = -1; y <= 1; ++y) [unroll] for (int x = -1; x <= 1; ++x)
    {
        int2 q = clamp(s + int2(x, y), 0, small - 1); uint far = uint(abs(x) + abs(y));
        if (far < best && (marks.Load(int3(q, 0)).y & 7u) == 5u) { best = far; found = q; }
    }
    if (best == 65535u) return here;
    // the title's width of the blur, by how large a hair is there
    float3 v = asfloat(view.Load3(4u + ((own[3].y & 3u) << 2u)));
    float away = abs(v.y) * abs(1.0f / (v.z + 1.0f - depth.Load(int3(found, 0)).x));
    float wide = lerp(asfloat(own[2].y), asfloat(own[2].z), saturate(0.0002f * float(small.y) / max(1e-6f, abs(v.x) * away)));
    float narrow = 0.5f / max(1e-6f, wide * wide);
    float share = exp(-2.0f * narrow * float(max(int(best) - 2, 0)));
    int2 last = large - 1;

    float3 round = 0.0f; float rounds = 0.0f; float xx = runs.x, yy = runs.y, xy = runs.z;
    float d = sqrt((xx - yy) * (xx - yy) + 4.0f * xy * xy), sure = d / max(xx + yy, 1e-9f);
    // (the vector of the greatest change, turned by a quarter)
    float2 across = xx >= yy ? float2(xx - yy + d, 2.0f * xy) : float2(2.0f * xy, yy - xx + d);
    float2 way = float2(-across.y, across.x) * rsqrt(max(dot(across, across), 1e-20f));
    float3 sum = here; float all = 1.0f;
    [loop] for (int k = 1; k <= REACH; ++k)
    {
        float w = exp(-0.5f * float(k * k) / (ALONG * ALONG));
        sum += w * (between(float2(p) + way * float(k), last) + between(float2(p) - way * float(k), last)); all += 2.0f * w;
    }
    [unroll] for (int m = -1; m <= 1; ++m) [unroll] for (int n = -1; n <= 1; ++n)
    {
        float w = exp(-narrow * dot(float2(n, m) * ratio, float2(n, m) * ratio)); round += w * at(p + int2(n, m), last); rounds += w;
    }
    float3 made = lerp(round / rounds, sum / all, smoothstep(0.05f, 0.25f, sure));
    return lerp(here, made, share);
}
