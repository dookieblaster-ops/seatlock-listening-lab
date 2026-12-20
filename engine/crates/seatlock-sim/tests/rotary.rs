//! Rotary array: ring cabinet, turning windows, labels, and cost.

use seatlock_core::design::DesignFile;
use seatlock_sim::{builtin, listen_package, simulate, SimulateRequest};

fn load() -> DesignFile {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../designs/examples/rotary-array.seatlock.json"
    ))
    .unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn rotary_example_has_eight_outward_drivers_and_turning_off() {
    let design = load();
    assert_eq!(design.speaker.radiators.len(), 8);
    let rotary = design.dsp.rotary.as_ref().expect("rotary setting");
    assert!(!rotary.enabled, "turning stays off by default");
    let registry = builtin();
    let shape = registry
        .create_outer(
            &design.speaker.enclosure.outer.kind,
            &design.speaker.enclosure.outer.fields,
        )
        .unwrap();
    for mount in &design.speaker.enclosure.mounts {
        let pose = shape.mount_pose(&mount.surface, mount.at_m).unwrap();
        assert!(
            pose.outward[2].abs() < 0.2,
            "{} faces {:?}",
            mount.surface,
            pose.outward
        );
        let horiz = (pose.outward[0].powi(2) + pose.outward[1].powi(2)).sqrt();
        assert!(horiz > 0.9, "{} outward {:?}", mount.surface, pose.outward);
    }
    let result = simulate(&design, &SimulateRequest::default(), &registry);
    assert_eq!(result.radiators.len(), 8, "{:?}", result.issues);
    let label = result.fidelity.ignored.join(" | ");
    assert!(
        label.contains("moving-source pitch shift is not modeled"),
        "{label}"
    );
    assert!(label.contains("the drivers stay still"), "{label}");
    assert!(
        label.contains("the sound depends on where the listener sits"),
        "{label}"
    );
    let report = result.rotary.expect("rotary report");
    assert!(!report.enabled);
    assert_eq!(report.turn_gains.len(), 64);
    assert_eq!(report.turn_gains[0].len(), 8);
    assert!(report.turn_gains.iter().flatten().all(|gain| *gain >= 0.0));
    // Cost: eight ND65-4 at $23.98 and two KABD-4100 boards at $89.98, DSP on those boards.
    assert!(result.cost.complete, "{:?}", result.cost.problems);
    let drivers = result
        .cost
        .lines
        .iter()
        .find(|line| line.item.contains("ND65-4"))
        .expect("driver line");
    assert_eq!(drivers.quantity, 8.0);
    let amps = result
        .cost
        .lines
        .iter()
        .find(|line| line.item.contains("KABD-4100") && !line.item.contains("DSP"))
        .expect("amp line");
    assert_eq!(amps.quantity, 2.0);
}

#[test]
fn sealed_test_is_unchanged_when_rotary_is_absent() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../designs/examples/sealed-test.seatlock.json"
    ))
    .unwrap();
    let design: DesignFile = serde_json::from_str(&text).unwrap();
    assert!(design.dsp.rotary.is_none());
    let result = simulate(&design, &SimulateRequest::default(), &builtin());
    assert!(result.rotary.is_none());
    assert!(!result
        .fidelity
        .ignored
        .iter()
        .any(|line| line.contains("pitch shift")));
}

#[test]
fn listen_package_carries_the_turning_setting() {
    let mut design = load();
    design.dsp.rotary.as_mut().unwrap().enabled = true;
    design.dsp.rotary.as_mut().unwrap().rpm = 200.0;
    let pack = listen_package(&design, &builtin(), 48_000.0, false, 0);
    assert_eq!(pack["rotary"]["enabled"], true);
    assert_eq!(pack["rotary"]["rpm"], 200.0);
    assert_eq!(pack["rotary"]["speakers"], 8);
    assert_eq!(pack["channels"].as_array().unwrap().len(), 8);
}

#[test]
fn turning_on_still_graphs_the_stopped_cabinet() {
    let mut design = load();
    let registry = builtin();
    let stopped = simulate(&design, &SimulateRequest::default(), &registry);
    design.dsp.rotary.as_mut().unwrap().enabled = true;
    let turning = simulate(&design, &SimulateRequest::default(), &registry);
    assert_eq!(stopped.summed_spl_db, turning.summed_spl_db);
    let label = turning.fidelity.ignored.join(" | ");
    assert!(label.contains("turning stopped"), "{label}");
}
