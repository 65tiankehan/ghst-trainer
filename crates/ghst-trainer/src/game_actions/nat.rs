//! The natives the v0.4.0 rows and fixes call, each with its hash and its argument slots (an entity reference and a
//! vector take two slots each) as modpapi/scripthook-vi's NativeDB for the 1.0.2.1 executable gives them; the file
//! cited is the copy of that database ViceHook ships (0x000NULL/ViceHook, MIT, `data/natives-1794606036.json`).
//! Hashes are facts; the handlers are found in the running image by their hash ([`leonida_sites::natives`]), so a
//! hash this build does not have only dims its rows. [`N::call`] refuses an argument list of the wrong length.

/// A native: its name (for the log), its NativeDB hash and how many argument slots it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct N {
    pub name: &'static str,
    pub hash: u64,
    pub slots: usize,
}

#[allow(dead_code)]
impl N {
    /// natives-1794606036.json:786 (verified-medium, no args)
    pub const PLAYER_PED_ID: N = N {
        name: "PLAYER_PED_ID",
        hash: 0x6471_F11F_F69D_8A77,
        slots: 0,
    };
    /// natives-1794606036.json:375 (corroborated, no args)
    pub const GET_PLAYER_INDEX: N = N {
        name: "GET_PLAYER_INDEX",
        hash: 0x26A8_372B_B81C_7A4F,
        slots: 0,
    };
    /// natives-1794606036.json:246 (verified-high, entity)
    pub const GET_ENTITY_HEALTH: N = N {
        name: "GET_ENTITY_HEALTH",
        hash: 0x158C_3F08_7DC9_7878,
        slots: 2,
    };
    /// natives-1794606036.json:250 (verified-high, entity, bool)
    pub const GET_ENTITY_MAX_HEALTH: N = N {
        name: "GET_ENTITY_MAX_HEALTH",
        hash: 0x92E8_F3C3_EA28_A89F,
        slots: 3,
    };
    /// natives-1794606036.json:977 (verified-medium, entity, int, entity, bool, bool)
    pub const SET_ENTITY_HEALTH: N = N {
        name: "SET_ENTITY_HEALTH",
        hash: 0x7420_54EA_53D8_9812,
        slots: 7,
    };
    /// natives-1794606036.json:1458 (verified-descriptive, entity, int)
    pub const VI_GET_PED_VITAL_MAX: N = N {
        name: "VI_GET_PED_VITAL_MAX",
        hash: 0x9B2B_5774_6024_69A3,
        slots: 3,
    };
    /// natives-1794606036.json:1479 (verified-descriptive, entity, float, int)
    pub const VI_SET_PED_VITAL: N = N {
        name: "VI_SET_PED_VITAL",
        hash: 0xC335_7AF4_A6E5_DEC9,
        slots: 4,
    };
    /// natives-1794606036.json:381 (verified-medium, entity)
    pub const GET_PLAYER_WANTED_LEVEL: N = N {
        name: "GET_PLAYER_WANTED_LEVEL",
        hash: 0xF674_0262_543A_CD06,
        slots: 2,
    };
    /// natives-1794606036.json:76 (verified-medium, entity)
    pub const CLEAR_PLAYER_WANTED_LEVEL: N = N {
        name: "CLEAR_PLAYER_WANTED_LEVEL",
        hash: 0x6D73_8559_B1B4_6693,
        slots: 2,
    };
    /// natives-1794606036.json:1014 (verified-high, int)
    pub const SET_MAX_WANTED_LEVEL: N = N {
        name: "SET_MAX_WANTED_LEVEL",
        hash: 0x11DC_91E6_D75B_42D3,
        slots: 1,
    };
    /// natives-1794606036.json:310 (corroborated, no args)
    pub const GET_MAX_WANTED_LEVEL: N = N {
        name: "GET_MAX_WANTED_LEVEL",
        hash: 0x1D48_67B5_2FB3_052E,
        slots: 0,
    };
    /// natives-1794606036.json:1477 (inferred-medium, entity, int)
    pub const VI_RAISE_PLAYER_WANTED_LEVEL: N = N {
        name: "VI_RAISE_PLAYER_WANTED_LEVEL",
        hash: 0x88C9_7E5E_37D8_2C5F,
        slots: 3,
    };
    /// natives-1794606036.json:6673 (guide, entity, bool)
    pub const SET_DISABLE_PLAYER_WANTED_LEVEL: N = N {
        name: "_SET_DISABLE_PLAYER_WANTED_LEVEL",
        hash: 0xC6E0_04E4_798B_2EC7,
        slots: 3,
    };
    /// natives-1794606036.json:1056 (corroborated, entity, bool)
    pub const SET_PED_CAN_RAGDOLL: N = N {
        name: "SET_PED_CAN_RAGDOLL",
        hash: 0xA95A_B1D5_4ED7_C88F,
        slots: 3,
    };
    /// natives-1794606036.json:1175 (corroborated, entity, float)
    pub const SET_VEHICLE_DIRT_LEVEL: N = N {
        name: "SET_VEHICLE_DIRT_LEVEL",
        hash: 0x116E_A2F5_8A73_CB9F,
        slots: 3,
    };
    /// natives-1794606036.json:856 (corroborated, uint, bool)
    pub const REQUEST_MODEL: N = N {
        name: "REQUEST_MODEL",
        hash: 0x9DB9_03CF_05D7_01C5,
        slots: 2,
    };
    /// natives-1794606036.json:1080 (corroborated, entity, bool)
    pub const SET_PED_INFINITE_AMMO_CLIP: N = N {
        name: "SET_PED_INFINITE_AMMO_CLIP",
        hash: 0x4943_58BE_0455_E1F9,
        slots: 3,
    };
    /// natives-1794606036.json:1091 (corroborated, entity, float)
    pub const SET_PED_MOVE_RATE_OVERRIDE: N = N {
        name: "SET_PED_MOVE_RATE_OVERRIDE",
        hash: 0x5AF5_C62E_F7A4_07F0,
        slots: 3,
    };
    /// natives-1794606036.json:1147 (corroborated, float)
    pub const SET_TIME_SCALE: N = N {
        name: "SET_TIME_SCALE",
        hash: 0xAF7A_B7A9_697D_509F,
        slots: 1,
    };
    /// natives-1794606036.json:1191 (corroborated, entity, float, bool)
    pub const SET_VEHICLE_FORWARD_SPEED: N = N {
        name: "SET_VEHICLE_FORWARD_SPEED",
        hash: 0x60ED_0918_0606_D50B,
        slots: 4,
    };
    /// natives-1794606036.json:259 (corroborated, entity)
    pub const GET_ENTITY_SPEED: N = N {
        name: "GET_ENTITY_SPEED",
        hash: 0x5ACC_207E_0494_5AEF,
        slots: 2,
    };
    /// natives-1794606036.json:256 (verified-medium, entity, int)
    pub const GET_ENTITY_ROTATION: N = N {
        name: "GET_ENTITY_ROTATION",
        hash: 0x3CD3_4B70_1F63_5079,
        slots: 3,
    };
    /// natives-1794606036.json:990 (corroborated, entity, vector3, int, bool)
    pub const SET_ENTITY_ROTATION: N = N {
        name: "SET_ENTITY_ROTATION",
        hash: 0x0121_BBE1_6337_CEB2,
        slots: 6,
    };
    /// natives-1794606036.json:1190 (corroborated, entity)
    pub const SET_VEHICLE_FIXED: N = N {
        name: "SET_VEHICLE_FIXED",
        hash: 0x562E_51A9_867E_ED7D,
        slots: 2,
    };
    /// natives-1794606036.json:1186 (corroborated, entity, float)
    pub const SET_VEHICLE_ENGINE_HEALTH: N = N {
        name: "SET_VEHICLE_ENGINE_HEALTH",
        hash: 0x74B9_AB10_7423_A466,
        slots: 3,
    };
    /// natives-1794606036.json:1166 (corroborated, entity, float)
    pub const SET_VEHICLE_BODY_HEALTH: N = N {
        name: "SET_VEHICLE_BODY_HEALTH",
        hash: 0x0D73_985F_AA33_551B,
        slots: 3,
    };
    /// natives-1794606036.json:1218 (corroborated, entity, float)
    pub const SET_VEHICLE_PETROL_TANK_HEALTH: N = N {
        name: "SET_VEHICLE_PETROL_TANK_HEALTH",
        hash: 0x1C41_36B3_954D_6E71,
        slots: 3,
    };
    /// natives-1794606036.json:438 (corroborated, entity, bool)
    pub const GET_VEHICLE_PED_IS_USING: N = N {
        name: "GET_VEHICLE_PED_IS_USING",
        hash: 0xE5D1_5782_9F6B_52FE,
        slots: 3,
    };
    /// natives-1794606036.json:994 (corroborated, entity, bool)
    pub const SET_ENTITY_VISIBLE: N = N {
        name: "SET_ENTITY_VISIBLE",
        hash: 0x37B2_7ED0_E86B_4B03,
        slots: 3,
    };
    /// natives-1794606036.json:1119 (inferred-high, entity, bool)
    pub const SET_POLICE_IGNORE_PLAYER: N = N {
        name: "SET_POLICE_IGNORE_PLAYER",
        hash: 0x3CDC_5451_252F_7504,
        slots: 3,
    };
    /// natives-1794606036.json:995 (corroborated, entity, bool)
    pub const SET_EVERYONE_IGNORE_PLAYER: N = N {
        name: "SET_EVERYONE_IGNORE_PLAYER",
        hash: 0x76DA_47AD_CB9C_F589,
        slots: 3,
    };
    /// natives-1794606036.json:621 (corroborated, entity)
    pub const IS_PED_JUMPING: N = N {
        name: "IS_PED_JUMPING",
        hash: 0xFF5F_4068_3125_43A6,
        slots: 2,
    };
    /// natives-1794606036.json:244 (corroborated, entity)
    pub const GET_ENTITY_FORWARD_VECTOR: N = N {
        name: "GET_ENTITY_FORWARD_VECTOR",
        hash: 0xA44F_6468_DBED_263F,
        slots: 2,
    };
    /// natives-1794606036.json:993 (corroborated, entity, vector3)
    pub const SET_ENTITY_VELOCITY: N = N {
        name: "SET_ENTITY_VELOCITY",
        hash: 0x9169_2E90_E366_4484,
        slots: 4,
    };
    /// natives-1794606036.json:186 (corroborated, entity, bool)
    pub const FREEZE_ENTITY_POSITION: N = N {
        name: "FREEZE_ENTITY_POSITION",
        hash: 0x294E_68AB_8261_0485,
        slots: 3,
    };
    /// natives-1794606036.json:961 (corroborated, entity, int alpha, bool skin)
    pub const SET_ENTITY_ALPHA: N = N {
        name: "SET_ENTITY_ALPHA",
        hash: 0xE261_8458_F208_96D4,
        slots: 4,
    };
    /// natives-1794606036.json:969 (corroborated, entity, bool, bool, bool)
    pub const SET_ENTITY_COLLISION: N = N {
        name: "SET_ENTITY_COLLISION",
        hash: 0xF6BA_C473_0990_7DF6,
        slots: 5,
    };
    /// natives-1794606036.json:243 (verified-medium, entity, bool)
    pub const GET_ENTITY_COORDS: N = N {
        name: "GET_ENTITY_COORDS",
        hash: 0x6C66_0BB2_5792_A0F9,
        slots: 3,
    };
    /// natives-1794606036.json:971 (verified-medium, entity, vector3, bool, bool, bool, bool, float)
    pub const SET_ENTITY_COORDS: N = N {
        name: "SET_ENTITY_COORDS",
        hash: 0xF9F5_FD94_F97B_C258,
        slots: 9,
    };
    /// natives-1794606036.json:269 (corroborated, no args)
    pub const GET_GAMEPLAY_CAM_COORD: N = N {
        name: "GET_GAMEPLAY_CAM_COORD",
        hash: 0xF467_A691_A6AC_DFDF,
        slots: 0,
    };
    /// natives-1794606036.json:268 (verified-high, no args)
    pub const GET_FRAME_TIME: N = N {
        name: "GET_FRAME_TIME",
        hash: 0xEB31_C3C7_A18D_FDD6,
        slots: 0,
    };
    /// natives-1794606036.json:1089 (corroborated, entity, float)
    pub const SET_PED_MAX_TIME_UNDERWATER: N = N {
        name: "SET_PED_MAX_TIME_UNDERWATER",
        hash: 0xD726_1ADD_945B_D73A,
        slots: 3,
    };
    /// natives-1794606036.json:639 (corroborated, entity)
    pub const IS_PED_SHOOTING: N = N {
        name: "IS_PED_SHOOTING",
        hash: 0x32F8_0E5E_CB9E_97D7,
        slots: 2,
    };
    /// natives-1794606036.json:252 (corroborated, int, any)
    pub const GET_ENTITY_PLAYER_IS_FREE_AIMING_AT: N = N {
        name: "GET_ENTITY_PLAYER_IS_FREE_AIMING_AT",
        hash: 0xF47C_F152_597E_83EE,
        slots: 2,
    };
    /// natives-1794606036.json:524 (corroborated, entity)
    pub const IS_ENTITY_A_PED: N = N {
        name: "IS_ENTITY_A_PED",
        hash: 0xD225_B15A_307E_896E,
        slots: 2,
    };
    /// natives-1794606036.json:9 (corroborated, vector3, int, float, bool, bool, float)
    pub const ADD_EXPLOSION: N = N {
        name: "ADD_EXPLOSION",
        hash: 0x6256_DACF_8290_A709,
        slots: 7,
    };
    /// natives-1794606036.json:6483 (guide, entity, uint, uint)
    pub const GIVE_WEAPON_COLLECTION_TO_PED: N = N {
        name: "_GIVE_WEAPON_COLLECTION_TO_PED",
        hash: 0x338D_A2FB_7665_FB50,
        slots: 4,
    };
    /// natives-1794606036.json:1227 (inferred-medium, entity, int)
    pub const SET_VEHICLE_TYRE_FIXED: N = N {
        name: "SET_VEHICLE_TYRE_FIXED",
        hash: 0xE96D_F8FD_94B9_3678,
        slots: 3,
    };
    /// natives-1794606036.json:1225 (corroborated, entity, bool)
    pub const SET_VEHICLE_TYRES_CAN_BURST: N = N {
        name: "SET_VEHICLE_TYRES_CAN_BURST",
        hash: 0xCAEF_901A_142F_5B16,
        slots: 3,
    };
    /// natives-1794606036.json:1170 (corroborated, entity, bool)
    pub const SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED: N = N {
        name: "SET_VEHICLE_CAN_BE_VISIBLY_DAMAGED",
        hash: 0x17EE_ABE3_B407_ECE5,
        slots: 3,
    };
    /// natives-1794606036.json:1050 (corroborated, entity, int)
    pub const SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE: N = N {
        name: "SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE",
        hash: 0xE4B8_83B7_859A_CA96,
        slots: 3,
    };
    /// natives-1794606036.json:1183 (corroborated, entity, int, bool, bool)
    pub const SET_VEHICLE_DOOR_OPEN: N = N {
        name: "SET_VEHICLE_DOOR_OPEN",
        hash: 0x5B98_DBED_AAF3_1C6D,
        slots: 5,
    };
    /// natives-1794606036.json:1179 (corroborated, entity, bool)
    pub const SET_VEHICLE_DOORS_SHUT: N = N {
        name: "SET_VEHICLE_DOORS_SHUT",
        hash: 0xA4EE_0DA5_5B00_329B,
        slots: 3,
    };
    /// natives-1794606036.json:1176 (corroborated, entity, int)
    pub const SET_VEHICLE_DOORS_LOCKED: N = N {
        name: "SET_VEHICLE_DOORS_LOCKED",
        hash: 0xF8A2_AA26_6908_7595,
        slots: 3,
    };
    /// natives-1794606036.json:1208 (corroborated, entity, int)
    pub const SET_VEHICLE_LIGHTS: N = N {
        name: "SET_VEHICLE_LIGHTS",
        hash: 0x6AD3_5182_9D60_F5F1,
        slots: 3,
    };
    /// natives-1794606036.json:879 (inferred-medium, entity)
    pub const ROLL_DOWN_WINDOWS: N = N {
        name: "ROLL_DOWN_WINDOWS",
        hash: 0x96BA_A334_B9DD_FC73,
        slots: 2,
    };
    /// natives-1794606036.json:880 (inferred-medium, entity, int)
    pub const ROLL_UP_WINDOW: N = N {
        name: "ROLL_UP_WINDOW",
        hash: 0xDA11_EA31_D6B9_4BA3,
        slots: 3,
    };
    /// natives-1794606036.json:173 (corroborated, entity, bool, bool, entity)
    pub const EXPLODE_VEHICLE: N = N {
        name: "EXPLODE_VEHICLE",
        hash: 0x13A8_9628_8A23_1261,
        slots: 6,
    };
    /// natives-1794606036.json:1172 (inferred-medium, entity, float)
    pub const SET_VEHICLE_CHEAT_POWER_INCREASE: N = N {
        name: "SET_VEHICLE_CHEAT_POWER_INCREASE",
        hash: 0xAD41_E5E7_3182_066B,
        slots: 3,
    };
    /// natives-1794606036.json:1212 (inferred-medium, entity, float)
    pub const SET_VEHICLE_MAX_SPEED: N = N {
        name: "SET_VEHICLE_MAX_SPEED",
        hash: 0xD264_EE6C_3356_2751,
        slots: 3,
    };
    /// natives-1794606036.json:218 (corroborated, vector3, float, uint, int)
    pub const GET_CLOSEST_VEHICLE: N = N {
        name: "GET_CLOSEST_VEHICLE",
        hash: 0xC9BA_E7E4_AD0B_A2FC,
        slots: 5,
    };
    /// natives-1794606036.json:1081 (corroborated, entity, entity, int)
    pub const SET_PED_INTO_VEHICLE: N = N {
        name: "SET_PED_INTO_VEHICLE",
        hash: 0x61E3_F9C2_08A4_F29D,
        slots: 5,
    };
    /// natives-1794606036.json:332 (verified-high, entity, vector3)
    pub const GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS: N = N {
        name: "GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS",
        hash: 0x4F1E_D7B7_E766_0CD7,
        slots: 4,
    };
    /// natives-1794606036.json:1473 (verified-descriptive, no args)
    pub const VI_GET_SECONDARY_PLAYER_PED: N = N {
        name: "VI_GET_SECONDARY_PLAYER_PED",
        hash: 0xDA47_D31E_9BE2_9968,
        slots: 0,
    };
    /// natives-1794606036.json:523 (corroborated, entity)
    pub const IS_ENTITY_A_MISSION_ENTITY: N = N {
        name: "IS_ENTITY_A_MISSION_ENTITY",
        hash: 0xB24B_442E_EC7E_6F09,
        slots: 2,
    };
    /// natives-1794606036.json:26 (corroborated, entity, int, vector3, bool, bool, bool, bool)
    pub const APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS: N = N {
        name: "APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS",
        hash: 0xACCB_24C8_CE25_8313,
        slots: 9,
    };
    /// natives-1794606036.json:965 (corroborated, entity, bool)
    pub const SET_ENTITY_CAN_BE_DAMAGED: N = N {
        name: "SET_ENTITY_CAN_BE_DAMAGED",
        hash: 0x46F1_79E0_F2F9_2ADD,
        slots: 3,
    };
    /// natives-1794606036.json:978 (verified-medium, entity, bool)
    pub const SET_ENTITY_INVINCIBLE: N = N {
        name: "SET_ENTITY_INVINCIBLE",
        hash: 0x3BD9_0347_5A3C_78C9,
        slots: 3,
    };
    /// natives-1794606036.json:141 (corroborated, entity)
    pub const DOES_ENTITY_EXIST: N = N {
        name: "DOES_ENTITY_EXIST",
        hash: 0xD1F0_E988_2BD4_2914,
        slots: 2,
    };
    /// natives-1794606036.json:1174 (corroborated, float)
    pub const SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME: N = N {
        name: "SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME",
        hash: 0x03D8_4ECC_9F9C_8B14,
        slots: 1,
    };
    /// natives-1794606036.json:1126 (corroborated, float)
    pub const SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME: N = N {
        name: "SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME",
        hash: 0x6F1E_15F3_E06E_2BBB,
        slots: 1,
    };
    /// natives-1794606036.json:1033 (corroborated, float)
    pub const SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME: N = N {
        name: "SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME",
        hash: 0xC729_E2B5_0120_5689,
        slots: 1,
    };
    /// natives-1794606036.json:1070 (inferred-medium, float)
    pub const SET_PED_DENSITY_MULTIPLIER_THIS_FRAME: N = N {
        name: "SET_PED_DENSITY_MULTIPLIER_THIS_FRAME",
        hash: 0x20E1_0293_D13A_DD21,
        slots: 1,
    };
    /// natives-1794606036.json:1130 (corroborated, float)
    pub const SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME: N = N {
        name: "SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME",
        hash: 0x5E3F_C767_85AA_9EBC,
        slots: 1,
    };
    /// natives-1794606036.json:895 (inferred-medium, float): v0.5.6, held at 0 while Traffic is off (Kerosene src/world.cpp).
    pub const SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME: N = N {
        name: "SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME",
        hash: 0xFA3F_F61B_2CBD_A50C,
        slots: 1,
    };
    /// natives-1794606036.json:6663 (guide, float): v0.5.6, held at 0 while Pedestrians are off (Kerosene src/world.cpp).
    pub const SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME: N = N {
        name: "_SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME",
        hash: 0x1DF5_91DA_54F2_AAC0,
        slots: 1,
    };
    /// natives-1794606036.json:933 (corroborated, bool)
    pub const SET_CREATE_RANDOM_COPS: N = N {
        name: "SET_CREATE_RANDOM_COPS",
        hash: 0xFDB2_AC92_EFD1_974D,
        slots: 1,
    };
    /// natives-1794606036.json:1125 (corroborated, bool)
    pub const SET_RANDOM_TRAINS: N = N {
        name: "SET_RANDOM_TRAINS",
        hash: 0x817D_5675_EEA9_3911,
        slots: 1,
    };
    /// natives-1794606036.json:1124 (corroborated, bool)
    pub const SET_RANDOM_BOATS: N = N {
        name: "SET_RANDOM_BOATS",
        hash: 0xB1C9_2478_0BB2_BB92,
        slots: 1,
    };
    /// natives-1794606036.json:892 (corroborated, entity)
    pub const SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME: N = N {
        name: "SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME",
        hash: 0xD0E2_14F5_2A3E_6759,
        slots: 2,
    };
    /// natives-1794606036.json:1004 (inferred-medium, int)
    pub const SET_GRAVITY_LEVEL: N = N {
        name: "SET_GRAVITY_LEVEL",
        hash: 0x469B_4D71_49A5_CD26,
        slots: 1,
    };
    /// natives-1794606036.json:1123 (corroborated, float)
    pub const SET_RAIN: N = N {
        name: "SET_RAIN",
        hash: 0xD97C_F029_E6C2_03FA,
        slots: 1,
    };
    /// natives-1794606036.json:1241 (corroborated, float)
    pub const SET_WIND_SPEED: N = N {
        name: "SET_WIND_SPEED",
        hash: 0x23FB_5660_2FF3_D27D,
        slots: 1,
    };
    /// natives-1794606036.json:1293 (corroborated, bool)
    pub const STOP_GAMEPLAY_CAM_SHAKING: N = N {
        name: "STOP_GAMEPLAY_CAM_SHAKING",
        hash: 0x6F04_9A06_1F21_BC2D,
        slots: 1,
    };
    /// natives-1794606036.json:1253 (corroborated, no args)
    pub const SKIP_RADIO_FORWARD: N = N {
        name: "SKIP_RADIO_FORWARD",
        hash: 0x71D1_63DA_9224_4226,
        slots: 0,
    };
    /// natives-1794606036.json:81 (corroborated, no args)
    pub const CLEAR_TIMECYCLE_MODIFIER: N = N {
        name: "CLEAR_TIMECYCLE_MODIFIER",
        hash: 0x29CB_6E04_F1C0_B50D,
        slots: 0,
    };
    /// natives-1794606036.json:928 (verified-high, int, int, int, bool)
    pub const SET_CLOCK_TIME: N = N {
        name: "SET_CLOCK_TIME",
        hash: 0x04D2_1127_C5AD_3A60,
        slots: 4,
    };
    /// natives-1794606036.json:7 (corroborated, entity): wakes an entity's physics body (VIper `Entity::activate_physics`).
    pub const ACTIVATE_PHYSICS: N = N {
        name: "ACTIVATE_PHYSICS",
        hash: 0x0F1D_F8CF_8EFC_EE52,
        slots: 2,
    };
    /// natives-1794606036.json:60 (corroborated, vector3, float, int): the places given as two packed slots.
    pub const CLEAR_AREA: N = N {
        name: "CLEAR_AREA",
        hash: 0x1588_2A4E_C477_D569,
        slots: 4,
    };
    /// natives-1794606036.json:1280 (corroborated, any, int): a stat id by pointer, a value.
    pub const STAT_ID_SET_INT: N = N {
        name: "STAT_ID_SET_INT",
        hash: 0x6A19_A111_5B22_0A20,
        slots: 2,
    };
    /// natives-1794606036.json:377 (corroborated, int)
    pub const GET_PLAYER_PED: N = N {
        name: "GET_PLAYER_PED",
        hash: 0x2DFE_46C8_D8A0_DAA1,
        slots: 1,
    };
    /// An attribute rank (character, attribute, rank): gta6master `src/player_progress.cpp:22` `rank_set`;
    /// natives-1794606036.json:5227 (unnamed, int, int, int).
    pub const ATTRIBUTE_RANK_SET: N = N {
        name: "_0xC9441974E6FA0BD7 (attribute rank)",
        hash: 0xC944_1974_E6FA_0BD7,
        slots: 3,
    };
    /// Adds a vehicle part by its hash: gta6master (oakboat, MIT) `src/trainer_features.cpp:36` `mod_add`; the
    /// NativeDB has it unnamed (natives-1794606036.json:6149: entity, int).
    pub const VEHICLE_PART_ADD: N = N {
        name: "_0xF8D9720AB9633C40 (vehicle part add)",
        hash: 0xF8D9_720A_B963_3C40,
        slots: 3,
    };
    /// The slot a vehicle part goes in: (item) -> slot hash. Kerosene (ACDevkit/Kerosene, MIT) `src/vehshop.cpp`
    /// `modelParts` sorts a model's parts by it; natives-1794606036.json names it `_0xAC7E989CA0303B7A` (unnamed).
    pub const VEHICLE_ITEM_SLOT: N = N {
        name: "_0xAC7E989CA0303B7A (vehicle part slot)",
        hash: 0xAC7E_989C_A030_3B7A,
        slots: 1,
    };
    /// Hides a vehicle's neon lights: natives-1794606036.json SUPPRESS_NEONS_ON_VEHICLE (entity, bool), inferred-medium,
    /// not seen in another menu.
    pub const SUPPRESS_NEONS_ON_VEHICLE: N = N {
        name: "SUPPRESS_NEONS_ON_VEHICLE",
        hash: 0x2D33_01DF_FC5A_2B99,
        slots: 3,
    };
    /// Removes a vehicle part: gta6master `src/trainer_features.cpp:36` `mod_remove`; natives-1794606036.json:4936.
    pub const VEHICLE_PART_REMOVE: N = N {
        name: "_0xBAF45734DD937C4E (vehicle part remove)",
        hash: 0xBAF4_5734_DD93_7C4E,
        slots: 3,
    };
    /// Every tank of the vehicle at this fraction of its capacity (0 to 1): Kerosene (MIT) src/fuel.cpp:5
    /// _SET_PETROL_LEVEL_FRACTION; natives-1794606036.json:2244 (unnamed: entity, float).
    pub const SET_PETROL_LEVEL_FRACTION: N = N {
        name: "_0x27AF2B2CB362AC7B (petrol level fraction)",
        hash: 0x27AF_2B2C_B362_AC7B,
        slots: 3,
    };
    /// The level never drops below this fraction of the tank (1.0: infinite fuel, 0.0: off): Kerosene src/fuel.cpp:6
    /// _SET_MIN_PETROL_LEVEL_FRACTION; natives-1794606036.json:3507 (unnamed: entity, float).
    pub const SET_MIN_PETROL_LEVEL_FRACTION: N = N {
        name: "_0x6B5AE56CDDA2D72A (minimum petrol level fraction)",
        hash: 0x6B5A_E56C_DDA2_D72A,
        slots: 3,
    };
    /// Links a vehicle to the player's garage record (vehicle, record key) -> bool: the method of worldsmith by
    /// worldsmithh's link_record; natives-1794606036.json:2378 (unnamed: entity, int).
    pub const VEHICLE_LINK_RECORD: N = N {
        name: "_0x2EC787B5B6839B3A (vehicle link record)",
        hash: 0x2EC7_87B5_B683_9B3A,
        slots: 3,
    };
    /// Gives a vehicle the look its garage record keeps (vehicle, record key) -> bool: the method of worldsmith by
    /// worldsmithh's apply_record; natives-1794606036.json:5652 (unnamed: entity, int).
    pub const VEHICLE_APPLY_RECORD: N = N {
        name: "_0xDE70272384A816A7 (vehicle apply record)",
        hash: 0xDE70_2723_84A8_16A7,
        slots: 3,
    };
    /// natives-1794606036.json:251 (corroborated, entity) -> model hash.
    pub const GET_ENTITY_MODEL: N = N {
        name: "GET_ENTITY_MODEL",
        hash: 0x6DEF_2C9A_2589_560C,
        slots: 2,
    };
    /// natives-1794606036.json:234 (corroborated, entity) -> the driver's reference.
    pub const GET_DRIVER_OF_VEHICLE: N = N {
        name: "GET_DRIVER_OF_VEHICLE",
        hash: 0x9C81_75D8_D69C_4A3E,
        slots: 2,
    };
    /// natives-1794606036.json (corroborated, entity, bool, bool)
    pub const CLEAR_PED_TASKS_IMMEDIATELY: N = N {
        name: "CLEAR_PED_TASKS_IMMEDIATELY",
        hash: 0x834C_DF67_555C_B075,
        slots: 4,
    };
    /// natives-1794606036.json (corroborated, entity)
    pub const GET_ENTITY_CAN_BE_DAMAGED: N = N {
        name: "GET_ENTITY_CAN_BE_DAMAGED",
        hash: 0x0D0F_FA02_8A20_618C,
        slots: 2,
    };
    /// Fills the nitrous: gta6master `src/trainer_features.cpp:37` `nitro_fill` (vehicle, 1.0). The NativeDB names
    /// this hash SET_NEXT_DESIRED_MOVE_STATE (natives-1794606036.json:1022, inferred-medium): the two disagree, so
    /// the row that uses it is marked to test in game.
    pub const NITRO_FILL: N = N {
        name: "0xF8608BD96BB7A1E7 (nitrous fill)",
        hash: 0xF860_8BD9_6BB7_A1E7,
        slots: 3,
    };
    /// natives-1794606036.json:1206 (corroborated, entity, bool). fro-trainer's "Mark as owned, not stolen"
    /// (`samples/trainer/trainer.hpp:1924-1929`, MIT) calls it with false.
    pub const SET_VEHICLE_IS_STOLEN: N = N {
        name: "SET_VEHICLE_IS_STOLEN",
        hash: 0x200D_A365_93CD_037E,
        slots: 3,
    };
    /// natives-1794606036.json:708 (inferred-medium, entity)
    pub const IS_VEHICLE_STOLEN: N = N {
        name: "IS_VEHICLE_STOLEN",
        hash: 0x14E9_193C_DDCC_A2CF,
        slots: 2,
    };
    /// natives-1794606036.json:1196 (corroborated, entity, bool). fro-trainer's same row, with true.
    pub const SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER: N = N {
        name: "SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER",
        hash: 0x12C6_863A_44A5_C057,
        slots: 3,
    };
    /// natives-1794606036.json:707 (inferred-medium, entity): read only, to log whether a respray would take it.
    pub const IS_VEHICLE_SPRAYABLE: N = N {
        name: "IS_VEHICLE_SPRAYABLE",
        hash: 0x72A0_56E4_7F00_55EC,
        slots: 2,
    };
    /// natives-1794606036.json:421 (corroborated, entity); fro-trainer saw it follow SET_VEHICLE_DOORS_LOCKED
    /// (coverage.md:222, run 55).
    pub const GET_VEHICLE_DOOR_LOCK_STATUS: N = N {
        name: "GET_VEHICLE_DOOR_LOCK_STATUS",
        hash: 0xB0DB_962C_3798_02EB,
        slots: 2,
    };
    /// natives-1794606036.json:3304 (unnamed, entity, int -> int). Read only: the game's scripts use it next to the
    /// "tracker" literal (modpapi `names/script_hashes.tsv:5066`), with the part remover; taken here as the part a
    /// vehicle has in a category, as gta6master reads the nitrous category. Unconfirmed: its result is only logged
    /// and used as a part to remove.
    pub const VEHICLE_PART_IN: N = N {
        name: "_0x5F92584040AFFA8B (vehicle part in category?)",
        hash: 0x5F92_5840_40AF_FA8B,
        slots: 3,
    };
    /// natives-1794606036.json DECORATOR (guide-order-conflict, cells entity, int, bool -> bool): sets a bool
    /// decorator by its hash. Register vehicle (v0.5.1) sets the ownership decorators with it as worldsmith by
    /// worldsmithh's `garage::legitimize` does (`core/src/garage.rs`, GPL-3.0-or-later; reimplemented, not copied).
    pub const DECOR_SET_BOOL: N = N {
        name: "DECOR_SET_BOOL",
        hash: 0x64E3_C88D_01D9_1B9F,
        slots: 4,
    };
    /// natives-1794606036.json DECORATOR (corroborated, entity, int -> bool): reads a bool decorator back.
    pub const DECOR_GET_BOOL: N = N {
        name: "DECOR_GET_BOOL",
        hash: 0x8E54_4E68_210C_0E4F,
        slots: 3,
    };
    /// natives-1794606036.json DECORATOR (corroborated, entity, int -> bool): whether the entity has the decorator.
    pub const DECOR_EXIST_ON: N = N {
        name: "DECOR_EXIST_ON",
        hash: 0xCB9B_2320_262E_3240,
        slots: 3,
    };
    /// natives-1794606036.json _UNNAMED (entity, bool -> void, 66 call sites): worldsmith by worldsmithh's
    /// `legitimize` calls it with (vehicle, false) before SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER. Unnamed: logged.
    pub const VEHICLE_LEGIT_FLAG: N = N {
        name: "_0x61DEA2C9752A9062 (worldsmith's legitimize flag)",
        hash: 0x61DE_A2C9_752A_9062,
        slots: 3,
    };
    /// natives-1794606036.json:963 (corroborated, entity, bool, bool): v0.5.8, the sweep makes an ambient entity
    /// its own before deleting it (Kerosene src/game.cpp deleteEntity, MIT).
    pub const SET_ENTITY_AS_MISSION_ENTITY: N = N {
        name: "SET_ENTITY_AS_MISSION_ENTITY",
        hash: 0xF7D1_A791_23E6_3D77,
        slots: 4,
    };
    /// natives-1794606036.json:119 (corroborated, address of the reference): v0.5.8 sweep.
    pub const DELETE_PED: N = N {
        name: "DELETE_PED",
        hash: 0x066C_9A3A_33F1_0EBF,
        slots: 1,
    };
    /// natives-1794606036.json:120 (corroborated, address of the reference): v0.5.8 sweep.
    pub const DELETE_VEHICLE: N = N {
        name: "DELETE_VEHICLE",
        hash: 0x73B5_8F07_1DF5_6F62,
        slots: 1,
    };
    /// natives-1794606036.json:354 (corroborated, entity, int): v0.5.8, a vehicle's occupants go before it.
    pub const GET_PED_IN_VEHICLE_SEAT: N = N {
        name: "GET_PED_IN_VEHICLE_SEAT",
        hash: 0x8F49_AC99_44BF_22DD,
        slots: 3,
    };
    /// natives-1794606036.json:579 (corroborated, entity): v0.5.8, a player is never deleted.
    pub const IS_PED_A_PLAYER: N = N {
        name: "IS_PED_A_PLAYER",
        hash: 0x7393_4974_EDAC_B3CB,
        slots: 2,
    };
    /// natives-1794606036.json:515 (corroborated, entity): v0.5.8, a towed or attached vehicle is left alone.
    pub const IS_ENTITY_ATTACHED: N = N {
        name: "IS_ENTITY_ATTACHED",
        hash: 0x40A6_3F48_1195_29C5,
        slots: 2,
    };
    /// natives-1794606036.json:894 (corroborated, vector3, vector3, bool, bool): v0.5.8, parked-car generators off
    /// around you while Traffic is off.
    pub const SET_ALL_VEHICLE_GENERATORS_ACTIVE_IN_AREA: N = N {
        name: "SET_ALL_VEHICLE_GENERATORS_ACTIVE_IN_AREA",
        hash: 0x62AF_3F33_444E_CB04,
        slots: 6,
    };
    /// natives-1794606036.json:893 (corroborated, no args): v0.5.8, the generators back on when Traffic is.
    pub const SET_ALL_VEHICLE_GENERATORS_ACTIVE: N = N {
        name: "SET_ALL_VEHICLE_GENERATORS_ACTIVE",
        hash: 0x775F_D3DB_C2A6_9191,
        slots: 0,
    };
    /// natives-1794606036.json:418 (corroborated, entity): v0.5.8, auto repair repairs only a damaged vehicle.
    pub const GET_VEHICLE_BODY_HEALTH: N = N {
        name: "GET_VEHICLE_BODY_HEALTH",
        hash: 0x81CC_3E91_BDEE_C47A,
        slots: 2,
    };
    /// natives-1794606036.json:422 (corroborated, entity): v0.5.8 auto repair.
    pub const GET_VEHICLE_ENGINE_HEALTH: N = N {
        name: "GET_VEHICLE_ENGINE_HEALTH",
        hash: 0xBC4D_DF7E_6F24_0053,
        slots: 2,
    };
    /// natives-1794606036.json:439 (corroborated, entity): v0.5.8 auto repair.
    pub const GET_VEHICLE_PETROL_TANK_HEALTH: N = N {
        name: "GET_VEHICLE_PETROL_TANK_HEALTH",
        hash: 0x92AF_6741_E1A5_64CA,
        slots: 2,
    };
}

/// The game scripts' "tracker" literal (joaat, `names/script_hashes.tsv:5066`: 74 uses in 30 programs, next to
/// `_0x5F92584040AFFA8B` and the part remover), taken as the tracker part category.
pub const TRACKER_CATEGORY: u32 = 0x8C57_0222;
/// The "integrated_tracker" literal (joaat, `names/script_hashes.tsv:2051`: 22 uses in 14 programs, next to the part
/// remover and adder), taken as the fitted tracker part.
pub const TRACKER_PART: u32 = 0x3A40_2C7E;
/// The "advanced_tracker" item (joaat), the tracker worldsmith by worldsmithh shows as "advanced tracker in this
/// car" (`core/src/spawn.rs`, `ADVANCED_TRACKER`, GPL-3.0-or-later). Removed too from v0.4.9, in case the tracker
/// icon on a spawned car is this item and not `integrated_tracker`.
pub const ADVANCED_TRACKER: u32 = 0xBCD8_A25F;

/// The decorators Register vehicle sets (v0.5.1), as worldsmith by worldsmithh's `garage::legitimize` does for a car
/// it makes the player's (`core/src/garage.rs`, GPL-3.0-or-later; the method reimplemented, no code copied): the owned
/// decorator and `0x2819DF1C` on, `0xEFBEAB71` off. Their names are not in the NativeDB's script hash table.
pub const OWNED_DECOR: u32 = 0x05C8_8851;
pub const LEGIT_DECOR_ON: u32 = 0x2819_DF1C;
pub const LEGIT_DECOR_OFF: u32 = 0xEFBE_AB71;

/// The nitrous part and its category: gta6master `src/trainer_features.cpp:38`.
pub const NITRO_PART: u32 = 0x587B_20F4;

/// A float in a slot.
pub fn f(v: f32) -> u64 {
    u64::from(v.to_bits())
}

/// A vector as two slots (four packed floats).
pub fn v3(v: [f32; 3]) -> [u64; 2] {
    let [x, y, z] = v.map(f32::to_bits);
    [u64::from(x) | u64::from(y) << 32, u64::from(z)]
}

/// A vector out of a native's result slots.
pub fn out_v3(r: &[u64; 4]) -> [f32; 3] {
    [r[0] as u32, (r[0] >> 32) as u32, r[1] as u32].map(f32::from_bits)
}

/// A float result.
pub fn out_f(r: &[u64; 4]) -> f32 {
    f32::from_bits(r[0] as u32)
}

/// An int result.
pub fn out_i(r: &[u64; 4]) -> i32 {
    r[0] as u32 as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_pack_as_the_handlers_read_them() {
        let s = v3([1.0, -2.0, 3.5]);
        assert_eq!(out_v3(&[s[0], s[1], 0, 0]), [1.0, -2.0, 3.5]);
        assert_eq!(out_f(&[f(2.5), 0, 0, 0]), 2.5);
        assert_eq!(out_i(&[u64::from(-3i32 as u32), 0, 0, 0]), -3);
    }

    #[test]
    fn the_fixed_hashes_are_the_nativedbs() {
        // v0.3.1 called SET_PED_CAN_ARM_IK for no ragdoll and SKIP_TIME_IN_PLAYBACK_RECORDED_VEHICLE for the clean.
        assert_eq!(N::SET_PED_CAN_RAGDOLL.hash, 0xA95A_B1D5_4ED7_C88F);
        assert_eq!(N::SET_VEHICLE_DIRT_LEVEL.hash, 0x116E_A2F5_8A73_CB9F);
        // MandyMenu's SET_PLAYER_WANTED_LEVEL handler (spawn.rs:54, 0x3E91DB0) is this hash's in the NativeDB.
        assert_eq!(N::VI_RAISE_PLAYER_WANTED_LEVEL.hash, 0x88C9_7E5E_37D8_2C5F);
        // v0.5.6: the two natives Traffic / Pedestrians off hold at 0 (NativeDB json lines 895 and 6663).
        assert_eq!(
            N::SET_AMBIENT_VEHICLE_RANGE_MULTIPLIER_THIS_FRAME.hash,
            0xFA3F_F61B_2CBD_A50C
        );
        assert_eq!(
            N::SET_AMBIENT_PED_DENSITY_MULTIPLIER_THIS_FRAME.hash,
            0x1DF5_91DA_54F2_AAC0
        );
        assert_eq!(N::SET_ENTITY_HEALTH.slots, 7);
        assert_eq!(N::APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS.slots, 9);
    }
}
