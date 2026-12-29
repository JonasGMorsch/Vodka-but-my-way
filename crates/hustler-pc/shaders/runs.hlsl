// Neighbouring mesh draws in one call (`render/runs.rs`): how many groups each of a run has, added up, and the draws' rows brought to the card.
// dxc -T cs_6_6 -E main -O3 -Fo runs.dxil runs.hlsl
//
// What the recorder wrote, at places counted in bytes: a list (the number of runs at 0, the places of their heads from 16 on); a head (draws, bytes of a row, where
// it goes, bytes of what the pixel program has behind it; from 16 on for each draw where its row is, then 0 and which buffer has its number of groups and where, or that number and one more).
// What a run becomes: 16 bytes for the call that draws, 64 with the sums, room for 16 rows, and for the 16 of the pixel program.
#define ROOTS "RootFlags(CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED), RootConstants(num32BitConstants=1, b0), SRV(t0), UAV(u0)"
cbuffer W : register(b0) { uint list; };
ByteAddressBuffer said : register(t0);
RWByteAddressBuffer to : register(u0);

[RootSignature(ROOTS)]
[numthreads(64, 1, 1)]
void main(uint run : SV_GroupID, uint i : SV_GroupIndex) {
    uint head = said.Load(list + 16 + 4 * run);
    uint4 h = said.Load4(head);
    uint draws = min(h.x, 16u), row = h.y >> 2, at = h.z, pixel = h.w >> 2;
    if (i == 0) {
        uint sum = 0;
        for (uint d = 0; d < 16; ++d) {
            uint upto = 0xffffffff;
            if (d < draws) {
                uint4 of = said.Load4(head + 16 + 16 * d);
                uint groups = of.y - 1;
                if (of.y == 0) {
                    ByteAddressBuffer numbers = ResourceDescriptorHeap[NonUniformResourceIndex(of.z)];
                    uint3 n = numbers.Load3(of.w);
                    groups = n.y != 0 && n.z != 0 ? n.x : 0;
                }
                // (What nobody wrote: no more than a call may have.)
                sum += min(groups, 65535u - min(sum, 65535u));
                upto = sum;
            }
            to.Store(at + 16 + 4 * d, upto);
        }
        to.Store3(at, uint3(sum, 1, 1));
    }
    for (uint k = i; k < draws * row; k += 64) {
        uint from = said.Load(head + 16 + 16 * (k / row));
        to.Store(at + 80 + 4 * k, said.Load(from + 4 * (k % row)));
    }
    for (uint p = i; p < draws * pixel; p += 64) {
        uint from = said.Load(head + 16 + 16 * (p / pixel)) + 4 * row;
        to.Store(at + 80 + 64 * row + 4 * p, said.Load(from + 4 * (p % pixel)));
    }
}
