// pxl-spec/asset/color.spec.rs
//
// GENERATED from spec/spec/asset/color.json5 (pxl-tool spec/asset.rs)
//
// What every ground cube and every placed color looks like: the color its face
// has on average, and the material that varies it (material.json5).

use super::Look;
use super::cube::{Ground, Object, Sentinel};
use super::material::Material;

/// `sentinel`'s look for a value.
pub const fn sentinel(t: u16) -> Option<Look> {
    match Sentinel::of(t) {
        // Bedrock, where the world holds no more: a dark gray, so it reads as the world's end against the night's black and the day's haze past it alike, rather than as whatever drew last.
        Some(Sentinel::Unknown) => Some(Look::new(5658198, Material::Rock)),
        _ => None,
    }
}

/// `ground`'s look for a value.
pub const fn ground(t: u8) -> Option<Look> {
    match Ground::of(t) {
        Some(Ground::Land) => Some(Look::new(9142633, Material::Soil)),
        Some(Ground::BareGround) => Some(Look::new(9076851, Material::Rock)),
        Some(Ground::Sand) => Some(Look::new(12757112, Material::Sand)),
        Some(Ground::Beach) => Some(Look::new(13481866, Material::Sand)),
        Some(Ground::Heath) => Some(Look::new(8157000, Material::Undergrowth)),
        Some(Ground::Scrub) => Some(Look::new(6582333, Material::Undergrowth)),
        Some(Ground::Grass) => Some(Look::new(6257210, Material::Grass)),
        Some(Ground::Park) => Some(Look::new(5798456, Material::Grass)),
        Some(Ground::Leisure) => Some(Look::new(6718532, Material::Grass)),
        Some(Ground::Pitch) => Some(Look::new(5012796, Material::Grass)),
        Some(Ground::Forest) => Some(Look::new(4281388, Material::Undergrowth)),
        Some(Ground::Orchard) => Some(Look::new(5993270, Material::Grass)),
        Some(Ground::Allotments) => Some(Look::new(7167811, Material::Soil)),
        Some(Ground::Farmland) => Some(Look::new(8679502, Material::Soil)),
        Some(Ground::Farmyard) => Some(Look::new(9206364, Material::Soil)),
        Some(Ground::Campsite) => Some(Look::new(6914111, Material::Grass)),
        Some(Ground::Cemetery) => Some(Look::new(5926978, Material::Grass)),
        Some(Ground::Residential) => Some(Look::new(9407104, Material::Paving)),
        Some(Ground::Garages) => Some(Look::new(7631210, Material::OldAsphalt)),
        Some(Ground::Retail) => Some(Look::new(10130055, Material::Paving)),
        Some(Ground::Commercial) => Some(Look::new(9670280, Material::Paving)),
        Some(Ground::Industrial) => Some(Look::new(9144707, Material::Concrete)),
        Some(Ground::Power) => Some(Look::new(8552313, Material::Gravel)),
        Some(Ground::Landfill) => Some(Look::new(7826261, Material::Soil)),
        Some(Ground::Quarry) => Some(Look::new(9734522, Material::Gravel)),
        Some(Ground::SocietalAmenities) => Some(Look::new(10195585, Material::Paving)),
        Some(Ground::PlaceOfWorship) => Some(Look::new(9999242, Material::Paving)),
        Some(Ground::TransportationArea) => Some(Look::new(10131602, Material::Concrete)),
        Some(Ground::Parking) => Some(Look::new(6052697, Material::OldAsphalt)),
        Some(Ground::Apron) => Some(Look::new(10263447, Material::Concrete)),
        Some(Ground::Glacier) => Some(Look::new(15003122, Material::Snow)),
        Some(Ground::Water) => Some(Look::new(2049104, Material::Water)),
        Some(Ground::Dam) => Some(Look::new(9407879, Material::Concrete)),
        Some(Ground::Breakwater) => Some(Look::new(7828847, Material::Rock)),
        Some(Ground::Building) => Some(Look::new(11117464, Material::PlasterFacade)),
        Some(Ground::BuildingMajor) => Some(Look::new(9011056, Material::ConcreteFacade)),
        Some(Ground::Footway) => Some(Look::new(9275260, Material::Paving)),
        Some(Ground::Cycleway) => Some(Look::new(7097666, Material::Asphalt)),
        Some(Ground::Bridleway) => Some(Look::new(8153676, Material::Soil)),
        Some(Ground::Track) => Some(Look::new(8021319, Material::Soil)),
        Some(Ground::Pedestrian) => Some(Look::new(10656655, Material::Paving)),
        Some(Ground::LivingStreet) => Some(Look::new(8881019, Material::Paving)),
        Some(Ground::ResidentialRoad) => Some(Look::new(5592143, Material::OldAsphalt)),
        Some(Ground::Road) => Some(Look::new(5789523, Material::OldAsphalt)),
        Some(Ground::Secondary) => Some(Look::new(4868682, Material::Asphalt)),
        Some(Ground::Primary) => Some(Look::new(5526351, Material::Asphalt)),
        Some(Ground::Trunk) => Some(Look::new(5131594, Material::Asphalt)),
        Some(Ground::Motorway) => Some(Look::new(3816253, Material::Asphalt)),
        Some(Ground::Platform) => Some(Look::new(10197136, Material::Concrete)),
        Some(Ground::Tram) => Some(Look::new(8223350, Material::Steel)),
        Some(Ground::LightRail) => Some(Look::new(7301473, Material::Gravel)),
        Some(Ground::Subway) => Some(Look::new(7301473, Material::Gravel)),
        Some(Ground::Monorail) => Some(Look::new(9078915, Material::Concrete)),
        Some(Ground::Rail) => Some(Look::new(6972251, Material::Gravel)),
        Some(Ground::Aeroway) => Some(Look::new(5132113, Material::Asphalt)),
        Some(Ground::Soil) => Some(Look::new(7033144, Material::Soil)),
        Some(Ground::Sandstone) => Some(Look::new(11572328, Material::Rock)),
        Some(Ground::Stone) => Some(Look::new(7236454, Material::Rock)),
        Some(Ground::Apartment) => Some(Look::new(11907753, Material::ApartmentFacade)),
        Some(Ground::BrickBuilding) => Some(Look::new(8343875, Material::BrickFacade)),
        Some(Ground::TanBrickBuilding) => Some(Look::new(10059105, Material::BrickFacade)),
        Some(Ground::ConcreteBuilding) => Some(Look::new(8092278, Material::ConcreteFacade)),
        Some(Ground::GlassBuilding) => Some(Look::new(4606798, Material::GlassFacade)),
        Some(Ground::MetalBuilding) => Some(Look::new(9147030, Material::MetalFacade)),
        // A sentinel a baked cell can hold.
        None => sentinel(t as u16),
    }
}

/// `object`'s look for a value.
pub const fn object(t: u16) -> Option<Look> {
    match Object::of(t) {
        Some(Object::White) => Some(Look::new(16250871, Material::Plaster)),
        Some(Object::Grey) => Some(Look::new(9276813, Material::Plaster)),
        Some(Object::DarkGrey) => Some(Look::new(4144959, Material::Plaster)),
        Some(Object::Black) => Some(Look::new(1644825, Material::Plaster)),
        Some(Object::Red) => Some(Look::new(11539219, Material::Plaster)),
        Some(Object::Pink) => Some(Look::new(16746375, Material::Plaster)),
        Some(Object::Brown) => Some(Look::new(5712640, Material::Plaster)),
        Some(Object::Orange) => Some(Look::new(13913620, Material::Plaster)),
        Some(Object::Yellow) => Some(Look::new(16770577, Material::Plaster)),
        Some(Object::Green) => Some(Look::new(6347806, Material::Plaster)),
        Some(Object::DarkGreen) => Some(Look::new(2123520, Material::Plaster)),
        Some(Object::Cyan) => Some(Look::new(35988, Material::Plaster)),
        Some(Object::Blue) => Some(Look::new(18321, Material::Plaster)),
        Some(Object::Violet) => Some(Look::new(5702559, Material::Plaster)),
        Some(Object::Magenta) => Some(Look::new(13173613, Material::Plaster)),
        _ => None,
    }
}
