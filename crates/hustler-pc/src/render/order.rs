//! A frame's shadow maps are drawn beside the first of its lighting (`LARP_PC_SHADOWS_BESIDE=1`, off by default).
//!
//! The engine draws the shadow maps between the surfaces and a small list that finishes those (decals, weather, water), and the lighting comes behind it.
//! Its first 1.5 ms are dispatches that need nothing of the shadow maps; but they need the small list, and so the shadow maps, 1.8 ms of triangles that
//! leave the card's units with little to do, have nothing beside them. Here the small list goes first, then the shadow maps on the graphics queue and that
//! part of the lighting on the queue beside it ([`super::submit`]). Nothing is a frame older for it, and nothing is copied.
//!
//! What belongs to which part is told by its programs ([`Part`], [`Mark`]). That the parts have nothing in common, byte for byte, was seen in three
//! written-down frames (12/29/2026, `swap2.py`); a list that is none of these is never overtaken.
use std::sync::atomic::AtomicU64;

use super::live::Live;

/// What a list of ours is in this.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Part {
    /// Nothing that is known here: all before it has run, and it overtakes nothing.
    #[default]
    Other,
    /// Shadow maps, with the culling for them.
    Shadows,
    /// What stays behind them where they are held back: the puddles' map, which is culled into the same memory, and the shadows of what light goes through
    /// (glass, particles), which are tested against the shadow maps: all of that pass, from its clear on.
    Held,
    /// A few words of the processor's, and the counts of the decals.
    Between,
    /// The list that finishes the surfaces.
    Surfaces,
    /// Lighting that needs no shadow map: dispatches alone, for the queue beside.
    Light,
}

/// What the program of a dispatch says of its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    Nothing,
    Decals,
    Shadows,
    Puddles,
    /// The usual culling: of many lists.
    Culls,
    /// The first of the list that finishes the surfaces.
    Surfaces,
    /// The first of the lighting.
    Light,
    /// The first of the second list of the lighting; and of two later ones ([`TRACED`]).
    Traces,
    /// The one behind that, in the lighting alone.
    Gathers,
}

/// What the first rays of the lighting wrote into last: the program that traces them does the same later for glass and for water, into others.
pub(crate) static TRACED: AtomicU64 = AtomicU64::new(0);

pub(crate) fn on() -> bool {
    static SET: Live = Live::new("LARP_PC_SHADOWS_BESIDE");
    SET.get() == Some(1)
}

/// The dispatches of that part of the lighting, sorted: it ends in front of any other. (At night, in rain or in a room there may be one that reads the shadow
/// maps, which nobody has looked at.)
const LIGHTING: [u64; 34] = [
    0x03e3_e267_83a5_799b, // CS_RayBudgeting_Cull_RayBinning
    0x1171_43a2_78e9_a631, // CS_ScreenSpaceBentConesCheckerboard
    0x1426_4103_296a_a43a, // CS_Primary_RegisterAllocationRequests
    0x1721_8ee0_955e_2a1f, // LightMixOutputCS_CombinedThrow
    0x2809_db6c_31de_483d, // CS_GenerateRayBinOffsets
    0x2cc4_c197_ee29_e291, // CS_Tiling_Generate_Opaque
    0x321c_c098_721d_9ca3, // CS_Primary_Schedule
    0x3592_426e_3e91_42d8, // CS_Primary_GatherVBuffer_WithFar
    0x3932_709b_61f0_74d0, // CS_Tiling_Clear
    0x39f0_e9ae_b156_a61c, // CS_ScreenProbes_ActivateRays
    0x50e8_5445_3343_3879, // CS_ClearRayCounts
    0x570f_1473_f464_1b30, // CS_ClearShaderBins
    0x66d8_f8f6_a74f_eddb, // CS_ScreenProbes_GenerateRayBins
    0x6d7f_e774_5ab9_c6d8, // CS_RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar
    0x715d_a27a_0501_263f, // CS_Primary_UpdateVirtualTable
    0x7168_dd78_1ca7_efb9, // CS_RayPrePass_Opaque_SSR
    0x7414_47eb_077a_e6d3, // CS_LightMixer_ActivateIrradianceCache
    0x75b2_d419_d73b_f6e6, // CS_Primary_GenerateAllocatorDispatchArgs
    0x76fd_b58d_bf70_1cbe, // CS_ClearRayCounts
    0x9d1d_228b_02e5_6a96, // CS_GenerateRayBinOffsets
    0xa929_1095_52ce_1e84, // CS_WaterTransmittanceOpticalDepthProcessing
    0xab61_9d0b_7b76_84d2, // LightMixOutputCS_Scene_Lights
    0xaf70_2fa3_ced4_e6be, // CS_ScreenProbes_DownsampleDepthCoordMinMaxBuffer
    0xb131_7a69_b110_72be, // CS_VirtualTable_SortJobs
    0xb538_852f_58c9_9307, // CS_ScreenProbes_ActivateProbes
    0xc7d7_a628_3fad_3cd6, // CS_RayBudgeting_Accumulate
    0xcb6a_dcc6_da26_13ff, // CS_ScreenProbes_EvaluateRayRequests_RayBinning
    0xdd30_0c5b_7ad5_fad2, // CS_Primary_GenerateSchedulerDispatchArgs
    0xdd41_1d22_d78b_3625, // CS_GenerateRayBins
    0xdf93_b9fe_80e2_b9c2, // CS_ClearRayBins
    0xe947_e7be_26d0_5c57, // CS_Primary_GenerateArgs
    0xf0c9_1b4d_2578_f5bf, // CS_GenerateMaterialMasks
    0xf22a_76fc_b967_ee59, // CS_ScreenProbes_TraceRays_RayBinning_BVH_Mixed_ShaderBinning_WithFar
    0xf9ed_5334_3e37_1f47, // CS_ClearRayBins
];

/// Whether the lighting that is begun goes on with this program.
pub(crate) fn goes_on(program: u64) -> bool {
    LIGHTING.binary_search(&program).is_ok()
}

impl Mark {
    /// By the hash of the compute program.
    pub(crate) fn of(program: u64) -> Mark {
        match program {
            // CS_ClearDecalArgs, CS_UpdateDecalArgs
            0xebf6_22dc_aeae_13db | 0xe81f_d015_12ba_1002 => Mark::Decals,
            // CS_BatchCullMeshlets_ParaboloidShadows, CS_BatchCullPreSkinnedMeshlets_ParaboloidShadows
            0x764c_a63d_aec9_c616 | 0x87bf_9e3f_2bf2_f052 => Mark::Shadows,
            // CS_BatchCullInitArgs, CS_BatchCullMeshlets, CS_BatchCullPreSkinnedMeshlets
            0x9146_291b_38ea_9ce1 | 0x3b47_1c12_2be7_9b3e | 0x9f01_7d90_1137_7efa => Mark::Culls,
            // PuddleDetectCS
            0x7933_a53d_52c6_862f => Mark::Puddles,
            // CS_ClearScreenTilesArgs
            0x3e7c_51f5_a390_d0f0 => Mark::Surfaces,
            // CS_WaterTransmittanceOpticalDepthProcessing
            0xa929_1095_52ce_1e84 => Mark::Light,
            // CS_RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar
            0x6d7f_e774_5ab9_c6d8 => Mark::Traces,
            // CS_Primary_GatherVBuffer_WithFar
            0x3592_426e_3e91_42d8 => Mark::Gathers,
            _ => Mark::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lighting_goes_on_with_what_was_looked_at_alone() {
        assert!(LIGHTING.is_sorted());
        // Its first ones and those of its second list; not CS_ComputeMinMax and CS_ShadowRenderTiledCascades, which read the shadow maps.
        assert!([0xa929_1095_52ce_1e84, 0x6d7f_e774_5ab9_c6d8, 0x3592_426e_3e91_42d8].into_iter().all(goes_on));
        assert!(![0x07f4_51a1_4b13_fecb, 0x191e_caed_66ee_a3b1, 0].into_iter().any(goes_on));
        assert_eq!((Mark::of(0xa929_1095_52ce_1e84), Mark::of(0x6d7f_e774_5ab9_c6d8), Mark::of(1)), (Mark::Light, Mark::Traces, Mark::Nothing));
    }
}
