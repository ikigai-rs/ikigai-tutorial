//! "A swappable space": a swap replaces the doors, recomputes what read through the old ones,
//! counts and times itself, and tells the kernel's observer. The chapter's listing, as a test.

use ikigai_core::{SpaceKind, Time};
use live_space::swap::{titles, SwapHost, CAMEL_TITLE, NOW, TITLE};

#[test]
fn a_swap_replaces_the_doors_and_recomputes_what_read_through_them() {
    let host = SwapHost::start("titles", titles("resource oriented computing"));
    assert_eq!(host.read(TITLE).unwrap(), "resource oriented computing");
    assert_eq!(host.read(CAMEL_TITLE).unwrap(), "resourceOrientedComputing");
    assert!(host.is_cached(CAMEL_TITLE));

    host.space
        .swap(&host.kernel, titles("a space swapped while it runs"));

    // The composite in the fixed layer read through the old doors: it is recomputed.
    assert!(!host.is_cached(CAMEL_TITLE));
    assert_eq!(host.read(TITLE).unwrap(), "a space swapped while it runs");
    assert_eq!(host.read(CAMEL_TITLE).unwrap(), "aSpaceSwappedWhileItRuns");

    let status = host.space.status();
    assert_eq!(status.space.as_str(), "urn:iki:space:swappable:titles");
    assert_eq!(status.swaps, 1);
    assert_eq!(status.swapped_at, Some(Time::from_millis(NOW)));
    assert_eq!(*host.heard.lock().unwrap(), vec![status]);
}

#[test]
fn the_topology_names_the_swappable_space_and_the_arrangement_in_force() {
    use ikigai_core::Space;
    let host = SwapHost::start("titles", titles("resource oriented computing"));
    let topology = host.space.topology();
    assert!(matches!(topology.kind, SpaceKind::Swappable));
    assert_eq!(topology.children.len(), 1);
    let turtle = host.read("urn:kernel:topology").unwrap();
    assert!(
        turtle.contains("<urn:iki:space:swappable:titles> a ik:SwappableSpace"),
        "{turtle}"
    );
}
