// pxl-geo-bake/terrain/pipeline/overture/policy.test.rs

use super::*;

/// A building's use names its walls, with its height where it is a residence; one of no known use
/// takes a tower's, a hall's or a house's by its height and its size.
#[test]
fn walls_by_use_then_size() {
    assert_eq!(walls("apartments", 9.0, 200.0), [Ground::Apartment]);
    assert_eq!(walls("warehouse", 40.0, 200.0), [Ground::MetalBuilding]);
    assert_eq!(walls("religious", 40.0, 5000.0), [Ground::BuildingMajor]);
    assert_eq!(walls("residential", TALL_M, 2000.0), [Ground::Apartment]);
    assert!(!walls("school", 12.0, 2000.0).contains(&Ground::MetalBuilding));
    let [low, tall, wide] =
        [(9.0, 200.0), (TALL_M, 200.0), (9.0, LARGE_M2)].map(|(h, a)| walls("", h, a));
    assert!(tall.contains(&Ground::Apartment) && !low.contains(&Ground::Apartment));
    assert!(low.contains(&Ground::BrickBuilding) && !wide.contains(&Ground::BrickBuilding));
}
