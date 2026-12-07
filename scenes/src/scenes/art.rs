use super::*;

pub const ART_BASE_WIDTH: f64 = 100.0;
pub static ART_SHOULDER_FROM_GROUND: LazyLock<V> = LazyLock::new(|| m::v(2.0, -74.0));
pub const ART_UPPER_LENGTH: f64 = 54.0;
pub const ART_FORE_LENGTH: f64 = 60.0;
pub const ART_GRIP_LENGTH: f64 = 24.0;
pub static ART_CARGO_FROM_HITCH: LazyLock<V> = LazyLock::new(|| m::v(-46.0, -40.0));
pub const ART_TURN_FRAMES: i32 = 9;
pub static ART_HULL_TUBE: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#4A5774", 0.0), ("#6E7D9C", 0.14), ("#46536E", 0.3), ("#2C3549", 0.68), ("#1A2030", 1.0)]));
pub static ART_HULL_FIN: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#3C4862", 0.0), ("#2E3850", 0.5), ("#222A3C", 1.0)]));
pub static ART_HULL_FIN_LOW: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#2A3346", 0.0), ("#222A3C", 0.5), ("#181E2C", 1.0)]));
pub static ART_NOSE_STEEL: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#D6D5D0", 0.0), ("#A9A8A3", 0.3), ("#77766F", 0.7), ("#4C4B47", 1.0)]));
pub static ART_VENT: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#05070B", 0.0), ("#121722", 1.0)]));
pub static ART_HULL_SEAM: LazyLock<Pen> = LazyLock::new(|| Art::p("#141A26", 0.35));
pub static ART_HULL_GLINT: LazyLock<Pen> = LazyLock::new(|| Art::p("#8794B0", 0.25));
pub static ART_FIN_GLINT: LazyLock<Pen> = LazyLock::new(|| Art::p("#6E7B98", 0.3));
pub static ART_IRON: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#5B626C", 0.0), ("#434951", 0.22), ("#30353C", 0.6), ("#1D2126", 1.0)]));
pub static ART_IRON_DARK: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#3E444C", 0.0), ("#2A2E34", 0.5), ("#16181C", 1.0)]));
pub static ART_COLUMN: LazyLock<Brush> = LazyLock::new(|| Art::h(&[("#15181C", 0.0), ("#3F454E", 0.18), ("#59606A", 0.3), ("#3A4048", 0.5), ("#24282E", 0.82), ("#121418", 1.0)]));
pub static ART_TUBE: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#2A2F36", 0.0), ("#646C77", 0.22), ("#3A4048", 0.45), ("#22262C", 0.8), ("#121418", 1.0)]));
pub static ART_CHROME: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#F2F4F7", 0.0), ("#B9BFC7", 0.3), ("#7E858E", 0.65), ("#C3C8CF", 0.85), ("#646A72", 1.0)]));
pub static ART_STEEL_DISC: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#B7BDC5", 0.0), ("#8C939C", 0.55), ("#4E545C", 0.9), ("#2C3036", 1.0)]));
pub static ART_BRASS: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#FFE27A", 0.0), ("#F0C02A", 0.35), ("#C8960F", 0.8), ("#8E6A08", 1.0)]));
pub static ART_RUBBER: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#2A2C30", 0.0), ("#141518", 0.5), ("#08090A", 1.0)]));
pub static ART_HUB_YELLOW: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#FFE680", 0.0), ("#E8B81C", 0.6), ("#9C7608", 1.0)]));
pub static ART_AMBER_LAMP: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#FFF4D0", 0.0), ("#FFB240", 0.45), ("#C86A10", 1.0)]));
pub static ART_AMBER_GLOW: LazyLock<Brush> = LazyLock::new(|| Art::glow("#80FFA640"));
pub static ART_EDGE: LazyLock<Pen> = LazyLock::new(|| Art::p("#0B0D10", 0.45));
pub static ART_GLINT: LazyLock<Pen> = LazyLock::new(|| Art::p("#858D98", 0.35));
pub static ART_RIVET: LazyLock<Pen> = LazyLock::new(|| Art::p("#6E7680", 0.9));
pub static ART_CABLE_PEN: LazyLock<Pen> = LazyLock::new(|| Art::p("#0A0B0D", 1.3));
pub static ART_CABLE_GLINT: LazyLock<Pen> = LazyLock::new(|| Art::p("#3A3E44", 0.4));
pub static ART_RIVET_FILL: LazyLock<Brush> = LazyLock::new(|| Art::s("#7A828C"));
pub static ART_SHADOW: LazyLock<Brush> = LazyLock::new(|| Art::glow("#66000000"));
pub static ART_TAIL_CONE: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -50,-2.6 L -44,-3.6 L -44,3.6 L -50,2.6 Z"));
pub static ART_BODY: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -44,-3.6 L 38,-3.6 L 38,3.6 L -44,3.6 Z"));
pub static ART_NOSE_SHAPE: LazyLock<Geometry> = LazyLock::new(|| Art::g("M 37.8,-3.6 C 43,-3.5 48,-2.4 51.5,0 C 48,2.4 43,3.5 37.8,3.6 Z"));
pub static ART_TAIL_FIN_TOP: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -45,-3.4 L -49.5,-13.2 L -38.5,-13.2 L -27.5,-3.4 Z"));
pub static ART_TAIL_FIN_BOTTOM: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -45,3.4 L -49.5,13.2 L -38.5,13.2 L -27.5,3.4 Z"));
pub static ART_STRAKE_TOP: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -34,-3.5 L -31,-5 L -19,-5 L -16,-3.5 Z"));
pub static ART_CANARD_TOP: LazyLock<Geometry> = LazyLock::new(|| Art::g("M 14,-3.4 L 17,-8.6 L 25,-8.6 L 31,-3.4 Z"));
pub static ART_CANARD_BOTTOM: LazyLock<Geometry> = LazyLock::new(|| Art::g("M 14,3.4 L 17,8.6 L 25,8.6 L 31,3.4 Z"));
pub static ART_TAIL_PANEL: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -44,-2.6 L -38,-3.6 M -44,2.6 L -38,3.6 M -38,-3.6 L -38,-2.2 L -24,-2.2 M -38,3.6 L -38,2.2 L -21,2.2 L -18,3.6"));
pub static ART_DART_BODY: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#C9CDD3", 0.0), ("#9AA0A8", 0.3), ("#5E646C", 0.75), ("#3A3E44", 1.0)]));
pub static ART_DART_TIP: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#E8E4DA", 0.0), ("#A8A398", 0.45), ("#5C584F", 1.0)]));
pub static ART_DART_BAND: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#FFB060", 0.0), ("#E8702A", 0.5), ("#9A4210", 1.0)]));
pub static ART_DART_FIN: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#7A8088", 0.0), ("#4A4F56", 1.0)]));
pub static ART_DART_HULL: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -7,-1.5 L 5,-1.5 L 5,1.5 L -7,1.5 Z"));
pub static ART_DART_NOSE: LazyLock<Geometry> = LazyLock::new(|| Art::g("M 5,-1.5 C 7.5,-1.4 9.4,-0.8 10,0 C 9.4,0.8 7.5,1.4 5,1.5 Z"));
pub static ART_DART_FINS: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -9.6,-4.2 L -7.6,-4.2 L -4.4,-1.4 L -8.6,-1.4 Z M -9.6,4.2 L -7.6,4.2 L -4.4,1.4 L -8.6,1.4 Z"));
pub static ART_DART_EDGE: LazyLock<Pen> = LazyLock::new(|| Art::p("#22262C", 0.18));
pub static ART_PLUME_GLOW: LazyLock<Brush> = LazyLock::new(|| Art::glow("#70FF9A3C"));
pub static ART_PLUME: LazyLock<Brush> = LazyLock::new(|| Art::glow2("#F0FFD27A", "#90FF8A2A"));
pub static ART_CORE: LazyLock<Brush> = LazyLock::new(|| Art::glow2("#FFFFFFFF", "#E0BFE4FF"));
pub static ART_NUKE_HULL: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#F4F5F6", 0.0), ("#D9DCE0", 0.25), ("#A9AEB5", 0.7), ("#7C828A", 1.0)]));
pub static ART_NUKE_NOSE: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#3A3E44", 0.0), ("#1C1F23", 0.5), ("#0B0C0E", 1.0)]));
pub static ART_NUKE_FIN: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#4A5058", 0.0), ("#2A2E34", 1.0)]));
pub static ART_HAZARD: LazyLock<Brush> = LazyLock::new(|| Art::stripes());
pub static ART_SKINS: LazyLock<Vec<ArtSkin>> = LazyLock::new(|| {
    vec![
        ArtSkin {
            id: "graphit".to_string(),
            name: "Graphit".to_string(),
            plate: Art::v(&[("#5C646E", 0.0), ("#3E444C", 0.5), ("#262A30", 1.0)]),
            arm: Art::v(&[("#5B626C", 0.0), ("#434951", 0.22), ("#30353C", 0.6), ("#1D2126", 1.0)]),
            housing: Art::r(&[("#6A727D", 0.0), ("#4A515A", 0.45), ("#2C3036", 0.85), ("#1C1F23", 1.0)]),
            turntable: Art::r(&[("#474E57", 0.0), ("#30353B", 0.5), ("#17191D", 1.0)]),
            cap: Art::r(&[("#FFE680", 0.0), ("#E8B81C", 0.6), ("#9C7608", 1.0)]),
            label: "".to_string(),
            label_ink: Art::s("#00000000"),
        },
        ArtSkin {
            id: "kuka".to_string(),
            name: "KUKA".to_string(),
            plate: Art::v(&[("#FFA040", 0.0), ("#F07800", 0.45), ("#B85600", 1.0)]),
            arm: Art::v(&[("#FFA850", 0.0), ("#F27C00", 0.3), ("#D46800", 0.65), ("#9C4A00", 1.0)]),
            housing: Art::r(&[("#FFAE5A", 0.0), ("#F07800", 0.5), ("#A04C00", 1.0)]),
            turntable: Art::r(&[("#4A4A4A", 0.0), ("#2A2A2A", 0.6), ("#121212", 1.0)]),
            cap: Art::r(&[("#5A5A5A", 0.0), ("#262626", 0.6), ("#0E0E0E", 1.0)]),
            label: "KUKA".to_string(),
            label_ink: Art::s("#141414"),
        },
        ArtSkin {
            id: "fanuc".to_string(),
            name: "FANUC".to_string(),
            plate: Art::v(&[("#FFE45A", 0.0), ("#F5C800", 0.45), ("#B89200", 1.0)]),
            arm: Art::v(&[("#FFEA70", 0.0), ("#F7CC00", 0.3), ("#DDB000", 0.65), ("#9C7C00", 1.0)]),
            housing: Art::r(&[("#FFEA70", 0.0), ("#F5C800", 0.5), ("#A88600", 1.0)]),
            turntable: Art::r(&[("#505050", 0.0), ("#2E2E2E", 0.6), ("#141414", 1.0)]),
            cap: Art::r(&[("#E04040", 0.0), ("#B81818", 0.6), ("#6E0A0A", 1.0)]),
            label: "FANUC".to_string(),
            label_ink: Art::s("#C81414"),
        },
        ArtSkin {
            id: "abb".to_string(),
            name: "ABB".to_string(),
            plate: Art::v(&[("#FFFFFF", 0.0), ("#E6E8EB", 0.45), ("#AEB4BC", 1.0)]),
            arm: Art::v(&[("#FFFFFF", 0.0), ("#EDEFF2", 0.3), ("#CDD2D8", 0.65), ("#8E959E", 1.0)]),
            housing: Art::r(&[("#FFFFFF", 0.0), ("#E2E5E9", 0.5), ("#9CA3AC", 1.0)]),
            turntable: Art::r(&[("#7A8089", 0.0), ("#525860", 0.6), ("#2A2E33", 1.0)]),
            cap: Art::r(&[("#FF5A5A", 0.0), ("#E2001A", 0.6), ("#80000E", 1.0)]),
            label: "ABB".to_string(),
            label_ink: Art::s("#E2001A"),
        },
        ArtSkin {
            id: "ur".to_string(),
            name: "Universal Robots".to_string(),
            plate: Art::v(&[("#F2F4F6", 0.0), ("#D3D8DE", 0.45), ("#9AA2AC", 1.0)]),
            arm: Art::v(&[("#E8ECF0", 0.0), ("#C9CFD6", 0.35), ("#9EA6B0", 0.7), ("#6E7680", 1.0)]),
            housing: Art::r(&[("#F4F6F8", 0.0), ("#CDD3DA", 0.5), ("#8C949E", 1.0)]),
            turntable: Art::r(&[("#9DBFE0", 0.0), ("#6E9CCB", 0.6), ("#3E6894", 1.0)]),
            cap: Art::r(&[("#B6D2EE", 0.0), ("#76A5D6", 0.6), ("#3A6A9C", 1.0)]),
            label: "UR".to_string(),
            label_ink: Art::s("#2E5C8A"),
        },
    ]
});
pub static ART_CURRENT: LazyLock<Slot<ArtSkin>> = LazyLock::new(|| Slot::new(ART_SKINS[0].clone()));
pub static ART_TOP_IRON: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#6A727D", 0.0), ("#4A515A", 0.45), ("#2C3036", 0.85), ("#1C1F23", 1.0)]));
pub static ART_TOP_IRON_DARK: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#474E57", 0.0), ("#30353B", 0.5), ("#17191D", 1.0)]));
pub static ART_TOP_PLATE: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#5C646E", 0.0), ("#3E444C", 0.5), ("#262A30", 1.0)]));
pub static ART_TOP_SHADOW: LazyLock<Brush> = LazyLock::new(|| Art::s("#55000000"));
pub static ART_TOP_SHADOW_SOFT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#70000000"));
pub static ART_ARM_SHADOW: LazyLock<Brush> = LazyLock::new(|| Art::s("#2E000000"));
pub static ART_PLATFORM: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#5A6068", 0.0), ("#3C4148", 0.5), ("#24282D", 1.0)]));
pub static ART_PLATFORM_LIGHT: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#F4F5F7", 0.0), ("#D6DADF", 0.5), ("#A9AFB7", 1.0)]));
pub static ART_SCANNER: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#4A4F56", 0.0), ("#1A1C20", 0.6), ("#08090A", 1.0)]));
pub static ART_SCAN_GLASS: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#6FD0FF", 0.0), ("#1E6A99", 0.6), ("#0B2A40", 1.0)]));
pub static ART_ESTOP: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#FF7070", 0.0), ("#D81818", 0.6), ("#700808", 1.0)]));
pub static ART_LED_CYAN: LazyLock<Brush> = LazyLock::new(|| Art::s("#5FE3FF"));
pub static ART_MOTOR_GREY: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#6A7079", 0.0), ("#3E434A", 0.5), ("#24272C", 1.0)]));
pub static ART_UR_BLUE: LazyLock<Brush> = LazyLock::new(|| Art::r(&[("#BFD9F2", 0.0), ("#76A5D6", 0.55), ("#3A6A9C", 1.0)]));
pub static ART_SWAN_WHITE: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#FFFFFF", 0.0), ("#EEF0F2", 0.35), ("#C9CDD3", 0.8), ("#9EA4AC", 1.0)]));
pub static ART_SWAN_SHADE: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#E8EAED", 0.0), ("#C4C8CE", 0.5), ("#8E949C", 1.0)]));
pub static ART_RADOME: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#5A5F66", 0.0), ("#2C2F34", 0.6), ("#15171A", 1.0)]));
pub static ART_CANOPY: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#3C5A78", 0.0), ("#1A2838", 0.6), ("#0A1018", 1.0)]));
pub static ART_AFTERBURNER: LazyLock<Brush> = LazyLock::new(|| Art::glow2("#FFFFF4D8", "#C0FF9A3C"));
pub static ART_AFTERBURNER_HALO: LazyLock<Brush> = LazyLock::new(|| Art::glow("#70FF7A2A"));
pub static ART_MISSILE_BODY: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#9AA0A8", 0.0), ("#6E747C", 0.4), ("#3E434A", 1.0)]));
pub static ART_SWAN_EDGE: LazyLock<Pen> = LazyLock::new(|| Art::p("#6A7079", 0.35));
pub static ART_SWAN_SEAM: LazyLock<Pen> = LazyLock::new(|| Art::p("#A9AEB5", 0.25));
pub static ART_WING_PIVOT: LazyLock<P> = LazyLock::new(|| m::p(-3.3, 15.75));
pub static ART_WING20: LazyLock<Vec<P>> = LazyLock::new(|| {
    vec![
        m::p(0.0, 13.4),
        m::p(3.1, 16.8),
        m::p(-11.7, 51.3),
        m::p(-13.5, 52.1),
        m::p(-17.1, 52.7),
        m::p(-14.3, 37.3),
        m::p(-10.2, 15.6),
        m::p(-7.0, 13.2),
    ]
});
pub static ART_WING65: LazyLock<Vec<P>> = LazyLock::new(|| {
    vec![
        m::p(1.6, 14.6),
        m::p(2.1, 16.4),
        m::p(-35.2, 33.6),
        m::p(-36.8, 33.1),
        m::p(-39.7, 31.0),
        m::p(-26.8, 22.3),
        m::p(-12.6, 12.7),
        m::p(-8.6, 11.6),
    ]
});
pub static ART_BODY_HALF: LazyLock<Vec<P>> = LazyLock::new(|| {
    vec![
        m::p(50.1, 0.0),
        m::p(45.4, 1.3),
        m::p(41.2, 2.0),
        m::p(32.1, 2.2),
        m::p(28.8, 2.9),
        m::p(26.8, 3.5),
        m::p(19.8, 6.4),
        m::p(14.0, 9.4),
        m::p(2.1, 16.4),
        m::p(-4.0, 14.7),
        m::p(-5.0, 13.8),
        m::p(-6.5, 13.1),
        m::p(-8.0, 12.8),
        m::p(-9.7, 12.5),
        m::p(-11.6, 11.2),
        m::p(-13.4, 8.8),
        m::p(-14.8, 6.2),
        m::p(-16.2, 4.8),
        m::p(-33.6, 2.8),
        m::p(-41.6, 1.8),
        m::p(-49.8, 0.3),
        m::p(-49.8, 0.0),
    ]
});
pub static ART_STAB_HALF: LazyLock<Vec<P>> = LazyLock::new(|| vec![m::p(-33.6, 2.8), m::p(-42.5, 11.9), m::p(-43.3, 12.2), m::p(-47.0, 12.3), m::p(-42.9, 1.6)]);
pub static ART_FUSELAGE: LazyLock<Geometry> = LazyLock::new(|| Art::mirror(&*ART_BODY_HALF));
pub static ART_STABILIZER: LazyLock<Geometry> = LazyLock::new(|| Art::join(&*ART_STAB_HALF, true));
pub static ART_GLOVE_LINES: LazyLock<Geometry> =
    LazyLock::new(|| Art::g("M 26,-2.2 L -14,-2.2 M 26,2.2 L -14,2.2 M -13.1,0 L -31.6,0.7 M 12,-4.6 L -6,-4.6 M 12,4.6 L -6,4.6 M -3,-9.5 L -10.5,-9.8 M -3,9.5 L -10.5,9.8"));
pub static ART_FIN: LazyLock<Geometry> = LazyLock::new(|| Art::g("M -31.5,0 L -35.2,-0.45 L -43.6,-0.35 L -46.8,-0.3 L -49.9,0 L -46.8,0.3 L -43.6,0.35 L -35.2,0.45 Z"));
pub static ART_COCKPIT: LazyLock<Geometry> = LazyLock::new(|| {
    Art::g(
        "M 41.6,-1.1 L 40,-1.5 L 40,-0.2 L 41.6,-0.2 Z M 41.6,0.2 L 40,0.2 L 40,1.5 L 41.6,1.1 Z M 39.6,-1.55 L 37.8,-1.75 L 37.8,-0.2 L 39.6,-0.2 Z M 39.6,0.2 L 37.8,0.2 L 37.8,1.75 L 39.6,1.55 Z",
    )
});
pub static ART_SWAN_DETAIL: LazyLock<Geometry> = LazyLock::new(|| {
    Art::g(
        &"M 30,-0.5 L -30,-0.5 M 30,0.5 L -30,0.5 M 6,-6 L 6,-9.5 M 6,6 L 6,9.5 M -2,-7 L -2,-13 M -2,7 L -2,13 M -36.6,-4 L -44,-10.8 M -36.6,4 L -44,10.8 M -40,-0.4 L -40,0.4 M 20,-1.2 L 17,-1.2 L 17,1.2 L 20,1.2 Z M -18,-1.4 L -22,-1.4 L -22,1.4 L -18,1.4 Z M 2.1,-16.4 L 6,-14.4 M 2.1,16.4 L 6,14.4",
    )
});
pub static ART_SWAN_ANTENNAS: LazyLock<Geometry> = LazyLock::new(|| Art::g("M 24,-0.4 L 24,0.4 M 8,-0.4 L 8,0.4 M -8,-0.4 L -8,0.4 M -27,-0.3 L -27,0.3"));
pub static ART_SWAN_DARK: LazyLock<Pen> = LazyLock::new(|| Art::p("#4A5058", 0.45));
pub static ART_NAV_RED_TIP: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FF3030"));
pub static ART_NAV_GREEN_TIP: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E040FF80"));
pub static ART_BEACON_RED: LazyLock<Brush> = LazyLock::new(|| Art::glow("#F0FF2020"));
pub static ART_STAR_RED: LazyLock<Brush> = LazyLock::new(|| Art::s("#D81E1E"));
pub static ART_NOZZLE_METAL: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#C7CBD1", 0.0), ("#8C9199", 0.35), ("#5A5F67", 0.7), ("#3A3E44", 1.0)]));
pub static ART_NACELLE_UNDER: LazyLock<Brush> = LazyLock::new(|| Art::v(&[("#9AA0A8", 0.0), ("#7A8088", 0.5), ("#5C626A", 1.0)]));
pub static ART_STAR_RIM: LazyLock<Pen> = LazyLock::new(|| Art::p("#FFFFFF", 0.35));
pub static ART_NAV_WHITE_SOFT: LazyLock<Brush> = LazyLock::new(|| Art::glow("#E0FFFFFF"));
#[derive(Clone, Default)]
pub struct Art;

impl Art {
    pub fn hitch_from_ground(mut frame: i32) -> V {
        m::v(-58.0 * Art::squash(frame), -10.0)
    }
    pub fn squash(mut frame: i32) -> f64 {
        m::cos(m::PI * (m::clamp(frame, 0, ART_TURN_FRAMES - 1) as f64) / ((ART_TURN_FRAMES - 1) as f64))
    }
    pub fn rocket(mut dc: &Dc, mut bay_open: bool, mut flame: f64) {
        Art::exhaust(dc, -50.0, 2.3, flame);
        dc.draw_geometry(Some(&*ART_HULL_FIN_LOW), None, &*ART_TAIL_FIN_BOTTOM);
        dc.draw_geometry(Some(&*ART_HULL_FIN_LOW), None, &*ART_CANARD_BOTTOM);
        dc.draw_geometry(Some(&*ART_HULL_TUBE), Some(&*ART_HULL_SEAM), &*ART_TAIL_CONE);
        dc.draw_geometry(Some(&*ART_HULL_TUBE), None, &*ART_BODY);
        dc.draw_geometry(None, Some(&*ART_HULL_SEAM), &*ART_TAIL_PANEL);
        dc.draw_line(&*ART_HULL_SEAM, m::p(1.0, -3.6), m::p(1.0, 3.6));
        dc.draw_line(&*ART_HULL_GLINT, m::p(1.4, -3.4), m::p(1.4, 3.4));
        dc.draw_line(&*ART_HULL_GLINT, m::p(-42.0, -2.7), m::p(37.0, -2.7));
        dc.draw_geometry(Some(&*ART_HULL_FIN), None, &*ART_STRAKE_TOP);
        dc.draw_geometry(Some(&*ART_HULL_FIN), None, &*ART_TAIL_FIN_TOP);
        dc.draw_line(&*ART_FIN_GLINT, m::p(-45.0, -3.4), m::p(-49.5, -13.2));
        dc.draw_geometry(Some(&*ART_HULL_FIN), None, &*ART_CANARD_TOP);
        dc.draw_line(&*ART_FIN_GLINT, m::p(14.0, -3.4), m::p(17.0, -8.6));
        dc.draw_geometry(Some(&*ART_NOSE_STEEL), None, &*ART_NOSE_SHAPE);
        dc.draw_rounded_rectangle(Some(&*ART_VENT), None, m::r(29.5, -2.5, 6.0, 1.4), 0.4, 0.4);
        dc.draw_rounded_rectangle(Some(&*ART_VENT), None, m::r(29.5, -0.3, 6.0, 1.4), 0.4, 0.4);
        dc.draw_ellipse(Some(&*ART_AMBER_GLOW), None, m::p(-28.0, -0.6), 1.8, 1.2);
        dc.draw_rounded_rectangle(Some(&*ART_AMBER_LAMP), None, m::r(-28.8, -1.0, 1.6, 0.8), 0.4, 0.4);
        if bay_open {
            dc.draw_rounded_rectangle(Some(&*ART_VENT), None, m::r(-14.0, -3.6, 28.0, 3.4), 0.6, 0.6);
        }
        dc.draw_line(&*ART_HULL_SEAM, m::p(-44.0, 3.6), m::p(38.0, 3.6));
    }
    pub fn panel(mut dc: &Dc) {
        dc.draw_rounded_rectangle(Some(&*ART_HULL_TUBE), Some(&*ART_HULL_SEAM), m::r(-14.0, -1.7, 28.0, 3.4), 0.5, 0.5);
        dc.draw_line(&*ART_HULL_GLINT, m::p(-13.0, -1.1), m::p(13.0, -1.1));
    }
    pub fn dart(mut dc: &Dc, mut flame: f64) {
        Art::exhaust(dc, -9.4, 0.9, flame * 0.7);
        dc.draw_geometry(Some(&*ART_DART_FIN), Some(&*ART_DART_EDGE), &*ART_DART_FINS);
        dc.draw_rounded_rectangle(Some(&*ART_DART_FIN), None, m::r(-9.6, -0.5, 3.2, 1.0), 0.3, 0.3);
        dc.draw_geometry(Some(&*ART_DART_BODY), Some(&*ART_DART_EDGE), &*ART_DART_HULL);
        dc.draw_rectangle(Some(&*ART_DART_BAND), None, m::r(1.2, -1.5, 1.4, 3.0));
        dc.draw_geometry(Some(&*ART_DART_TIP), Some(&*ART_DART_EDGE), &*ART_DART_NOSE);
        dc.draw_line(&Art::p("#E8ECF0", 0.15), m::p(-6.6, -1.05), m::p(4.8, -1.05));
    }
    pub fn exhaust(mut dc: &Dc, mut x: f64, mut h: f64, mut length: f64) {
        let mut l: f64 = h * 5.5 * length;

        dc.draw_ellipse(Some(&*ART_PLUME_GLOW), None, m::p(x - l * 0.55, 0.0), l * 1.0, h * 2.4);
        dc.draw_ellipse(Some(&*ART_PLUME), None, m::p(x - l * 0.42, 0.0), l * 0.55, h * 0.95);
        dc.draw_ellipse(Some(&*ART_CORE), None, m::p(x - l * 0.12, 0.0), l * 0.2, h * 0.5);
    }
    pub fn robot(mut dc: &Dc, mut ground: P, mut shoulder: P, mut elbow: P, mut wrist: P, mut head: f64, mut jaw: f64, mut wheel: f64, mut s: f64) {
        dc.draw_ellipse(Some(&*ART_SHADOW), None, ground + m::v(0.0, -1.0 * s), 62.0 * s, 6.0 * s);
        dc.push_transform(Mat::new(s, 0.0, 0.0, s, ground.x, ground.y));
        Art::draw_base(dc, wheel);
        dc.pop();
        Art::local(dc, shoulder, elbow, s, &|l: f64| {
            Art::draw_upper(dc, l);
        });
        Art::local(dc, elbow, wrist, s, &|l: f64| {
            Art::draw_fore(dc, l);
        });
        let mut dir: V = m::v(m::cos(head), m::sin(head));

        Art::local(dc, wrist, wrist + dir * ART_GRIP_LENGTH * s, s, &|_| {
            Art::draw_hand(dc, jaw);
        });
        Art::draw_cable(dc, shoulder + (elbow - shoulder) * 0.2 + m::v(0.0, 6.0 * s), elbow + m::v(0.0, 7.0 * s), s, 7.0);
        dc.push_transform(Mat::new(s, 0.0, 0.0, s, shoulder.x, shoulder.y));
        dc.draw_ellipse(Some(&*ART_STEEL_DISC), Some(&*ART_EDGE), P::default(), 11.5, 11.5);
        dc.draw_ellipse(None, Some(&*ART_GLINT), P::default(), 9.2, 9.2);
        Art::octagon(dc, P::default(), 5.6, &*ART_HUB_YELLOW);
        dc.pop();
        dc.push_transform(Mat::new(s, 0.0, 0.0, s, elbow.x, elbow.y));
        dc.draw_ellipse(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), P::default(), 7.5, 7.5);
        dc.draw_ellipse(Some(&*ART_STEEL_DISC), None, P::default(), 3.6, 3.6);
        dc.pop();
    }
    pub fn draw_base(mut dc: &Dc, mut wheel: f64) {
        dc.draw_rounded_rectangle(Some(&*ART_IRON), Some(&*ART_EDGE), m::r(-50.0, -16.0, 100.0, 8.0), 2.0, 2.0);
        dc.draw_line(&*ART_GLINT, m::p(-48.5, -15.3), m::p(48.5, -15.3));
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), None, m::r(-30.0, -10.0, 46.0, 3.0), 1.0, 1.0);
        for mut x in vec![-38.0, -20.0, 22.0, 40.0] {
            dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(x, -12.0), 0.8, 0.8);
        }
        Art::caster(dc, m::p(-44.0, 0.0), wheel, false);
        Art::caster(dc, m::p(44.0, 0.0), wheel, false);
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(-27.0, -22.0, 54.0, 6.5), 2.5, 2.5);
        dc.draw_rounded_rectangle(Some(&*ART_IRON), Some(&*ART_EDGE), m::r(-22.0, -26.5, 44.0, 5.0), 2.0, 2.0);
        dc.draw_line(&*ART_GLINT, m::p(-21.0, -26.0), m::p(21.0, -26.0));
        dc.draw_geometry(Some(&*ART_IRON), Some(&*ART_EDGE), &Art::g("M -16,-58 L -38,-58 L -38,-48 L -30,-44 L -16,-44 Z"));
        dc.draw_line(&*ART_GLINT, m::p(-37.5, -57.4), m::p(-16.0, -57.4));
        dc.draw_rectangle(Some(&*ART_COLUMN), None, m::r(-13.0, -64.0, 26.0, 38.0));
        dc.draw_line(&*ART_EDGE, m::p(-13.0, -64.0), m::p(-13.0, -26.0));
        dc.draw_line(&*ART_EDGE, m::p(13.0, -64.0), m::p(13.0, -26.0));
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(4.0, -50.0, 9.0, 13.0), 1.0, 1.0);
        for mut y in vec![-48.0, -39.0] {
            dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(5.6, y), 0.55, 0.55);
            dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(11.4, y), 0.55, 0.55);
        }
        dc.draw_geometry(Some(&*ART_IRON), Some(&*ART_EDGE), &Art::g("M -15,-64 L -15,-80 L -11,-86 L 15,-86 L 19,-80 L 19,-64 Z"));
        dc.draw_line(&*ART_GLINT, m::p(-11.0, -85.4), m::p(15.0, -85.4));
        for k in 0..7 {
            dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(-11.0 + (k as f64) * 4.2, -82.5), 0.55, 0.55);
        }
        dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(-20.0, -62.0, 4.0, 20.0), 1.5, 1.5);
        dc.draw_rectangle(Some(&*ART_CHROME), None, m::r(-19.0, -70.0, 2.0, 9.0));
        Art::draw_cable(dc, m::p(-16.0, -40.0), m::p(-8.0, -72.0), 1.0, -6.0);
    }
    pub fn caster(mut dc: &Dc, mut at: P, mut wheel: f64, mut back: bool) {
        let mut r: f64 = (if back { 4.2 } else { 5.0 });

        let mut c: P = at + m::v(0.0, -r);

        dc.push_opacity((if back { 0.75 } else { 1.0 }));
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(c.x - 2.6, c.y - r - 3.0, 5.2, r + 2.0), 1.0, 1.0);
        dc.draw_ellipse(Some(&*ART_RUBBER), Some(&*ART_EDGE), c, r, r);
        dc.draw_ellipse(Some(&*ART_HUB_YELLOW), None, c, r * 0.34, r * 0.34);
        let mut spoke: V = m::v(m::cos(wheel), m::sin(wheel)) * r * 0.3;

        dc.draw_line(&Art::p("#6E560A", 0.5), c - spoke, c + spoke);
        dc.pop();
    }
    pub fn draw_upper(mut dc: &Dc, mut l: f64) {
        dc.draw_geometry(
            Some(&*ART_IRON),
            Some(&*ART_EDGE),
            &Art::gi(&format!("M -4,-8 L {},-7 L {},0 L {},7 L -4,8 L -10,0 Z", l - 4.0, l + 2.0, l - 4.0)),
        );
        dc.draw_line(&*ART_GLINT, m::p(-3.0, -7.3), m::p(l - 5.0, -6.4));
        dc.draw_line(&Art::p("#15181C", 0.5), m::p(-2.0, 3.8), m::p(l - 6.0, 3.4));
        for k in 0..5 {
            dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(5.0 + (k as f64) * (l - 16.0) / 4.0, -4.2), 0.65, 0.65);
        }
        dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(4.0, 8.0, l * 0.48, 4.2), 2.0, 2.0);
        dc.draw_rounded_rectangle(Some(&*ART_CHROME), None, m::r(4.0 + l * 0.48, 9.2, l * 0.3, 1.9), 0.9, 0.9);
        dc.draw_ellipse(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::p(4.0, 10.1), 2.2, 2.2);
    }
    pub fn draw_fore(mut dc: &Dc, mut l: f64) {
        dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(-10.0, -6.0, 18.0, 12.0), 3.0, 3.0);
        dc.draw_line(&*ART_GLINT, m::p(-8.5, -5.2), m::p(6.5, -5.2));
        dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(6.0, -4.0, l - 6.0, 8.0), 4.0, 4.0);
        dc.draw_line(&*ART_GLINT, m::p(8.0, -3.0), m::p(l - 3.0, -3.0));
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(l * 0.62 - 1.6, -5.0, 3.2, 10.0), 1.0, 1.0);
    }
    pub fn draw_hand(mut dc: &Dc, mut jaw: f64) {
        let mut open: f64 = 0.1 + 0.42 * jaw;

        Art::finger(dc, m::p(11.0, -2.6), -open, -1.0);
        Art::finger(dc, m::p(11.0, 2.6), open, 1.0);
        dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(-4.0, -5.5, 11.0, 11.0), 2.5, 2.5);
        dc.draw_rounded_rectangle(Some(&*ART_CHROME), Some(&*ART_EDGE), m::r(7.0, -7.0, 2.6, 14.0), 0.8, 0.8);
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(9.4, -4.6, 3.4, 9.2), 1.0, 1.0);
        dc.draw_ellipse(Some(&*ART_AMBER_GLOW), None, m::p(1.5, -5.5), 2.0, 1.2);
        dc.draw_rounded_rectangle(Some(&*ART_AMBER_LAMP), None, m::r(0.5, -5.9, 2.0, 0.8), 0.3, 0.3);
    }
    pub fn finger(mut dc: &Dc, mut at: P, mut angle: f64, mut side: f64) {
        dc.push_transform(Mat::new(m::cos(angle), m::sin(angle), -m::sin(angle), m::cos(angle), at.x, at.y));
        let mut i: f64 = -side;

        dc.draw_geometry(
            Some(&*ART_CHROME),
            Some(&*ART_EDGE),
            &Art::gi(&format!(
                "M 0,{} L 9,{} L 13,{} L 12.4,{} L 10.6,{} L 10,{} L 7,{} L 0,{} Z",
                side * 1.6,
                side * 1.4,
                i * 0.4,
                i * 1.8,
                i * 1.5,
                i * 0.2,
                i * 0.9,
                i * 1.0
            )),
        );
        dc.draw_line(&*ART_GLINT, m::p(1.0, side * 1.1), m::p(8.5, side * 1.0));
        dc.pop();
    }
    pub fn draw_cable(mut dc: &Dc, mut a: P, mut b: P, mut s: f64, mut sag: f64) {
        let mut mid: P = a + (b - a) / 2.0 + m::v(0.0, sag * s);

        let mut g: Geometry = Geometry::open_new();

        {
            let mut ctx: Geometry = g.open();
            ctx.begin_figure(a, false, false);
            ctx.quadratic_bezier_to(mid, b, true, false);
        }
        dc.draw_geometry(None, Some(&Pen::new(&ART_CABLE_PEN.brush(), 1.3 * s, false, false)), &g);
        dc.draw_geometry(None, Some(&Pen::new(&ART_CABLE_GLINT.brush(), 0.4 * s, false, false)), &g);
    }
    pub fn local(mut dc: &Dc, mut a: P, mut b: P, mut s: f64, mut draw: &dyn Fn(f64)) {
        let mut d: V = b - a;

        let mut length: f64 = d.len() / s;

        if length < 0.01 {
            return;
        }
        d = d.norm();
        dc.push_transform(Mat::new(d.x * s, d.y * s, -d.y * s, d.x * s, a.x, a.y));
        draw(length);
        dc.pop();
    }
    pub fn octagon(mut dc: &Dc, mut c: P, mut radius: f64, mut fill: &Brush) {
        let mut g: Geometry = Geometry::open_new();

        {
            let mut ctx: Geometry = g.open();
            for k in 0..8 {
                let mut a: f64 = m::PI / 8.0 + (k as f64) * m::PI / 4.0;

                let mut p: P = c + m::v(m::cos(a), m::sin(a)) * radius;

                if k == 0 {
                    ctx.begin_figure(p, true, true);
                } else {
                    ctx.line_to(p, true, true);
                }
            }
        }

        dc.draw_geometry(Some(fill), Some(&Art::p("#7A5C06", 0.35)), &g);
        dc.draw_ellipse(Some(&Art::glow("#90FFFFFF")), None, c + m::v(-1.6, -1.8), 2.2, 1.5);
    }
    pub fn turn_frame(mut dc: &Dc, mut frame: i32, mut ground: P, mut s: f64) {
        let mut q: f64 = Art::squash(frame);

        if m::abs(q) < 0.32 {
            q = (m::sign((if q == 0.0 { 1.0 } else { q })) as f64) * 0.32;
        }
        dc.push_transform(Mat::new(q, 0.0, 0.0, 1.0, (1.0 - q) * ground.x, 0.0));
        let mut shoulder: P = ground + (*ART_SHOULDER_FROM_GROUND) * s;

        let mut elbow: P = shoulder + m::v(m::cos(-96.0 * m::PI / 180.0), m::sin(-96.0 * m::PI / 180.0)) * ART_UPPER_LENGTH * s;

        let mut wrist: P = elbow + m::v(m::cos(-8.0 * m::PI / 180.0), m::sin(-8.0 * m::PI / 180.0)) * ART_FORE_LENGTH * s;

        Art::robot(dc, ground, shoulder, elbow, wrist, 72.0 * m::PI / 180.0, 0.4, 0.0, s);
        dc.pop();
    }
    pub fn trailer(mut dc: &Dc, mut hitch_ground: P, mut frame: i32, mut tilt: f64, mut s: f64) {
        let mut q: f64 = Art::squash(frame);

        if m::abs(q) < 0.32 {
            q = (m::sign((if q == 0.0 { 1.0 } else { q })) as f64) * 0.32;
        }
        dc.push_transform(Mat::new(q, 0.0, 0.0, 1.0, (1.0 - q) * hitch_ground.x, 0.0));
        dc.push_transform(Mat::turn_at(tilt, hitch_ground.x, hitch_ground.y));
        dc.draw_ellipse(Some(&*ART_SHADOW), None, hitch_ground + m::v(-52.0 * s, -1.0 * s), 44.0 * s, 5.0 * s);
        dc.push_transform(Mat::new(s, 0.0, 0.0, s, hitch_ground.x, hitch_ground.y));
        dc.draw_rounded_rectangle(Some(&*ART_CHROME), Some(&*ART_EDGE), m::r(-18.0, -11.6, 17.0, 2.6), 1.2, 1.2);
        dc.draw_ellipse(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::p(-1.0, -10.3), 2.6, 2.6);
        dc.draw_rounded_rectangle(Some(&*ART_IRON), Some(&*ART_EDGE), m::r(-96.0, -16.0, 80.0, 6.0), 1.5, 1.5);
        dc.draw_line(&*ART_GLINT, m::p(-95.0, -15.4), m::p(-17.0, -15.4));
        Art::caster(dc, m::p(-86.0, 0.0), 0.0, false);
        Art::caster(dc, m::p(-26.0, 0.0), 0.0, false);
        dc.draw_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(-90.0, -46.0, 68.0, 30.0));
        for k in 0..7 {
            let mut x: f64 = -88.0 + (k as f64) * 10.6;

            dc.draw_rectangle(Some(&*ART_IRON), None, m::r(x, -46.0, 3.2, 30.0));
            dc.draw_line(&*ART_GLINT, m::p(x + 0.4, -45.5), m::p(x + 0.4, -16.5));
        }
        dc.draw_rounded_rectangle(Some(&*ART_IRON), Some(&*ART_EDGE), m::r(-92.0, -49.0, 72.0, 4.0), 1.0, 1.0);
        dc.draw_line(&*ART_GLINT, m::p(-91.0, -48.4), m::p(-21.0, -48.4));
        dc.draw_ellipse(Some(&*ART_AMBER_GLOW), None, m::p(-95.5, -13.0), 2.4, 1.8);
        dc.draw_rounded_rectangle(Some(&*ART_AMBER_LAMP), None, m::r(-96.6, -14.0, 2.0, 2.0), 0.5, 0.5);
        dc.pop();
        dc.pop();
        dc.pop();
    }
    pub fn nuke_missile(mut dc: &Dc, mut flame: f64) {
        Art::exhaust(dc, -48.0, 3.6, flame);
        dc.draw_geometry(Some(&*ART_NUKE_FIN), Some(&*ART_EDGE), &Art::g("M -46,-6 L -52,-16 L -40,-16 L -30,-6 Z"));
        dc.draw_geometry(Some(&*ART_NUKE_FIN), Some(&*ART_EDGE), &Art::g("M -46,6 L -52,16 L -40,16 L -30,6 Z"));
        dc.draw_rounded_rectangle(Some(&*ART_NUKE_FIN), Some(&*ART_EDGE), m::r(-48.0, -5.0, 6.0, 10.0), 1.5, 1.5);
        dc.draw_rounded_rectangle(Some(&*ART_NUKE_HULL), Some(&*ART_EDGE), m::r(-43.0, -6.4, 70.0, 12.8), 3.0, 3.0);
        dc.draw_line(&Art::p("#FFFFFF", 0.4), m::p(-41.0, -5.2), m::p(25.0, -5.2));
        dc.draw_rectangle(Some(&*ART_HAZARD), Some(&*ART_EDGE), m::r(4.0, -6.4, 9.0, 12.8));
        dc.draw_ellipse(Some(&Art::s("#F2C21B")), Some(&*ART_EDGE), m::p(-16.0, 0.0), 3.4, 3.4);
        dc.draw_ellipse(Some(&Art::s("#141414")), None, m::p(-16.0, 0.0), 1.1, 1.1);
        dc.draw_geometry(Some(&*ART_NUKE_NOSE), Some(&*ART_EDGE), &Art::g("M 26.5,-6.4 C 38,-6 46,-3.6 50,0 C 46,3.6 38,6 26.5,6.4 Z"));
    }
    pub fn pro() -> bool {
        ART_CURRENT.get().id.as_str() != "graphit"
    }
    pub fn top_platform(mut dc: &Dc, mut travel: f64) {
        let mut light: bool = &*ART_CURRENT.get().id == "abb";

        dc.draw_rounded_rectangle(Some(&*ART_TOP_SHADOW), None, m::r(-50.0, -36.0, 104.0, 76.0), 8.0, 8.0);
        for (mut x, mut y) in vec![(-34.0, -38.0), (34.0, -38.0), (-34.0, 38.0), (34.0, 38.0)] {
            dc.draw_rounded_rectangle(Some(&*ART_RUBBER), Some(&*ART_EDGE), m::r(x - 11.0, y - 5.0, 22.0, 10.0), 2.5, 2.5);
            let mut spin: f64 = travel * 30.0 % 5.0;

            for k in -2..=2 {
                dc.draw_line(
                    &Art::p("#4A4D52", 0.9),
                    m::p(x + ((k * 4) as f64) + spin - 2.5, y - 4.5),
                    m::p(x + ((k * 4) as f64) + spin + 2.5, y + 4.5),
                );
            }
        }
        dc.draw_rounded_rectangle(
            (if light { Some(&*ART_PLATFORM_LIGHT) } else { Some(&*ART_PLATFORM) }),
            Some(&*ART_EDGE),
            m::r(-52.0, -38.0, 104.0, 76.0),
            8.0,
            8.0,
        );
        dc.draw_line(&*ART_GLINT, m::p(-46.0, -36.6), m::p(46.0, -36.6));
        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().plate), None, m::r(-46.0, -32.0, 92.0, 6.0), 2.0, 2.0);
        dc.draw_rounded_rectangle(Some(&*ART_LED_CYAN), None, m::r(-46.0, 33.2, 92.0, 1.6), 0.8, 0.8);
        for (mut x, mut y) in vec![(46.0, -32.0), (-46.0, 32.0)] {
            dc.draw_ellipse(Some(&*ART_SCANNER), Some(&*ART_EDGE), m::p(x, y), 7.0, 7.0);
            dc.draw_ellipse(Some(&*ART_SCAN_GLASS), None, m::p(x, y), 3.6, 3.6);
        }
        dc.draw_ellipse(Some(&*ART_ESTOP), Some(&*ART_EDGE), m::p(-40.0, -20.0), 4.2, 4.2);
        dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(-44.0, 6.0, 14.0, 18.0), 2.0, 2.0);
    }
    pub fn pro_arm(mut dc: &Dc, mut at: P, mut dir: V, mut e: f64, mut ez: f64, mut d: f64, mut z: f64, mut jaw: f64, mut u: f64, mut lift: &dyn Fn(f64) -> f64) {
        e = m::max(6.0, e);
        let mut fl: f64 = m::max(18.0, d - e);

        d = e + fl;
        let mut n: V = m::v(-dir.y, dir.x);

        fn w_f(mut along: f64, mut side: f64, at: P, dir: V, u: f64, n: V) -> P {
            at + dir * along * u + n * side * u
        }
        fn local_f(mut origin: P, mut scale: f64, mut draw: &dyn Fn(), dc: &Dc, dir: V, u: f64) {
            dc.push_transform(Mat::new(dir.x * u * scale, dir.y * u * scale, -dir.y * u * scale, dir.x * u * scale, origin.x, origin.y));
            draw();
            dc.pop();
        }
        fn label_f(mut x: f64, mut y: f64, mut size: f64, dc: &Dc) {
            if (ART_CURRENT.get().label.len() as i32) == 0 {
                return;
            }
            Art::label_at(dc, &ART_CURRENT.get().label, size, &ART_CURRENT.get().label_ink, m::p(x, y));
        }
        fn gripper_f(mut origin: P, mut scale: f64, dc: &Dc, jaw: f64, dir: V, u: f64) {
            local_f(
                origin,
                scale,
                &|| {
                    dc.draw_rounded_rectangle(Some(&*ART_CHROME), Some(&*ART_EDGE), m::r(-1.0, -6.5, 2.6, 13.0), 0.8, 0.8);
                    let mut open: f64 = 1.5 + 4.6 * jaw;

                    for mut side in vec![-1.0, 1.0] {
                        dc.draw_geometry(
                            Some(&*ART_CHROME),
                            Some(&*ART_EDGE),
                            &Art::gi(&format!(
                                "M 1.5,{} L 9,{} L 10.5,{} L 8.5,{} L 7.5,{} L 1.5,{} Z",
                                side * (open + 1.4),
                                side * (open + 1.0),
                                side * (open - 1.6),
                                side * (open - 1.8),
                                side * (open - 0.4),
                                side * (open - 0.8)
                            )),
                        );
                    }
                },
                dc,
                dir,
                u,
            );
        }
        let mut sl: f64 = lift(55.0);
        let mut el: f64 = lift(ez);
        let mut wl: f64 = lift(z);

        match ART_CURRENT.get().id.as_str() {
            "kuka" => {
                local_f(
                    w_f(e, 0.0, at, dir, u, n),
                    el,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(0.0, -6.5, m::max(1.0, fl - 9.0), 13.0), 4.0, 4.0);
                        dc.draw_line(&*ART_GLINT, m::p(2.0, -5.5), m::p(fl - 11.0, -5.5));
                        for k in 0..3 {
                            dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-26.0, ((-10 + k * 7) as f64), 12.0, 6.0), 2.5, 2.5);
                        }
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), m::r(-15.0, -12.0, 24.0, 24.0), 5.0, 5.0);
                    },
                    dc,
                    dir,
                    u,
                );
                local_f(
                    w_f(d - 9.0, 0.0, at, dir, u, n),
                    wl,
                    &|| {
                        dc.draw_ellipse(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), m::p(0.0, 0.0), 6.5, 6.5);
                        dc.draw_ellipse(Some(&*ART_MOTOR_GREY), None, m::p(0.0, 0.0), 3.0, 3.0);
                    },
                    dc,
                    dir,
                    u,
                );
                gripper_f(w_f(d - 3.0, 0.0, at, dir, u, n), wl, dc, jaw, dir, u);
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    (sl + el) / 2.0,
                    &|| {
                        dc.draw_geometry(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), &Art::gi(&format!("M -6,-11 L {},-8.5 L {},8.5 L -6,11 Z", e, e)));
                        dc.draw_line(&*ART_GLINT, m::p(-4.0, -10.0), m::p(e - 2.0, -7.8));
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-4.0, 12.0, m::max(1.0, e * 0.6), 5.0), 2.5, 2.5);
                        dc.draw_rounded_rectangle(Some(&*ART_CHROME), None, m::r(e * 0.56, 13.2, m::max(1.0, e * 0.22), 2.6), 1.3, 1.3);
                        label_f(e * 0.5, 0.0, 8.6, dc);
                    },
                    dc,
                    dir,
                    u,
                );
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    sl,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-10.0, -30.0, 14.0, 12.0), 3.0, 3.0);
                        dc.draw_ellipse(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), P::default(), 21.0, 21.0);
                        dc.draw_ellipse(None, Some(&*ART_GLINT), P::default(), 17.0, 17.0);
                        dc.draw_ellipse(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), P::default(), 7.0, 7.0);
                    },
                    dc,
                    dir,
                    u,
                );
            }
            "fanuc" => {
                local_f(
                    w_f(e, 0.0, at, dir, u, n),
                    el,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(0.0, -5.5, m::max(1.0, fl - 9.0), 11.0), 5.5, 5.5);
                        dc.draw_line(&*ART_GLINT, m::p(2.0, -4.5), m::p(fl - 11.0, -4.5));
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-24.0, -6.0, 12.0, 12.0), 3.0, 3.0);
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), m::r(-13.0, -11.0, 22.0, 22.0), 6.0, 6.0);
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-6.0, 11.0, 12.0, 6.0), 2.0, 2.0);
                        label_f(-2.0, 0.0, 6.2, dc);
                    },
                    dc,
                    dir,
                    u,
                );
                local_f(
                    w_f(d - 9.0, 0.0, at, dir, u, n),
                    wl,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), m::r(-6.0, -6.0, 12.0, 12.0), 4.0, 4.0);
                    },
                    dc,
                    dir,
                    u,
                );
                gripper_f(w_f(d - 3.0, 0.0, at, dir, u, n), wl, dc, jaw, dir, u);
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    (sl + el) / 2.0,
                    &|| {
                        for mut side in vec![-1.0, 1.0] {
                            dc.draw_rounded_rectangle(
                                Some(&ART_CURRENT.get().arm),
                                Some(&*ART_EDGE),
                                m::r(-4.0, (if side > 0.0 { 3.0 } else { -10.0 }), m::max(1.0, e + 4.0), 7.0),
                                3.0,
                                3.0,
                            );
                            dc.draw_line(&*ART_GLINT, m::p(-2.0, (if side > 0.0 { 3.8 } else { -9.2 })), m::p(e - 2.0, (if side > 0.0 { 3.8 } else { -9.2 })));
                        }
                        dc.draw_rectangle(Some(&*ART_IRON_DARK), None, m::r(2.0, -3.0, m::max(1.0, e - 6.0), 6.0));
                    },
                    dc,
                    dir,
                    u,
                );
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    sl,
                    &|| {
                        dc.draw_ellipse(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), P::default(), 20.0, 20.0);
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-8.0, 18.0, 16.0, 10.0), 3.0, 3.0);
                        dc.draw_ellipse(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), P::default(), 6.0, 6.0);
                    },
                    dc,
                    dir,
                    u,
                );
            }
            "abb" => {
                local_f(
                    w_f(e, 0.0, at, dir, u, n),
                    el,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-30.0, -8.0, 20.0, 16.0), 8.0, 8.0);
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(-12.0, -10.0, m::max(1.0, fl + 3.0), 20.0), 10.0, 10.0);
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(0.0, -5.8, m::max(1.0, fl - 6.0), 11.6), 5.8, 5.8);
                        dc.draw_line(&*ART_GLINT, m::p(-8.0, -8.6), m::p(fl - 10.0, -4.6));
                    },
                    dc,
                    dir,
                    u,
                );
                gripper_f(w_f(d - 3.0, 0.0, at, dir, u, n), wl, dc, jaw, dir, u);
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    (sl + el) / 2.0,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(-9.0, -9.5, m::max(1.0, e + 18.0), 19.0), 9.5, 9.5);
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), None, m::r(4.0, 6.5, m::max(1.0, e - 8.0), 2.0), 1.0, 1.0);
                        dc.draw_line(&*ART_GLINT, m::p(-5.0, -8.4), m::p(e + 4.0, -8.4));
                        label_f(e * 0.5, -1.5, 9.0, dc);
                    },
                    dc,
                    dir,
                    u,
                );
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    sl,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&*ART_MOTOR_GREY), Some(&*ART_EDGE), m::r(-26.0, -11.0, 14.0, 22.0), 6.0, 6.0);
                        dc.draw_ellipse(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), P::default(), 19.0, 19.0);
                        dc.draw_ellipse(None, Some(&Art::p("#9AA2AC", 1.2)), P::default(), 15.0, 15.0);
                    },
                    dc,
                    dir,
                    u,
                );
            }
            _ => {
                fn joint_f(mut p: P, mut r: f64, mut scale: f64, dc: &Dc, dir: V, u: f64) {
                    local_f(
                        p,
                        scale,
                        &|| {
                            dc.draw_ellipse(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), P::default(), r, r);
                            dc.draw_ellipse(Some(&*ART_UR_BLUE), None, P::default(), r * 0.72, r * 0.72);
                            dc.draw_ellipse(Some(&Art::glow("#80FFFFFF")), None, m::p(-r * 0.25, -r * 0.3), r * 0.35, r * 0.25);
                        },
                        dc,
                        dir,
                        u,
                    );
                }
                local_f(
                    w_f(e, 0.0, at, dir, u, n),
                    el,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(0.0, -3.6, m::max(1.0, fl - 10.0), 7.2), 3.6, 3.6);
                        dc.draw_line(&*ART_GLINT, m::p(2.0, -2.8), m::p(fl - 12.0, -2.8));
                    },
                    dc,
                    dir,
                    u,
                );
                joint_f(w_f(d - 16.0, 0.0, at, dir, u, n), 6.0, wl, dc, dir, u);
                joint_f(w_f(d - 9.0, 3.0, at, dir, u, n), 5.6, wl, dc, dir, u);
                gripper_f(w_f(d - 3.0, 0.0, at, dir, u, n), wl, dc, jaw, dir, u);
                local_f(
                    w_f(0.0, 9.0, at, dir, u, n),
                    (sl + el) / 2.0,
                    &|| {
                        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().arm), Some(&*ART_EDGE), m::r(0.0, -4.2, m::max(1.0, e), 8.4), 4.2, 4.2);
                        dc.draw_line(&*ART_GLINT, m::p(2.0, -3.4), m::p(e - 2.0, -3.4));
                    },
                    dc,
                    dir,
                    u,
                );
                joint_f(w_f(e, 4.5, at, dir, u, n), 8.5, el, dc, dir, u);
                joint_f(w_f(0.0, 9.0, at, dir, u, n), 10.0, sl, dc, dir, u);
                joint_f(w_f(0.0, 0.0, at, dir, u, n), 12.5, sl, dc, dir, u);
                local_f(
                    w_f(0.0, 0.0, at, dir, u, n),
                    sl,
                    &|| {
                        label_f(0.0, 17.0, 5.8, dc);
                    },
                    dc,
                    dir,
                    u,
                );
            }
        }
    }
    pub fn top_base(mut dc: &Dc, mut at: P, mut heading: f64, mut travel: f64, mut u: f64) {
        dc.draw_ellipse(Some(&*ART_TOP_SHADOW_SOFT), None, at + m::v(6.0 * u, 8.0 * u), 66.0 * u, 62.0 * u);
        dc.push_transform(Mat::new(m::cos(heading) * u, m::sin(heading) * u, -m::sin(heading) * u, m::cos(heading) * u, at.x, at.y));
        if Art::pro() {
            Art::top_platform(dc, travel);
            dc.pop();
            return;
        }
        for mut a in vec![38.0, 142.0, 218.0, 322.0] {
            let mut rad: f64 = a * m::PI / 180.0;

            let mut end: P = m::p(m::cos(rad) * 50.0, m::sin(rad) * 50.0);

            dc.push_transform(Mat::turn(a));
            dc.draw_rounded_rectangle(Some(&*ART_TOP_SHADOW), None, m::r(4.0, -3.5, 48.0, 9.0), 3.0, 3.0);
            dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().plate), Some(&*ART_EDGE), m::r(2.0, -4.5, 48.0, 9.0), 3.0, 3.0);
            dc.draw_line(&*ART_GLINT, m::p(4.0, -3.6), m::p(48.0, -3.6));
            dc.pop();
            dc.draw_rounded_rectangle(Some(&*ART_RUBBER), Some(&*ART_EDGE), m::r(end.x - 6.0, end.y - 3.0, 12.0, 6.0), 2.5, 2.5);
            let mut spin: f64 = travel * 40.0 % 12.0;

            dc.draw_line(&Art::p("#3A3D42", 0.8), m::p(end.x - 6.0 + spin, end.y - 3.0), m::p(end.x - 6.0 + spin, end.y + 3.0));
            dc.draw_ellipse(Some(&*ART_HUB_YELLOW), Some(&*ART_EDGE), end, 2.6, 2.6);
        }
        dc.draw_rounded_rectangle(Some(&*ART_TOP_SHADOW), None, m::r(-40.0, -13.0, 20.0, 30.0), 3.0, 3.0);
        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().plate), Some(&*ART_EDGE), m::r(-42.0, -15.0, 20.0, 30.0), 3.0, 3.0);
        dc.draw_line(&*ART_GLINT, m::p(-40.0, -13.6), m::p(-24.0, -13.6));
        dc.draw_ellipse(Some(&*ART_TOP_SHADOW), None, m::p(3.0, 4.0), 26.0, 26.0);
        dc.draw_ellipse(Some(&ART_CURRENT.get().turntable), Some(&*ART_EDGE), P::default(), 26.0, 26.0);
        for k in 0..12 {
            let mut a: f64 = (k as f64) * m::TAU / 12.0;

            dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(m::cos(a) * 22.0, m::sin(a) * 22.0), 0.9, 0.9);
        }
        dc.draw_ellipse(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), P::default(), 18.0, 18.0);
        dc.draw_ellipse(Some(&*ART_AMBER_GLOW), None, m::p(30.0, 0.0), 5.0, 3.5);
        dc.draw_rounded_rectangle(Some(&*ART_AMBER_LAMP), None, m::r(28.0, -1.4, 4.0, 2.8), 1.0, 1.0);
        dc.pop();
    }
    pub fn top_arm(mut dc: &Dc, mut at: P, mut yaw: f64, mut e: f64, mut ez: f64, mut d: f64, mut z: f64, mut jaw: f64, mut u: f64) {
        fn lift_f(mut h: f64) -> f64 {
            1.0 + h / 260.0
        }
        fn off_f(mut h: f64, u: f64) -> V {
            m::v(0.16 * h, 0.22 * h) * u
        }
        let mut dir: V = m::v(m::cos(yaw), m::sin(yaw));

        fn w_f(mut along: f64, at: P, u: f64, dir: V) -> P {
            at + dir * along * u
        }
        let mut shoulder_h: f64 = 55.0;

        let mut shadow: Geometry = Geometry::open_new();

        {
            let mut g: Geometry = shadow.open();
            let mut n: V = m::v(-dir.y, dir.x);

            let mut p0: P = w_f(0.0, at, u, dir) + off_f(shoulder_h, u);

            let mut p1: P = w_f(e, at, u, dir) + off_f(ez, u);

            let mut p2: P = w_f(d, at, u, dir) + off_f(z, u);

            g.begin_figure(p0 + n * 7.0 * u, true, true);
            g.line_to(p1 + n * 6.0 * u, true, false);
            g.line_to(p2 + n * 4.0 * u, true, false);
            g.line_to(p2 - n * 4.0 * u, true, false);
            g.line_to(p1 - n * 6.0 * u, true, false);
            g.line_to(p0 - n * 7.0 * u, true, false);
        }
        dc.draw_geometry(Some(&*ART_ARM_SHADOW), None, &shadow);
        if Art::pro() {
            Art::pro_arm(dc, at, dir, e, ez, d, z, jaw, u, &|a_: f64| lift_f(a_));
            return;
        }
        fn segment_f(mut from: f64, mut to: f64, mut h_from: f64, mut h_to: f64, mut width: f64, mut fill: &Brush, mut detail: Option<&dyn Fn(f64)>, dc: &Dc, u: f64, dir: V, at: P) {
            let mut length: f64 = (to - from);

            if length < 0.5 {
                return;
            }
            let mut scale: f64 = lift_f((h_from + h_to) / 2.0);

            dc.push_transform(Mat::new(dir.x * u, dir.y * u, -dir.y * u * scale, dir.x * u * scale, w_f(from, at, u, dir).x, w_f(from, at, u, dir).y));
            dc.draw_rounded_rectangle(Some(fill), Some(&*ART_EDGE), m::r(-2.0, -width / 2.0, length + 4.0, width), width / 2.2, width / 2.2);
            dc.draw_line(&*ART_GLINT, m::p(1.0, -width / 2.0 + 1.0), m::p(length + 1.0, -width / 2.0 + 1.0));
            detail.map(|v1| v1(length));
            dc.pop();
        }
        segment_f(
            e,
            d - 8.0,
            ez,
            z,
            8.5,
            &*ART_TUBE,
            Some(&|l: f64| {
                dc.draw_rounded_rectangle(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), m::r(l * 0.6, -5.0, 3.0, 10.0), 1.0, 1.0);
            }),
            dc,
            u,
            dir,
            at,
        );
        dc.push_transform(Mat::new(
            dir.x * u * lift_f(z),
            dir.y * u * lift_f(z),
            -dir.y * u * lift_f(z),
            dir.x * u * lift_f(z),
            w_f(d - 8.0, at, u, dir).x,
            w_f(d - 8.0, at, u, dir).y,
        ));
        dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(-2.0, -5.5, 8.0, 11.0), 2.0, 2.0);
        dc.draw_rounded_rectangle(Some(&*ART_CHROME), Some(&*ART_EDGE), m::r(5.5, -7.0, 2.4, 14.0), 0.8, 0.8);
        let mut open: f64 = 1.5 + 5.0 * jaw;

        for mut side in vec![-1.0, 1.0] {
            dc.draw_geometry(
                Some(&*ART_CHROME),
                Some(&*ART_EDGE),
                &Art::gi(&format!(
                    "M 7.5,{} L 15,{} L 16.5,{} L 14.5,{} L 13.5,{} L 7.5,{} Z",
                    side * (open + 1.4),
                    side * (open + 1.0),
                    side * (open - 1.6),
                    side * (open - 1.8),
                    side * (open - 0.4),
                    side * (open - 0.8)
                )),
            );
        }
        dc.pop();
        dc.draw_ellipse(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), w_f(e, at, u, dir), 7.5 * u * lift_f(ez), 7.5 * u * lift_f(ez));
        dc.draw_ellipse(Some(&*ART_STEEL_DISC), None, w_f(e, at, u, dir), 3.6 * u * lift_f(ez), 3.6 * u * lift_f(ez));
        segment_f(
            0.0,
            e,
            shoulder_h,
            ez,
            14.0,
            &ART_CURRENT.get().arm,
            Some(&|l: f64| {
                if (ART_CURRENT.get().label.len() as i32) > 0 {
                    Art::label_at(dc, &ART_CURRENT.get().label, 8.2, &ART_CURRENT.get().label_ink, m::p(l / 2.0 + 3.0, -0.3));
                    return;
                }
                for k in 0..4 {
                    dc.draw_ellipse(Some(&*ART_RIVET_FILL), None, m::p(8.0 + (k as f64) * (l - 16.0) / 3.0, -3.5), 0.7, 0.7);
                }
                dc.draw_rounded_rectangle(Some(&*ART_TUBE), Some(&*ART_EDGE), m::r(6.0, 7.0, l * 0.5, 3.4), 1.6, 1.6);
                dc.draw_rounded_rectangle(Some(&*ART_CHROME), None, m::r(6.0 + l * 0.5, 7.7, l * 0.3, 2.0), 1.0, 1.0);
            }),
            dc,
            u,
            dir,
            at,
        );
        dc.push_transform(Mat::new(
            dir.x * u * lift_f(shoulder_h),
            dir.y * u * lift_f(shoulder_h),
            -dir.y * u * lift_f(shoulder_h),
            dir.x * u * lift_f(shoulder_h),
            at.x,
            at.y,
        ));
        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().housing), Some(&*ART_EDGE), m::r(-12.0, -15.0, 24.0, 30.0), 4.0, 4.0);
        dc.draw_line(&*ART_GLINT, m::p(-10.0, -14.0), m::p(10.0, -14.0));
        for mut side in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(Some(&*ART_STEEL_DISC), Some(&*ART_EDGE), m::r(-8.0, (if side > 0.0 { 14.0 } else { -19.0 }), 16.0, 5.0), 1.5, 1.5);
            Art::octagon(dc, m::p(0.0, side * 20.5), 4.2, &ART_CURRENT.get().cap);
        }
        dc.pop();
    }
    pub fn top_trailer(mut dc: &Dc, mut center: P, mut heading: f64, mut hitch: P, mut u: f64) {
        dc.draw_ellipse(Some(&*ART_TOP_SHADOW_SOFT), None, center + m::v(6.0 * u, 8.0 * u), 48.0 * u, 36.0 * u);
        let mut front: P = center + m::v(m::cos(heading), m::sin(heading)) * 36.0 * u;

        dc.draw_line(&Pen::new(&*ART_CHROME, 3.2 * u, true, false), front, hitch);
        dc.draw_ellipse(Some(&*ART_IRON_DARK), Some(&*ART_EDGE), hitch, 3.2 * u, 3.2 * u);
        dc.push_transform(Mat::new(m::cos(heading) * u, m::sin(heading) * u, -m::sin(heading) * u, m::cos(heading) * u, center.x, center.y));
        for (mut x, mut y) in vec![(-22.0, -27.0), (22.0, -27.0), (-22.0, 27.0), (22.0, 27.0)] {
            dc.draw_rounded_rectangle(Some(&*ART_RUBBER), Some(&*ART_EDGE), m::r(x - 7.0, y - 3.5, 14.0, 7.0), 3.0, 3.0);
            dc.draw_ellipse(Some(&*ART_HUB_YELLOW), Some(&*ART_EDGE), m::p(x, y), 2.2, 2.2);
        }
        dc.draw_rounded_rectangle(Some(&*ART_TOP_SHADOW), None, m::r(-34.0, -21.0, 70.0, 46.0), 3.0, 3.0);
        dc.draw_rounded_rectangle(Some(&ART_CURRENT.get().plate), Some(&*ART_EDGE), m::r(-36.0, -23.0, 72.0, 46.0), 3.0, 3.0);
        dc.draw_rounded_rectangle(Some(&*ART_TOP_IRON_DARK), Some(&*ART_EDGE), m::r(-32.0, -19.0, 62.0, 38.0), 2.0, 2.0);
        for k in 0..7 {
            let mut x: f64 = ((-30 + k * 9) as f64);

            dc.draw_rectangle(Some(&*ART_IRON), None, m::r(x, -18.0, 5.5, 36.0));
            dc.draw_line(&*ART_GLINT, m::p(x + 0.5, -17.5), m::p(x + 0.5, 17.5));
        }
        for mut y in vec![-21.0, 21.0] {
            dc.draw_ellipse(Some(&*ART_AMBER_GLOW), None, m::p(-36.0, y), 4.0, 3.0);
        }
        for mut y in vec![-21.0, 21.0] {
            dc.draw_rounded_rectangle(Some(&*ART_AMBER_LAMP), None, m::r(-37.4, y - 1.6, 2.8, 3.2), 0.8, 0.8);
        }
        dc.pop();
    }
    pub fn mirror(mut half: &[P]) -> Geometry {
        let mut g: Geometry = Geometry::open_new();

        {
            let mut c: Geometry = g.open();
            c.begin_figure(half[0], true, true);
            for k in 1..(half.len() as i32) {
                c.line_to(half[(k) as usize], true, true);
            }
            for k in (1..=(half.len() as i32) - 2).rev() {
                c.line_to(m::p(half[(k) as usize].x, -half[(k) as usize].y), true, true);
            }
        }

        return g.clone();
    }
    pub fn join(mut half: &[P], mut both: bool) -> Geometry {
        let mut g: Geometry = Geometry::open_new();

        {
            let mut c: Geometry = g.open();
            for mut side in (if both { vec![1.0, -1.0] } else { vec![1.0] }) {
                c.begin_figure(m::p(half[0].x, side * half[0].y), true, true);
                for k in 1..(half.len() as i32) {
                    c.line_to(m::p(half[(k) as usize].x, side * half[(k) as usize].y), true, true);
                }
            }
        }

        return g.clone();
    }
    pub fn star(mut dc: &Dc, mut c: P, mut r: f64, mut turn: f64) {
        let mut g: Geometry = Geometry::open_new();

        {
            let mut ctx: Geometry = g.open();
            for k in 0..10 {
                let mut a: f64 = turn - m::PI / 2.0 + (k as f64) * m::PI / 5.0;

                let mut rr: f64 = (if k % 2 == 0 { r } else { r * 0.4 });

                let mut p: P = c + m::v(m::cos(a), m::sin(a)) * rr;

                if k == 0 {
                    ctx.begin_figure(p, true, true);
                } else {
                    ctx.line_to(p, true, false);
                }
            }
        }

        dc.draw_geometry(Some(&*ART_STAR_RED), Some(&*ART_STAR_RIM), &g);
    }
    pub fn bomber(mut dc: &Dc, mut at: P, mut heading: f64, mut sweep: f64, mut bay_open: bool, mut afterburner: f64, mut u: f64, mut t: f64) {
        dc.push_transform(Mat::new(m::cos(heading) * u, m::sin(heading) * u, -m::sin(heading) * u, m::cos(heading) * u, at.x, at.y));
        let mut k: f64 = m::clamp((sweep - 20.0) / 45.0, 0.0, 1.0);

        fn blend_f(mut a20: P, mut a65: P, mut side: f64, k: f64) -> P {
            let mut c: P = (*ART_WING_PIVOT);

            let mut v1: V = a20 - c;

            let mut v2: V = a65 - c;

            let mut r1: f64 = v1.len();
            let mut r2: f64 = v2.len();

            let mut t1: f64 = m::atan2(v1.y, v1.x);
            let mut t2: f64 = m::atan2(v2.y, v2.x);

            let mut d: f64 = t2 - t1;

            while d > m::PI {
                d -= m::TAU;
            }
            while d < -m::PI {
                d += m::TAU;
            }
            let mut r: f64 = r1 + (r2 - r1) * k;
            let mut t: f64 = t1 + d * k;

            return m::p(c.x + m::cos(t) * r, side * (c.y + m::sin(t) * r));
        }
        fn w_f(mut index: i32, mut side: f64, k: f64) -> P {
            blend_f(ART_WING20[(index) as usize], ART_WING65[(index) as usize], side, k)
        }
        fn along_f(mut a: i32, mut b: i32, mut f: f64, mut side: f64, k: f64) -> P {
            let mut p: P = w_f(a, side, k);

            let mut q: P = w_f(b, side, k);

            return p + (q - p) * f;
        }
        fn wing_f(mut side: f64, k: f64) -> Geometry {
            let mut g: Geometry = Geometry::open_new();

            {
                let mut c: Geometry = g.open();
                c.begin_figure(w_f(0, side, k), true, true);
                for n in 1..(ART_WING20.len() as i32) {
                    c.line_to(w_f(n, side, k), true, true);
                }
            }

            return g.clone();
        }
        let mut left: Geometry = wing_f(-1.0, k);

        let mut right: Geometry = wing_f(1.0, k);

        dc.push_transform(Mat::shift(12.0, 20.0));
        for mut g in vec![left.clone(), right.clone(), ART_FUSELAGE.clone(), ART_STABILIZER.clone()] {
            dc.draw_geometry(Some(&*ART_TOP_SHADOW), None, &g);
        }
        dc.pop();
        for (mut wing, mut side) in vec![(left.clone(), -1.0), (right.clone(), 1.0)] {
            dc.draw_geometry(Some(&*ART_SWAN_SHADE), Some(&*ART_SWAN_EDGE), &wing);
            let mut le0: P = along_f(1, 2, 0.12, side, k);

            let mut le1: P = along_f(1, 2, 0.97, side, k);

            dc.draw_line(&*ART_SWAN_SEAM, le0 + (along_f(6, 5, 0.12, side, k) - le0) * 0.12, le1 + (w_f(4, side, k) - le1) * 0.1);
            let mut te0: P = along_f(6, 5, 0.15, side, k);

            let mut te1: P = w_f(5, side, k);

            let mut te2: P = along_f(5, 4, 0.92, side, k);

            let mut fwd0: V = (along_f(1, 2, 0.15, side, k) - te0) * 0.24;

            let mut fwd1: V = (along_f(1, 2, 0.6, side, k) - te1) * 0.26;

            dc.draw_line(&*ART_SWAN_SEAM, te0 + fwd0, te1 + fwd1);
            dc.draw_line(&*ART_SWAN_SEAM, te1 + fwd1, te2 + fwd1 * 0.8);
            dc.draw_line(&*ART_SWAN_SEAM, te1, te1 + fwd1);
            Art::star(dc, along_f(2, 5, 0.32, side, k), 2.0, 0.0);
            Soft::draw(dc, (if side < 0.0 { &*ART_NAV_RED_TIP } else { &*ART_NAV_GREEN_TIP }), w_f(3, side, k), 2.0, 2.0, 1.0, 64);
        }
        for mut side in vec![-1.0, 1.0] {
            dc.draw_rounded_rectangle(
                Some(&*ART_NACELLE_UNDER),
                Some(&*ART_SWAN_EDGE),
                m::r(-19.2, (if side > 0.0 { 5.6 } else { -12.8 }), 12.0, 7.2),
                1.6,
                1.6,
            );
            for mut y in vec![side * 7.6, side * 10.9] {
                dc.draw_rounded_rectangle(Some(&*ART_NOZZLE_METAL), Some(&*ART_SWAN_EDGE), m::r(-21.4, y - 1.55, 9.0, 3.1), 1.5, 1.5);
                for r in 0..3 {
                    dc.draw_line(&*ART_SWAN_SEAM, m::p(-20.6 + (r as f64) * 1.1, y - 1.5), m::p(-20.6 + (r as f64) * 1.1, y + 1.5));
                }
                dc.draw_ellipse(Some(&*ART_RADOME), None, m::p(-21.4, y), 0.8, 1.35);
                if afterburner > 0.02 {
                    let mut flick: f64 = 1.0 + 0.15 * m::sin(t * 55.0 + y);

                    Soft::draw(dc, &*ART_AFTERBURNER_HALO, m::p(-27.0, y), 7.5 * afterburner * flick, 2.6, afterburner, 64);
                    Soft::draw(dc, &*ART_AFTERBURNER, m::p(-24.0, y), 3.9 * afterburner * flick, 1.2, 1.0, 64);
                }
            }
        }
        dc.draw_geometry(Some(&*ART_SWAN_WHITE), Some(&*ART_SWAN_EDGE), &*ART_FUSELAGE);
        dc.draw_geometry(None, Some(&*ART_SWAN_SEAM), &*ART_GLOVE_LINES);
        dc.draw_geometry(Some(&*ART_SWAN_SHADE), Some(&*ART_SWAN_EDGE), &*ART_STABILIZER);
        Art::star(dc, m::p(-44.0, 9.4), 1.4, 0.0);
        Art::star(dc, m::p(-44.0, -9.4), 1.4, 0.0);
        dc.draw_geometry(Some(&*ART_SWAN_WHITE), Some(&*ART_SWAN_EDGE), &*ART_FIN);
        for mut x in vec![26.0, 12.0, -24.0, -32.0] {
            let mut w: f64 = (if x > 0.0 { 2.2 } else { 2.9 });

            dc.draw_line(&*ART_SWAN_SEAM, m::p(x, -w), m::p(x, w));
        }
        dc.draw_geometry(Some(&*ART_RADOME), None, &Art::g("M 50.1,0 C 48.8,-0.5 47.2,-1.0 45.4,-1.3 L 45.4,1.3 C 47.2,1.0 48.8,0.5 50.1,0 Z"));
        dc.draw_line(&Art::p("#8E949C", 0.35), m::p(45.0, -0.3), m::p(42.2, -0.3));
        dc.draw_geometry(Some(&*ART_CANOPY), None, &*ART_COCKPIT);
        let _ = bay_open;
        Soft::draw(
            dc,
            &*ART_BEACON_RED,
            m::p(14.0, 0.0),
            (if (t % 1.2) < 0.15 { 3.2 } else { 1.4 }),
            (if (t % 1.2) < 0.15 { 3.2 } else { 1.4 }),
            1.0,
            64,
        );
        Soft::draw(dc, &*ART_NAV_WHITE_SOFT, m::p(-50.0, 0.0), 1.4, 1.4, (if (t % 1.0) < 0.15 { 1.0 } else { 0.4 }), 64);
        dc.draw_geometry(None, Some(&*ART_SWAN_SEAM), &*ART_SWAN_DETAIL);
        dc.draw_geometry(None, Some(&*ART_SWAN_DARK), &*ART_SWAN_ANTENNAS);
        dc.draw_ellipse(Some(&*ART_RADOME), None, m::p(-49.4, 0.0), 0.5, 0.35);
        for mut x in vec![36.8, 35.2] {
            for mut y in vec![-0.9, 0.9] {
                dc.draw_rectangle(None, Some(&*ART_SWAN_SEAM), m::r(x - 0.6, y - 0.5, 1.2, 1.0));
            }
        }
        dc.pop();
    }
    pub fn missile(mut dc: &Dc, mut at: P, mut dir: V, mut fold: f64, mut burning: bool, mut altitude: f64, mut u: f64, mut t: f64) {
        let mut s: f64 = u * (0.85 + 0.3 * altitude);

        dc.push_transform(Mat::new(dir.x * s, dir.y * s, -dir.y * s, dir.x * s, at.x, at.y));
        if burning {
            Soft::draw(dc, &*ART_AFTERBURNER_HALO, m::p(-8.5, 0.0), 4.5, 1.6, 0.9, 64);
            Soft::draw(dc, &*ART_AFTERBURNER, m::p(-7.4, 0.0), 2.2, 0.8, 1.0, 64);
        }
        let mut w: f64 = 7.5 * fold;

        dc.draw_geometry(
            Some(&*ART_MISSILE_BODY),
            Some(&*ART_SWAN_EDGE),
            &Art::gi(&format!(
                "M 0,-0.6 L -2.2,{} L -3.4,{} L -2.2,-0.6 Z M 0,0.6 L -2.2,{} L -3.4,{} L -2.2,0.6 Z",
                -0.6 - w,
                -0.6 - w,
                0.6 + w,
                0.6 + w
            )),
        );
        dc.draw_geometry(
            Some(&*ART_MISSILE_BODY),
            Some(&*ART_SWAN_EDGE),
            &Art::g("M 6.5,0 L 4.5,-0.9 L -6.6,-0.9 L -7.2,0 L -6.6,0.9 L 4.5,0.9 Z"),
        );
        dc.draw_geometry(Some(&*ART_MISSILE_BODY), None, &Art::g("M -5,-0.8 L -6.8,-2.4 L -7.2,-0.8 Z M -5,0.8 L -6.8,2.4 L -7.2,0.8 Z"));
        dc.draw_line(&*ART_SWAN_SEAM, m::p(4.0, -0.4), m::p(-6.0, -0.4));
        dc.pop();
    }
}

#[derive(Clone)]
pub struct ArtSkin {
    pub id: String,
    pub name: String,
    pub plate: Brush,
    pub arm: Brush,
    pub housing: Brush,
    pub turntable: Brush,
    pub cap: Brush,
    pub label: String,
    pub label_ink: Brush,
}
