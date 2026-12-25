use chimera::airway::network::{AirwayNetwork, Area, TubeSpec};
use chimera::anatomy::human::{ArticKey, BodyName};
use chimera::control::score::{Gesture, Targets};
use chimera::engine::Engine;

fn voice(body: BodyName, hold: bool, chunk: usize) -> Vec<u32> {
    let mut engine = Engine::new(48000.0);
    engine.set_body(body);
    engine.voice_mut().airway.net.hold_geometry = hold;
    let close = Targets::default().with(ArticKey::LipAp, 0.0);
    let open = Targets::default()
        .with(ArticKey::LipAp, 0.9)
        .with(ArticKey::Jaw, 0.6);
    engine.schedule(
        &[
            Gesture::new(0.04, 0.13, 0.01, 0.02, 1.0, close),
            Gesture::new(0.13, 0.28, 0.03, 0.01, 1.0, open),
        ],
        0.0,
        true,
    );
    engine.set_gate(1.0);
    let mut pcm = vec![0.0; 24000];
    for block in pcm.chunks_mut(chunk) {
        engine.render(block);
    }
    assert!(pcm.iter().all(|v| v.is_finite()) && pcm.iter().any(|v| v.abs() > 0.01));
    pcm.into_iter().map(f32::to_bits).collect()
}

#[test]
fn held_and_recomputed_speech_match_bit_for_bit() {
    for body in [BodyName::Male, BodyName::Female, BodyName::Child] {
        let reference = voice(body, false, 128);
        for chunk in [128, 71] {
            let actual = voice(body, true, chunk);
            let first = reference.iter().zip(actual).position(|(&a, b)| a != b);
            assert_eq!(first, None, "{body:?}, {chunk}");
        }
    }
}

#[test]
fn partial_ramps_and_mid_block_edits_match_the_reference() {
    let mut plain = AirwayNetwork::new(96000.0);
    let tube = plain.add_tube(TubeSpec::new("tube", 40, 17.5, Area::Uniform(3.0)));
    plain.add_radiation(tube.last_node());
    plain.finalize();
    let mut held = plain.clone();
    assert!(held.hold_geometry);
    plain.hold_geometry = false;
    let k = tube.node(10);
    for i in 0..768 {
        for net in [&mut held, &mut plain] {
            if i % 128 == 0 {
                let mut areas = [3.0; 40];
                if i == 256 || i == 384 {
                    areas[10] = 0.0;
                }
                areas[22..].fill(if i < 384 { 1.0 } else { 2.0 });
                net.set_tube_targets(tube, &areas, None, None);
                net.begin_block(128);
            }
            match i {
                20 => net.amin[k] = 0.0,
                40 => net.amin[k] = 1.5,
                58 => net.area[k] = 2.0,
                80 => net.dx[k] *= 1.01,
                90 => net.viscous_scale *= 1.25,
                96 => net.closed_area = 1.6,
                99 => net.closed_area = 0.0002,
                104 => net.min_node_area = 1.1,
                135 | 257 => net.snap_to_targets(),
                _ => {}
            }
            net.ext_flow[tube.first_node()] = if i % 64 < 7 { 180.0 } else { 0.0 };
        }
        held.hold_geometry = !(190..220).contains(&i);
        held.branch_area.fill(123.0);
        let sample = plain.step();
        assert!(sample.is_finite());
        assert_eq!(held.step().to_bits(), sample.to_bits(), "sample {i}");
        for (a, b) in [
            (&plain.p, &held.p),
            (&plain.u, &held.u),
            (&plain.branch_area, &held.branch_area),
        ] {
            assert!(
                a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()),
                "state {i}"
            );
        }
        if matches!(i, 21 | 41 | 400 | 600) {
            assert_eq!(held.branch_area[tube.branch(10)] == 0.0, i == 21 || i == 400);
        }
    }
}
