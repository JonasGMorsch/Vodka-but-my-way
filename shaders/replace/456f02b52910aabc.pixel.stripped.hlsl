// 456f02b52910aabc, pixel: PS_CompositeIndirectDrawBlend (DoF bicubic B-spline
// composite) with depth of field left out (`depth_of_field=off`).
// Drawn with vertex program e732a8b4bea4c0dd (VS_TileGridDefaultPass, 8x8 tile
// grid). With DoF stripped the title still issues the pass every frame, but
// nothing is blended; discarding every pixel avoids the translated shader's
// full 4K output-resolution cost (about 4-7 ms a frame on RX 6800).

struct PSInput
{
    noperspective float4 pos : SV_Position;
    linear float2 uv : TEXCOORD0;
};

float4 main(PSInput input) : SV_Target0
{
    discard;
    return float4(0.0f, 0.0f, 0.0f, 0.0f);
}
