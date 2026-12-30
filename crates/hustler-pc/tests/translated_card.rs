//! What `translated::for_card` publishes for each kind of card, as the usual layer does (`larp-gpu`, `vendor.rs`).
use hustler_pc::render::translated::{for_card, Card};
use larp_shader::emit::effective_settings;

const GLASS: u64 = 0xc5d4_ff74_b695_d1f2;

#[test]
fn for_card_publishes_the_usual_layers_facts() {
    // RX 6800: the RX 6000 tuning, no kill exclusion on this family, kills-go-on off by default.
    for_card(Card::Rdna2);
    let s = effective_settings();
    assert!(s.amd && !s.nvidia && s.rdna2 && !s.rx9000 && s.max_wave == 64);
    assert_eq!((s.view_heap, s.view_title), (999_999, 606_782));
    assert!(s.facts.join_edges && s.facts.loop_exit && s.facts.loop_tails && s.facts.rdna2_tuning);
    assert!(!s.facts.rdna3 && s.facts.kill_exclusions.is_empty());
    assert_eq!(s.kills, None);

    // RX 7900 XTX: RDNA 3 facts, the glass kill exclusion, and the card's fast-maths choice (off unless asked).
    for_card(Card::Rdna3);
    let s = effective_settings();
    assert!(s.amd && !s.nvidia && !s.rdna2 && !s.rx9000 && s.max_wave == 64);
    assert!(s.facts.rdna3 && s.facts.join_edges);
    assert!(!s.facts.loop_exit && !s.facts.loop_tails && !s.facts.rdna2_tuning && !s.facts.uniform_first_lane && !s.facts.promoted_cbv_shift);
    assert_eq!(s.facts.kill_exclusions, &[GLASS]);
    assert_eq!(s.kills.as_deref(), Some("all-but:c5d4ff74b695d1f2"));
    // (Bits 256, 512 and 16384: host float multiplication, fast-math flags and the float folds; off on RDNA 3 as in the usual renderer.)
    assert_eq!(s.shader_opt & (256 | 512 | 16384), 0);
    let rdna3_opt = s.shader_opt;

    // RX 9070 XT: RX 9000 allowlist (fast maths on by default), glass exclusion, not RDNA 3.
    for_card(Card::Rdna4);
    let s = effective_settings();
    assert!(s.amd && !s.rdna2 && s.rx9000 && s.max_wave == 64);
    assert!(!s.facts.rdna3 && s.facts.join_edges);
    assert_eq!(s.facts.kill_exclusions, &[GLASS]);
    assert_eq!(s.shader_opt & (256 | 512 | 16384), 256 | 512 | 16384);
    assert_ne!(s.shader_opt, rdna3_opt);

    // GeForce RTX: waves of 32, no AMD forms.
    for_card(Card::Nvidia);
    let s = effective_settings();
    assert!(!s.amd && s.nvidia && !s.rdna2 && !s.rx9000 && s.max_wave == 32);
    assert!(!s.facts.rdna3 && !s.facts.join_edges && s.facts.kill_exclusions.is_empty());
    assert_eq!(s.kills, None);
}
