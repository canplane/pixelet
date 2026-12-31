// pxl-spec/asset/cube.spec.rs
//
// GENERATED from spec/spec/asset/cube.json5 (xpute-gen data.rs)

/// What a cell shows when nothing painted it: a cell with nothing on it is
/// still land.
pub const BASE: Ground = Ground::Land;

/// The value space's own: what no ground cube or placed color is (pxl-spec value.rs).
#[derive(Clone, Copy, Debug)]
pub struct SentinelRecord {
    pub name: &'static str,
}

pub const SENTINEL: [SentinelRecord; 3] = [
    SentinelRecord { name: "void" },
    SentinelRecord { name: "unknown" },
    SentinelRecord { name: "air" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Sentinel {
    /// Nothing is painted: the ground before a bake writes it, and an object cell no leaf holds.
    Void = 0,
    /// Bedrock, where the world holds no more: the floor under the ground and the wall just inside the service area (`pxl-content strata.rs`). A cell past the area or the coverage, which no source here describes, reads as it. It is solid and drawn as rock. Nothing is placed on it or taken from it.
    Unknown = 255,
    /// Explicit air: the leaf stays and erases the layers under it.
    Air = 256,
}

impl Sentinel {
    /// Every member, in its source's own order.
    pub const ALL: [Sentinel; 3] = [Sentinel::Void, Sentinel::Unknown, Sentinel::Air];

    /// The member `val` is, or none for a number no member has.
    pub const fn of(val: u16) -> Option<Sentinel> {
        match val {
            0 => Some(Sentinel::Void),
            255 => Some(Sentinel::Unknown),
            256 => Some(Sentinel::Air),
            _ => None,
        }
    }

    /// The member's name, as its source spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Sentinel::Void => "void",
            Sentinel::Unknown => "unknown",
            Sentinel::Air => "air",
        }
    }
}

/// The ground: one byte a cell, its asset id, a ground cube numbered in
/// the order OpenStreetMap Carto paints.
/// `transport` marks a way: decor faces along it and no pier stands on it.
/// `section` says what a cube is, whichever one of them: a fold votes by it
/// first (pxl-spec `value::own`), and the drawer lists by it.
/// Whatever the cube, a cell's top is the height sampled from the
/// elevation; no cube raises or lowers it. The byte's values are these: 1 to 63
/// are the kinds Carto tells apart, in its paint order; from 64 on are pixelet's own,
/// the underground, of which Carto paints nothing, and the buildings by
/// their walls, which Carto does not tell apart; 0 and 255 are the sentinels.
#[derive(Clone, Copy, Debug)]
pub struct GroundRecord {
    pub name: &'static str,
    pub label: &'static str,
    pub section: &'static str,
    pub transport: bool,
}

pub const GROUND: [GroundRecord; 64] = [
    GroundRecord {
        name: "land",
        label: "Land",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "bare_ground",
        label: "Bare Ground",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "sand",
        label: "Sand",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "beach",
        label: "Beach",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "heath",
        label: "Heath",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "scrub",
        label: "Scrub",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "grass",
        label: "Grass",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "park",
        label: "Park",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "leisure",
        label: "Leisure",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "pitch",
        label: "Pitch",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "forest",
        label: "Forest",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "orchard",
        label: "Orchard",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "allotments",
        label: "Allotments",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "farmland",
        label: "Farmland",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "farmyard",
        label: "Farmyard",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "campsite",
        label: "Campsite",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "cemetery",
        label: "Cemetery",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "residential",
        label: "Residential",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "garages",
        label: "Garages",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "retail",
        label: "Retail",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "commercial",
        label: "Commercial",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "industrial",
        label: "Industrial",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "power",
        label: "Power",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "landfill",
        label: "Landfill",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "quarry",
        label: "Quarry",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "societal_amenities",
        label: "Societal Amenities",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "place_of_worship",
        label: "Place of Worship",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "transportation_area",
        label: "Transportation Area",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "parking",
        label: "Parking",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "apron",
        label: "Apron",
        section: "landcover",
        transport: false,
    },
    GroundRecord {
        name: "glacier",
        label: "Glacier",
        section: "water",
        transport: false,
    },
    GroundRecord {
        name: "water",
        label: "Water",
        section: "water",
        transport: false,
    },
    GroundRecord {
        name: "dam",
        label: "Dam",
        section: "water_features",
        transport: false,
    },
    GroundRecord {
        name: "breakwater",
        label: "Breakwater",
        section: "water_features",
        transport: false,
    },
    GroundRecord {
        name: "building",
        label: "Building",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "building_major",
        label: "Major Building",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "footway",
        label: "Footway",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "cycleway",
        label: "Cycleway",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "bridleway",
        label: "Bridleway",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "track",
        label: "Track",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "pedestrian",
        label: "Pedestrian Street",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "living_street",
        label: "Living Street",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "residential_road",
        label: "Residential Road",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "road",
        label: "Road",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "secondary",
        label: "Secondary Road",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "primary",
        label: "Primary Road",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "trunk",
        label: "Trunk Road",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "motorway",
        label: "Motorway",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "platform",
        label: "Platform",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "tram",
        label: "Tram",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "light_rail",
        label: "Light Rail",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "subway",
        label: "Subway",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "monorail",
        label: "Monorail",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "rail",
        label: "Railway",
        section: "roads",
        transport: true,
    },
    GroundRecord {
        name: "aeroway",
        label: "Runway",
        section: "aeroways",
        transport: true,
    },
    GroundRecord {
        name: "soil",
        label: "Dirt",
        section: "underground",
        transport: false,
    },
    GroundRecord {
        name: "sandstone",
        label: "Sandstone",
        section: "underground",
        transport: false,
    },
    GroundRecord {
        name: "stone",
        label: "Stone",
        section: "underground",
        transport: false,
    },
    GroundRecord {
        name: "apartment",
        label: "Apartment",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "brick_building",
        label: "Brick Building",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "tan_brick_building",
        label: "Tan Brick Building",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "concrete_building",
        label: "Concrete Building",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "glass_building",
        label: "Glass Building",
        section: "buildings",
        transport: false,
    },
    GroundRecord {
        name: "metal_building",
        label: "Metal Building",
        section: "buildings",
        transport: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Ground {
    /// Land no feature covers, and what Carto draws no fill for.
    Land = 1,
    /// Bare rock, scree and shingle.
    BareGround = 2,
    /// Sand.
    Sand = 3,
    /// Beach and shoal.
    Beach = 4,
    /// Heath and bog.
    Heath = 5,
    /// Scrub and mangrove.
    Scrub = 6,
    /// Grass, meadow, garden, village green, marsh and wet meadow.
    Grass = 7,
    /// A park.
    Park = 8,
    /// A playground, recreation ground, stadium or sports center.
    Leisure = 9,
    /// A pitch or a track.
    Pitch = 10,
    /// Forest, wood and swamp.
    Forest = 11,
    /// An orchard, vineyard or plant nursery.
    Orchard = 12,
    /// Allotments.
    Allotments = 13,
    /// Farmland and greenhouses.
    Farmland = 14,
    /// A farmyard.
    Farmyard = 15,
    /// A campsite or golf course.
    Campsite = 16,
    /// A cemetery or grave yard.
    Cemetery = 17,
    /// Residential land.
    Residential = 18,
    /// Garages.
    Garages = 19,
    /// Retail land.
    Retail = 20,
    /// Commercial land.
    Commercial = 21,
    /// Industrial land, railway land and works.
    Industrial = 22,
    /// A power plant or substation.
    Power = 23,
    /// Landfill.
    Landfill = 24,
    /// A quarry.
    Quarry = 25,
    /// A school, college, university, hospital or clinic.
    SocietalAmenities = 26,
    /// A religious site.
    PlaceOfWorship = 27,
    /// An aerodrome, bus station or ferry terminal.
    TransportationArea = 28,
    /// Parking.
    Parking = 29,
    /// An apron.
    Apron = 30,
    /// A glacier, which Carto draws with the water areas.
    Glacier = 31,
    /// Sea, lake, river, canal and any other water.
    Water = 32,
    /// A dam.
    Dam = 33,
    /// A breakwater, groyne or weir.
    Breakwater = 34,
    /// A building of a painted wall.
    Building = 35,
    /// A place of worship, a terminal or a station.
    BuildingMajor = 36,
    /// Footways, steps and paths.
    Footway = 37,
    /// A cycleway.
    Cycleway = 38,
    /// A bridleway.
    Bridleway = 39,
    /// A track, an agricultural or forest way,.
    Track = 40,
    /// A pedestrian street.
    Pedestrian = 41,
    /// A living street.
    LivingStreet = 42,
    /// A tertiary, residential, unclassified or service road.
    ResidentialRoad = 43,
    /// A road of no known class.
    Road = 44,
    /// A secondary road.
    Secondary = 45,
    /// A primary road.
    Primary = 46,
    /// A trunk road.
    Trunk = 47,
    /// A motorway.
    Motorway = 48,
    /// A platform.
    Platform = 49,
    /// A tram.
    Tram = 50,
    /// Light rail, narrow gauge and funicular.
    LightRail = 51,
    /// A subway.
    Subway = 52,
    /// A monorail.
    Monorail = 53,
    /// A railway.
    Rail = 54,
    /// A runway, taxiway or helipad.
    Aeroway = 55,
    /// What lies under a face: Minecraft Beta's filler, dirt. Carto paints nothing under the ground, and no bake writes it.
    Soil = 64,
    /// What lies under sand's filler: Minecraft Beta's sandstone.
    Sandstone = 65,
    /// What lies under the filler: Minecraft Beta's stone.
    Stone = 66,
    /// An apartment house: a painted wall, its windows wide and near one another.
    Apartment = 67,
    /// A building of red brick.
    BrickBuilding = 68,
    /// A building of tan brick.
    TanBrickBuilding = 69,
    /// A building of bare concrete, its windows wide.
    ConcreteBuilding = 70,
    /// A building walled in glass.
    GlassBuilding = 71,
    /// A works, a warehouse or a shed: metal panels, a band of windows high on each story.
    MetalBuilding = 72,
}

impl Ground {
    /// Every member, in its source's own order.
    pub const ALL: [Ground; 64] = [
        Ground::Land,
        Ground::BareGround,
        Ground::Sand,
        Ground::Beach,
        Ground::Heath,
        Ground::Scrub,
        Ground::Grass,
        Ground::Park,
        Ground::Leisure,
        Ground::Pitch,
        Ground::Forest,
        Ground::Orchard,
        Ground::Allotments,
        Ground::Farmland,
        Ground::Farmyard,
        Ground::Campsite,
        Ground::Cemetery,
        Ground::Residential,
        Ground::Garages,
        Ground::Retail,
        Ground::Commercial,
        Ground::Industrial,
        Ground::Power,
        Ground::Landfill,
        Ground::Quarry,
        Ground::SocietalAmenities,
        Ground::PlaceOfWorship,
        Ground::TransportationArea,
        Ground::Parking,
        Ground::Apron,
        Ground::Glacier,
        Ground::Water,
        Ground::Dam,
        Ground::Breakwater,
        Ground::Building,
        Ground::BuildingMajor,
        Ground::Footway,
        Ground::Cycleway,
        Ground::Bridleway,
        Ground::Track,
        Ground::Pedestrian,
        Ground::LivingStreet,
        Ground::ResidentialRoad,
        Ground::Road,
        Ground::Secondary,
        Ground::Primary,
        Ground::Trunk,
        Ground::Motorway,
        Ground::Platform,
        Ground::Tram,
        Ground::LightRail,
        Ground::Subway,
        Ground::Monorail,
        Ground::Rail,
        Ground::Aeroway,
        Ground::Soil,
        Ground::Sandstone,
        Ground::Stone,
        Ground::Apartment,
        Ground::BrickBuilding,
        Ground::TanBrickBuilding,
        Ground::ConcreteBuilding,
        Ground::GlassBuilding,
        Ground::MetalBuilding,
    ];

    /// The member `val` is, or none for a number no member has.
    pub const fn of(val: u8) -> Option<Ground> {
        match val {
            1 => Some(Ground::Land),
            2 => Some(Ground::BareGround),
            3 => Some(Ground::Sand),
            4 => Some(Ground::Beach),
            5 => Some(Ground::Heath),
            6 => Some(Ground::Scrub),
            7 => Some(Ground::Grass),
            8 => Some(Ground::Park),
            9 => Some(Ground::Leisure),
            10 => Some(Ground::Pitch),
            11 => Some(Ground::Forest),
            12 => Some(Ground::Orchard),
            13 => Some(Ground::Allotments),
            14 => Some(Ground::Farmland),
            15 => Some(Ground::Farmyard),
            16 => Some(Ground::Campsite),
            17 => Some(Ground::Cemetery),
            18 => Some(Ground::Residential),
            19 => Some(Ground::Garages),
            20 => Some(Ground::Retail),
            21 => Some(Ground::Commercial),
            22 => Some(Ground::Industrial),
            23 => Some(Ground::Power),
            24 => Some(Ground::Landfill),
            25 => Some(Ground::Quarry),
            26 => Some(Ground::SocietalAmenities),
            27 => Some(Ground::PlaceOfWorship),
            28 => Some(Ground::TransportationArea),
            29 => Some(Ground::Parking),
            30 => Some(Ground::Apron),
            31 => Some(Ground::Glacier),
            32 => Some(Ground::Water),
            33 => Some(Ground::Dam),
            34 => Some(Ground::Breakwater),
            35 => Some(Ground::Building),
            36 => Some(Ground::BuildingMajor),
            37 => Some(Ground::Footway),
            38 => Some(Ground::Cycleway),
            39 => Some(Ground::Bridleway),
            40 => Some(Ground::Track),
            41 => Some(Ground::Pedestrian),
            42 => Some(Ground::LivingStreet),
            43 => Some(Ground::ResidentialRoad),
            44 => Some(Ground::Road),
            45 => Some(Ground::Secondary),
            46 => Some(Ground::Primary),
            47 => Some(Ground::Trunk),
            48 => Some(Ground::Motorway),
            49 => Some(Ground::Platform),
            50 => Some(Ground::Tram),
            51 => Some(Ground::LightRail),
            52 => Some(Ground::Subway),
            53 => Some(Ground::Monorail),
            54 => Some(Ground::Rail),
            55 => Some(Ground::Aeroway),
            64 => Some(Ground::Soil),
            65 => Some(Ground::Sandstone),
            66 => Some(Ground::Stone),
            67 => Some(Ground::Apartment),
            68 => Some(Ground::BrickBuilding),
            69 => Some(Ground::TanBrickBuilding),
            70 => Some(Ground::ConcreteBuilding),
            71 => Some(Ground::GlassBuilding),
            72 => Some(Ground::MetalBuilding),
            _ => None,
        }
    }

    /// The member's name, as its source spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Ground::Land => "land",
            Ground::BareGround => "bare_ground",
            Ground::Sand => "sand",
            Ground::Beach => "beach",
            Ground::Heath => "heath",
            Ground::Scrub => "scrub",
            Ground::Grass => "grass",
            Ground::Park => "park",
            Ground::Leisure => "leisure",
            Ground::Pitch => "pitch",
            Ground::Forest => "forest",
            Ground::Orchard => "orchard",
            Ground::Allotments => "allotments",
            Ground::Farmland => "farmland",
            Ground::Farmyard => "farmyard",
            Ground::Campsite => "campsite",
            Ground::Cemetery => "cemetery",
            Ground::Residential => "residential",
            Ground::Garages => "garages",
            Ground::Retail => "retail",
            Ground::Commercial => "commercial",
            Ground::Industrial => "industrial",
            Ground::Power => "power",
            Ground::Landfill => "landfill",
            Ground::Quarry => "quarry",
            Ground::SocietalAmenities => "societal_amenities",
            Ground::PlaceOfWorship => "place_of_worship",
            Ground::TransportationArea => "transportation_area",
            Ground::Parking => "parking",
            Ground::Apron => "apron",
            Ground::Glacier => "glacier",
            Ground::Water => "water",
            Ground::Dam => "dam",
            Ground::Breakwater => "breakwater",
            Ground::Building => "building",
            Ground::BuildingMajor => "building_major",
            Ground::Footway => "footway",
            Ground::Cycleway => "cycleway",
            Ground::Bridleway => "bridleway",
            Ground::Track => "track",
            Ground::Pedestrian => "pedestrian",
            Ground::LivingStreet => "living_street",
            Ground::ResidentialRoad => "residential_road",
            Ground::Road => "road",
            Ground::Secondary => "secondary",
            Ground::Primary => "primary",
            Ground::Trunk => "trunk",
            Ground::Motorway => "motorway",
            Ground::Platform => "platform",
            Ground::Tram => "tram",
            Ground::LightRail => "light_rail",
            Ground::Subway => "subway",
            Ground::Monorail => "monorail",
            Ground::Rail => "rail",
            Ground::Aeroway => "aeroway",
            Ground::Soil => "soil",
            Ground::Sandstone => "sandstone",
            Ground::Stone => "stone",
            Ground::Apartment => "apartment",
            Ground::BrickBuilding => "brick_building",
            Ground::TanBrickBuilding => "tan_brick_building",
            Ground::ConcreteBuilding => "concrete_building",
            Ground::GlassBuilding => "glass_building",
            Ground::MetalBuilding => "metal_building",
        }
    }
}

/// What only an object can be: past a byte, so no ground cell holds it. An
/// object's value is a u16 whose byte range is the ground's.
#[derive(Clone, Copy, Debug)]
pub struct ObjectRecord {
    pub name: &'static str,
    pub label: &'static str,
    pub section: &'static str,
}

pub const OBJECT: [ObjectRecord; 15] = [
    ObjectRecord {
        name: "white",
        label: "White",
        section: "colors",
    },
    ObjectRecord {
        name: "grey",
        label: "Gray",
        section: "colors",
    },
    ObjectRecord {
        name: "dark_grey",
        label: "Dark Gray",
        section: "colors",
    },
    ObjectRecord {
        name: "black",
        label: "Black",
        section: "colors",
    },
    ObjectRecord {
        name: "red",
        label: "Red",
        section: "colors",
    },
    ObjectRecord {
        name: "orange",
        label: "Orange",
        section: "colors",
    },
    ObjectRecord {
        name: "brown",
        label: "Brown",
        section: "colors",
    },
    ObjectRecord {
        name: "yellow",
        label: "Yellow",
        section: "colors",
    },
    ObjectRecord {
        name: "green",
        label: "Green",
        section: "colors",
    },
    ObjectRecord {
        name: "dark_green",
        label: "Dark Green",
        section: "colors",
    },
    ObjectRecord {
        name: "cyan",
        label: "Cyan",
        section: "colors",
    },
    ObjectRecord {
        name: "blue",
        label: "Blue",
        section: "colors",
    },
    ObjectRecord {
        name: "violet",
        label: "Violet",
        section: "colors",
    },
    ObjectRecord {
        name: "magenta",
        label: "Magenta",
        section: "colors",
    },
    ObjectRecord {
        name: "pink",
        label: "Pink",
        section: "colors",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Object {
    White = 257,
    Grey = 258,
    DarkGrey = 259,
    Black = 260,
    Red = 261,
    Orange = 262,
    Brown = 263,
    Yellow = 264,
    Green = 265,
    DarkGreen = 266,
    Cyan = 267,
    Blue = 268,
    Violet = 269,
    Magenta = 270,
    Pink = 271,
}

impl Object {
    /// Every member, in its source's own order.
    pub const ALL: [Object; 15] = [
        Object::White,
        Object::Grey,
        Object::DarkGrey,
        Object::Black,
        Object::Red,
        Object::Orange,
        Object::Brown,
        Object::Yellow,
        Object::Green,
        Object::DarkGreen,
        Object::Cyan,
        Object::Blue,
        Object::Violet,
        Object::Magenta,
        Object::Pink,
    ];

    /// The member `val` is, or none for a number no member has.
    pub const fn of(val: u16) -> Option<Object> {
        match val {
            257 => Some(Object::White),
            258 => Some(Object::Grey),
            259 => Some(Object::DarkGrey),
            260 => Some(Object::Black),
            261 => Some(Object::Red),
            262 => Some(Object::Orange),
            263 => Some(Object::Brown),
            264 => Some(Object::Yellow),
            265 => Some(Object::Green),
            266 => Some(Object::DarkGreen),
            267 => Some(Object::Cyan),
            268 => Some(Object::Blue),
            269 => Some(Object::Violet),
            270 => Some(Object::Magenta),
            271 => Some(Object::Pink),
            _ => None,
        }
    }

    /// The member's name, as its source spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Object::White => "white",
            Object::Grey => "grey",
            Object::DarkGrey => "dark_grey",
            Object::Black => "black",
            Object::Red => "red",
            Object::Orange => "orange",
            Object::Brown => "brown",
            Object::Yellow => "yellow",
            Object::Green => "green",
            Object::DarkGreen => "dark_green",
            Object::Cyan => "cyan",
            Object::Blue => "blue",
            Object::Violet => "violet",
            Object::Magenta => "magenta",
            Object::Pink => "pink",
        }
    }
}
