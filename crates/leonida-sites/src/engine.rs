//! The title's own engine functions and globals VIper's trainer uses for what no native does (infinite stamina,
//! fast run, infinite ammo, giving weapons, the map waypoint and the ground under it, putting a spawned vehicle on the
//! ground, slow motion), at the addresses VIper's
//! `viper-layout` gives for the 1.0.2.1 executable (viper-community/viper, `crates/viper-layout/src/game.rs`,
//! GPL-3.0-or-later), each with the bytes VIper checks there.
//!
//! VIper refuses any other build. Here a site is taken:
//! 1. at VIper's address when VIper's own bytes are there (for VIper's short read sites only in VIper's build);
//! 2. else, for a site whose pattern has [`STRONG`] fixed bytes or more, wherever that pattern is in the code
//!    exactly once (the same function moved in another build);
//! 3. else not at all: its features are dimmed and the log says which site and why.
//!
//! A global is read from the `mov rax, [rip + X]` of its read site, not taken from VIper's numbers.

use crate::pattern::Pattern;

/// VIper's build of the title: the executable's `TimeDateStamp` and size.
pub const VIPER_TIMESTAMP: u32 = 0x6AF7_83D4;
pub const VIPER_SIZE: u32 = 0x0B06_D000;

/// Fixed bytes a pattern needs before it is looked for anywhere but VIper's address.
pub const STRONG: usize = 20;

/// What GHST needs of VIper's layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Engine {
    /// `void Ped_SetConfigFlag(CPed*, u32 flag, u8 on)`.
    PedSetConfigFlag,
    /// `bool Ped_HasInfiniteStamina(CPed*)`.
    PedInfiniteStamina,
    /// `PlayerComponent* (u32 entity id)`: the sprint multiplier at [`RUN_MULTIPLIER`].
    PedComponent51,
    /// `PedComponent15* (CPed*)`: flags at [`COMP15_FLAGS`].
    PedComponent15,
    /// `Inventory* (u32 entity id)`.
    InventoryGet,
    /// `void (Inventory* + QUERY, u8 on)`.
    InvSetInfiniteClip,
    InvSetInfiniteAmmo,
    /// `ItemRecord* ItemDef_Find(registry, u32 hash)`.
    ItemDefFind,
    /// Global: the item registry (from its read site).
    ItemDefRegistry,
    /// `void Inventory_AddWeapon(Inventory* + QUERY, u32* txn, request*, callback*)`.
    InvAddWeapon,
    /// Global: the waypoint manager (from its read site).
    WaypointMgr,
    /// `f32 HeightMap_Height(f32 x, f32 y)`: 0 while not loaded.
    HeightmapHeight,
    /// `void TimeScale_Set(f32 0.05..=1.0)`.
    TimeScaleSet,
    /// Global: the local player's `CPed*` (from `FindPlayerPed`).
    LocalPlayerPed,
    /// The cheat input function (`Cheat_ProcessPadInput`), whose call `hook.rs` sends to the trainer.
    CheatProcessPadInput,
    /// `CVehicle* (u32 entity id)`: a vehicle by its entity id, generation-checked.
    VehicleFromId,
    /// `void Vehicle_RequestFix(CVehicle*)`: the game's own full repair, applied next frame.
    VehicleRequestFix,
    /// `PhysicsComp* (u32 entity id)`.
    PhysicsComponent,
    /// `void (PhysicsComp*, const float4* velocity)`: m/s, world axes.
    PhysicsSetVelocity,
    /// Global: the vehicle pool (from `VehicleFromEntityId`'s `mov rdx, [rip + X]`; the [`pool`] layout).
    VehiclePool,
    /// `bool GetGroundZAndNormal(const float4* pos (16-aligned), f32* z, float4* normal)`: a downward probe against
    /// loaded collision, from `pos`.
    GroundZ,
    /// `void RequestCollisionAt(const float4* pos (16-aligned))`: a one-shot collision request, repeated while waiting.
    CollisionRequestAt,
    /// `void Vehicle_PlaceOnGroundProperly(CVehicle*)`: the vehicle settled on its wheels on the ground.
    VehiclePlaceOnGround,
    /// `void CEntity::SetPosition(CEntity*, const float4*, u8 world, u8 physics, u8 warp)` (peds use it), and
    /// the vehicles' override (moves the vehicle with whoever is in it): reached through [`VT_SET_POSITION`] and only
    /// called when that slot holds one of them.
    EntitySetPosition,
    VehicleSetPosition,
    /// Global: the ped pool (from `PedFromEntityId`'s `mov rdx, [rip + X]`).
    PedPool,
    /// Global: the object pool (from its read site).
    ObjectPool,
    /// `void Vehicle_Delete(CVehicle*, u32 0)`.
    VehicleDelete,
    /// `void Ped_Delete(CPed*, u8 0)`.
    PedDelete,
    /// `bool Ped_CanBeDeleted(CPed*, u8 x6)`.
    PedCanBeDeleted,
    /// `bool Vehicle_NonrandomOccupant(u32 entity id)`.
    VehicleNonrandomOccupant,
    /// `void* Entity_ScriptOwner(CEntity*)`.
    EntityScriptOwner,
    /// `void PedParams_Init(params*, const u32* model_id, const float[16] matrix)`.
    PedParamsInit,
    /// `CPed* CreatePedFromParams(params*)`.
    CreatePedFromParams,
    /// `void CPed_PostScriptCreate(CPed*, int 0, bool 0)`.
    PedPostCreate,
    /// `void StreamingRef_Release(void* obj, void** ref)`.
    StreamingRefRelease,
    /// Global: default script owner id (from `PedPostCreate`'s `mov edx, [rip + X]`).
    ScriptOwnerDefault,
    /// `CObject* Object_CreateAt(u64 hash, const float4 matrix[4], u32 enabled, u32 owner)`.
    ObjectCreateAt,
    /// `Archetype* GetArchetypeFromHash(u64 hash, u32* id, u8)`.
    GetArchetypeFromHash,
    /// `u8 HasModelLoaded(u32 model_id)`.
    HasModelLoaded,
    /// Global: script thread table pointer (from its read site).
    ScriptThreads,
    /// Global: `u16` script thread count (from the same read site).
    ScriptThreadCount,
    /// Global: anim scene manager (from its read site).
    AnimSceneManager,
    /// Global: anim scene manager reader lock (from its read site).
    AnimSceneManagerLock,
    /// `u8 AnimScene_CanSkip(const SceneRef*)`.
    AnimSceneCanSkip,
    /// `void AnimScene_Skip(const SceneRef*)`.
    AnimSceneSkip,
    /// `void ReadLock_Enter(void** guard, Lock*)`.
    ReadLockEnter,
    /// `void ReadLock_Leave(Lock*)`.
    ReadLockLeave,
    /// `void Entity_MakeScriptRef(CEntity* obj, ScriptRef* out, int cells)` (2 cells): the 16-byte script reference
    /// natives take for an engine object (modpapi/scripthook-vi `src/games/gta6/vi_ecs.h:14`, 0x1402A6520).
    EntityMakeRef,
    /// `void Ped_SetDamageMultiplier(CPed*, int type, float mult)` (`mult` in xmm2): stores one of the 19 damage
    /// multipliers of a ped; below 1e-6 the damage is dropped. VIper's `PED_SET_DAMAGE_MULTIPLIER`.
    PedSetDamageMultiplier,
    // v0.5.3, for the ghost preview: VIper's direct vehicle creation (`viper-rt` `engine::create_vehicle` and the
    // world insert of `add_entity_to_world_and_wake`; no physics wake, the ghost stays frozen), which needs a loaded model and never touches the vehicle cheat's slot.
    /// `VehicleCreateParams::VehicleCreateParams(params*)`.
    VehParamsCtor,
    /// `CVehicle* CreateVehicleFromParams(params*)`: the synchronous creation vehicle population uses.
    CreateVehicleFromParams,
    /// `bool World_RegisterNewEntity(manager, entity, params*, int slot)` (-1: allocate).
    WorldRegisterNewEntity,
    /// Global: the world entity manager (from `WORLD_MANAGER_READ`'s `mov rcx, [rip + X]`).
    WorldEntityManager,
    /// `u64 World_Add(CEntity*, u32 location, u8, u8 skip_notify)`. Its location is [`Engine::ScriptOwnerDefault`]'s
    /// global, which is VIper's `WORLD_DEFAULT_LOCATION` (both 0x0AB45DF0).
    WorldAdd,
    /// Global: the vehicle creation counter (`mov eax, [rip + X]` in the script vehicle creator).
    VehicleCounter,
    /// Destructor of the params' sub-object (a `jmp` thunk).
    VehParamsSubDtor,
    /// Releases the params' resource pointer (null-safe).
    VehParamsRelease,
    /// The game heap's free (a `jmp` thunk).
    GameFree,
}

pub const DAMAGE_TYPES: i32 = 19;
pub const ENGINE: usize = Engine::GameFree as usize + 1;

/// An entity's physics instance (0 until the world entity manager attaches it).
pub const ENTITY_PHYSICS_INST: usize = 0x38;

/// `VehicleCreateParams`, filled as the game's script vehicle creator fills it (VIper's `vehicle_params`).
pub mod vehicle_params {
    pub const SIZE: usize = 0x800;
    /// How long a registered params block is kept before it is cleaned up (ms).
    pub const KEEP_MS: u64 = 3000;
    pub const MODEL_ID: usize = 0x630;
    pub const KIND: usize = 0x634;
    pub const KIND_VALUE: u64 = 0x0000_0007_0000_0005;
    pub const ENTITY_TYPE: usize = 0x644;
    pub const ENTITY_TYPE_VALUE: u16 = 6;
    /// Four float4 rows: right, forward, up, position.
    pub const MATRIX: usize = 0x650;
    pub const COUNTER: usize = 0x2D0;
    pub const HAS_VARIATION: usize = 0x129;
    /// The script creator's other defaults, after the constructor: (offset, value, bytes).
    pub const DEFAULTS: &[(usize, u32, usize)] = &[
        (0x730, 0x10, 2),
        (0x691, 1, 1),
        (0x693, 0, 1),
        (0x694, 0, 1),
        (0x696, 1, 1),
        (0x6E0, 6, 1),
        (0x2D8, u32::MAX, 4),
        (0x2DC, 0, 4),
        (0x098, 0, 4),
        (0x09D, 0, 1),
        (0x6C4, 0, 1),
        (0x6C6, 1, 1),
        (0x120, 0, 4),
        (0x0D8, 0, 4),
        (0x0DC, 0, 4),
        (0x6D6, 0, 1),
        (0x6D8, 0, 4),
        (0x6D7, 0, 1),
        (0x695, 1, 1),
        (0x277, 1, 1),
    ];
    pub const SUB_OBJECT: usize = 0x280;
    pub const SUB_OBJECT_TAG: usize = 0xD0;
    pub const SUB_OBJECT_TAG_VALUE: u64 = 0x16;
    pub const BUFFER_A_TAG: usize = 0x158;
    pub const BUFFER_A_TAG_VALUE: u64 = 0x10;
    pub const BUFFER_A_LEN: usize = 0x144;
    pub const BUFFER_A_CAP: usize = 0x140;
    pub const BUFFER_A: usize = 0x148;
    pub const RESOURCE: usize = 0x130;
    pub const BUFFER_B_LEN: usize = 0xCC;
    pub const BUFFER_B: usize = 0xD0;
}

/// Where the hooked call is: 12 bytes before the cheat input function (`call +7; mov al, 1; add rsp, 28h; ret`).
pub const HOOK_CALL_BEFORE_PAD_INPUT: usize = 12;

// VIper's constants for these functions (`viper-layout`).
pub const CONFIG_FLAG_INFINITE_STAMINA: u32 = 540;
pub const RUN_MULTIPLIER: usize = 0x1C0;
pub const RUN_MULTIPLIER_MAX: f32 = 2.0;
/// In [`Engine::PedComponent51`]: the ped's in-vehicle info, whose flags (bit [`IN_VEHICLE`]) and vehicle id.
pub const PED_VEHICLE_INFO: usize = 0x1080;
pub const VEHICLE_INFO_FLAGS: usize = 180;
pub const IN_VEHICLE: u8 = 2;
pub const VEHICLE_INFO_VEHICLE_ID: usize = 248;
/// An entity's id and its forward axis (a float4).
pub const ENTITY_ID: usize = 0x9C;
pub const ENTITY_FORWARD: usize = 0x50;
/// In [`Engine::TimeScaleSet`]: `cmp byte [rip + X], 0` (X: time warping is owned by the game now) from byte 9,
/// its displacement at 11 and its end at 16.
pub const TIME_WARP_BLOCKED_DISP: (usize, usize) = (11, 16);
pub const COMP15_FLAGS: usize = 0x15D4;
pub const COMP15_INFINITE_CLIP: u32 = 0x800;
pub const ITEMDEF_REC_TYPE: usize = 0x10;
pub const ITEM_TYPE_WEAPON: u32 = 0xE68A_4A98;
pub mod inventory {
    pub const QUERY: usize = 0x190;
    pub const GIVE_REQ_SIZE: usize = 0x88;
    pub const GIVE_WEAPON_HASH: usize = 0x64;
    pub const GIVE_REASON: usize = 0x70;
    pub const GIVE_AMMO: usize = 0x74;
    pub const GIVE_SLOT_HINT: usize = 0x78;
    pub const SLOT_NONE: u32 = 0xA121_2100;
    pub const REASON_PICKUP: u32 = 0xBC93_F7C8;
    pub const CALLBACK_SIZE: usize = 0x70;
}
/// An entity's archetype (whose 64-bit model hash is at [`ARCHETYPE_MODEL_HASH`]), its packed position
/// (`f32 x rem, f32 y rem, f32 z, i16 cell x, i16 cell y`; world = rem + [`POSITION_CELL`] * cell), its world slot
/// (`(slot & 0xFFFE) == 0x7FFE`: not in the world yet) and the vtable slot of its position setter.
pub const ENTITY_ARCHETYPE: usize = 0x20;
pub const ARCHETYPE_MODEL_HASH: usize = 0x60;
pub const ENTITY_POSITION: usize = 0x70;
pub const POSITION_CELL: f32 = 32.0;
pub const ENTITY_WORLD_SLOT: usize = 0xA4;
pub const VT_SET_POSITION: usize = 0x178;

/// Packed population type in an entity (`>> 18 & 0xF`); 1..=5 are ambient.
pub const ENTITY_POPULATION: usize = 0xE8;
/// An entity's drawable pointer (0 while it has none).
pub const ENTITY_DRAWABLE: usize = 0x28;

pub mod archetype {
    pub const INVALID_MODEL_ID: u32 = 0x3F_FFFF;
    pub const MODEL_TYPE: usize = 153;
    pub const MODEL_TYPE_MASK: u8 = 7;
    pub const TYPE_PED: u8 = 6;
    pub const TYPE_VEHICLE: u8 = 5;
}

/// Ped creation params, as VIper fills them (`viper-layout` `ped_params`).
pub mod ped_params {
    pub const SIZE: usize = 0x400;
    pub const KIND: usize = 0x00;
    pub const KIND_VALUE: u16 = 1;
    pub const SOURCE: usize = 0x04;
    pub const SOURCE_VALUE: u32 = 7;
    pub const ENTITY_TYPE: usize = 0x08;
    pub const ENTITY_TYPE_VALUE: u16 = 6;
    pub const FLAG_60: usize = 0x60;
    pub const FLAG_64: usize = 0x64;
    pub const FLAG_69: usize = 0x69;
    pub const RELEASE_OBJ: usize = 0x110;
    pub const RELEASE_OBJ_VT_SLOT: usize = 0x10;
    pub const REF: usize = 0x130;
}

/// A running script thread and its program, as VIper reads them.
pub mod script_thread {
    pub const PROGRAM: usize = 624;
    pub const STATICS: usize = 704;
    pub const NAME_HASH: usize = 0x2B8;
    pub const STATE: usize = 836;
    pub const STATE_LIVE_MIN: u8 = 1;
    pub const STATE_LIVE_MAX: u8 = 3;
    pub const ID: usize = 840;
    pub const PROGRAM_HASH: usize = 16;
    pub const PROGRAM_CODE: usize = 232;
    pub const PROGRAM_CODE_LEN: usize = 0xF8;
    pub const PROGRAM_STATICS_SIZE: usize = 280;
    pub const PROGRAM_IMPORT_COUNT: usize = 324;
    pub const PROGRAM_IMPORTS: usize = 328;
    pub const PROGRAM_IMPORT_STRIDE: usize = 24;
}

/// Animated-scene manager and scene fields, as VIper reads them.
pub mod anim_scene {
    pub const MGR_GROUP_COUNT: usize = 0x08;
    pub const MGR_GROUPS: usize = 0x10;
    pub const MGR_GROUP_SIZE: usize = 272;
    pub const REF_ID: usize = 8;
    pub const DEFINITION: usize = 0x08;
    pub const NAME_HASH: usize = 0x5C;
    pub const KIND: usize = 0x78;
    pub const STATE: usize = 0x43C;
    pub const TIME: usize = 0x460;
    pub const DURATION: usize = 0x480;
    pub const FLAGS_496: usize = 0x496;
    pub const SKIPPABLE_BY_SCRIPT: u8 = 0x20;
    pub const WAS_SKIPPED: u8 = 0x40;
    pub const DEF_FLAGS: usize = 0x158;
    pub const DEF_SKIPPABLE: u8 = 4;
    pub const DEF_CUTSCENE: u8 = 0x40;
    pub const STATE_STARTING: u32 = 6;
    pub const STATE_PLAYING: u32 = 8;
}

/// An entity pool: storage, stride and capacity; `u32 flags[capacity]`, a slot live when `(live_mask & !flags[i]) == 0`.
pub mod pool {
    pub const STORAGE: usize = 0x00;
    pub const STRIDE: usize = 0x08;
    pub const CAPACITY: usize = 0x0C;
    pub const FLAGS: usize = 0x28;
    pub const LIVE_MASK: usize = 0x30;
}
pub mod waypoint {
    /// The map waypoint's place in VIper's build (`0x6AF783D4`), an image RVA: f32 x, y, then the ground z under it;
    /// (0, 0) until one is placed, and the last one placed after it is cleared. Found by memory diffs in
    /// KillianG/gta6-mod-sdk (MIT), `docs/build-6AF783D4.md`, "Map waypoint", used by its cheat menu's teleport.
    pub const MAP_PLACE_RVA: usize = 0x076C_FCE0;
    pub const BLIP: usize = 0x08;
    pub const SET_FLAG: usize = 0x2E;
    pub const X: usize = 0x14;
    pub const Y: usize = 0x18;
}

/// One of VIper's sites.
pub struct EngineSite {
    pub site: Engine,
    /// VIper's name for it.
    pub viper: &'static str,
    pub rva: u32,
    /// VIper's bytes at `rva`.
    pub bytes: &'static str,
    /// The same with the displacements `??`, to look for elsewhere.
    pub pattern: &'static str,
    /// For a global: where the displacement is and where the instruction ends.
    pub global: Option<(usize, usize)>,
}

const fn site(
    site: Engine,
    viper: &'static str,
    rva: u32,
    bytes: &'static str,
    pattern: &'static str,
) -> EngineSite {
    EngineSite {
        site,
        viper,
        rva,
        bytes,
        pattern,
        global: None,
    }
}

pub const ENGINE_SITES: [EngineSite; ENGINE] = [
    site(
        Engine::PedSetConfigFlag,
        "PED_SET_CONFIG_FLAG",
        0x0126_7370,
        "56 57 55 53 48 83 EC 28 8B A9 9C 00 00 00 48 89 CF 44 89 C3 89 D6 89 E9",
        "56 57 55 53 48 83 EC 28 8B A9 9C 00 00 00 48 89 CF 44 89 C3 89 D6 89 E9",
    ),
    site(
        Engine::PedInfiniteStamina,
        "PED_INFINITE_STAMINA",
        0x0197_1320,
        "48 83 EC 28 48 83 E1 F0 8B 89 9C 00 00 00 E8 4D 4F 58 03 48 85 C0 74 18",
        "48 83 EC 28 48 83 E1 F0 8B 89 9C 00 00 00 E8 ?? ?? ?? ?? 48 85 C0 74 18",
    ),
    site(
        Engine::PedComponent51,
        "PED_COMPONENT_51",
        0x04DA_6540,
        "89 C8 25 00 00 3E 00 3D 00 00 06 00 75 3A",
        "89 C8 25 00 00 3E 00 3D 00 00 06 00 75 3A",
    ),
    site(
        Engine::PedComponent15,
        "PED_COMPONENT_15",
        0x052D_A260,
        "56 48 83 EC 50 48 89 CE 8B 89 9C 00 00 00 E8 3D 15 C0 FF 48 85 C0 74 06",
        "56 48 83 EC 50 48 89 CE 8B 89 9C 00 00 00 E8 ?? ?? ?? ?? 48 85 C0 74 06",
    ),
    site(
        Engine::InventoryGet,
        "INVENTORY_GET",
        0x050A_B0D0,
        "48 83 EC 28 E8 17 00 00 00 48 85 C0 74 09 48 8B",
        "48 83 EC 28 E8 17 00 00 00 48 85 C0 74 09 48 8B",
    ),
    site(
        Engine::InvSetInfiniteClip,
        "INV_SET_INFINITE_CLIP",
        0x02EE_5150,
        "8A 81 BE 02 00 00 24 FE 08 D0 88 81 BE 02 00 00 C3",
        "8A 81 BE 02 00 00 24 FE 08 D0 88 81 BE 02 00 00 C3",
    ),
    site(
        Engine::InvSetInfiniteAmmo,
        "INV_SET_INFINITE_AMMO",
        0x01DB_4130,
        "8A 81 BD 02 00 00 F6 D2 C0 E2 04 80 CA 0F 0F B6 D2 D0 C0 41 89 C0 41 80",
        "8A 81 BD 02 00 00 F6 D2 C0 E2 04 80 CA 0F 0F B6 D2 D0 C0 41 89 C0 41 80",
    ),
    site(
        Engine::ItemDefFind,
        "ITEMDEF_FIND",
        0x00B1_ED80,
        "56 57 48 83 EC 28 89 D6 48 89 CF E8 80 FB E1 FF",
        "56 57 48 83 EC 28 89 D6 48 89 CF E8 ?? ?? ?? ??",
    ),
    EngineSite {
        site: Engine::ItemDefRegistry,
        viper: "ITEMDEF_REGISTRY_READ",
        rva: 0x0333_9ED9,
        bytes: "48 8B 05 C0 D6 87 07",
        pattern: "48 8B 05 ?? ?? ?? ??",
        global: Some((3, 7)),
    },
    site(
        Engine::InvAddWeapon,
        "INV_ADD_WEAPON",
        0x02EE_4C60,
        "41 57 41 56 41 55 41 54 56 57 55 53 48 81 EC D8",
        "41 57 41 56 41 55 41 54 56 57 55 53 48 81 EC D8",
    ),
    EngineSite {
        site: Engine::WaypointMgr,
        viper: "WAYPOINT_MGR_READ",
        rva: 0x00D8_A760,
        bytes: "48 8B 05 01 1B 77 06 C3",
        pattern: "48 8B 05 ?? ?? ?? ?? C3",
        global: Some((3, 7)),
    },
    site(
        Engine::HeightmapHeight,
        "HEIGHTMAP_HEIGHT",
        0x04E7_8810,
        "56 57 53 48 81 EC 80 00 00 00 C5 78 29 54 24 70 C5 78 29 4C 24 60 C5 78",
        "56 57 53 48 81 EC 80 00 00 00 C5 78 29 54 24 70 C5 78 29 4C 24 60 C5 78",
    ),
    site(
        Engine::TimeScaleSet,
        "TIME_SCALE_SET",
        0x03E9_57B0,
        "48 83 EC 18 C5 F8 29 34 24 80 3D B8 2A A6 05 00 75 7B C5 FA 11 05 2A 31",
        "48 83 EC 18 C5 F8 29 34 24 80 3D ?? ?? ?? ?? 00 75 7B C5 FA 11 05 ?? ??",
    ),
    EngineSite {
        site: Engine::LocalPlayerPed,
        viper: "FIND_PLAYER_PED",
        rva: 0x004B_0330,
        bytes: "84 C9 75 08 48 8B 05 FD 6A 6A 0A C3",
        pattern: "84 C9 75 08 48 8B 05 ?? ?? ?? ?? C3",
        global: Some((7, 11)),
    },
    site(
        Engine::CheatProcessPadInput,
        "CHEAT_PROCESS_PAD_INPUT",
        0x01BA_E8B0,
        "56 57 53 48 83 EC 30 8B 35 93 56 E0 08 B1 01 83 CE 08 E8 49 EA 40 03",
        "56 57 53 48 83 EC 30 8B 35 ?? ?? ?? ?? B1 01 83 CE 08 E8 ?? ?? ?? ??",
    ),
    site(
        Engine::VehicleFromId,
        "VEHICLE_FROM_ID",
        0x00BC_0170,
        "81 F9 FF FF 01 00 75 03 31 C0 C3 48 8B 15 46 E7 FF 09",
        "81 F9 FF FF 01 00 75 03 31 C0 C3 48 8B 15 ?? ?? ?? ??",
    ),
    site(
        Engine::VehicleRequestFix,
        "VEHICLE_REQUEST_FIX",
        0x01D1_B1C0,
        "56 48 83 EC 20 48 89 CE 8B 89 9C 00 00 00 E8 6D E4 32 03 48 85 C0 74 08",
        "56 48 83 EC 20 48 89 CE 8B 89 9C 00 00 00 E8 ?? ?? ?? ?? 48 85 C0 74 08",
    ),
    site(
        Engine::PhysicsComponent,
        "PHYSICS_COMPONENT",
        0x050B_B780,
        "B8 11 05 00 00 48 8D 15 24 3C B0 05 C4 E2 78 F7 C1 4C 69 C0 38 02 00 00",
        "B8 11 05 00 00 48 8D 15 ?? ?? ?? ?? C4 E2 78 F7 C1 4C 69 C0 38 02 00 00",
    ),
    site(
        Engine::PhysicsSetVelocity,
        "PHYSICS_SET_VELOCITY",
        0x001E_3B80,
        "56 57 48 83 EC 48 48 8B 41 08 48 89 CE 48 89 D7 48 83 E0 F0 48 8B 48 38",
        "56 57 48 83 EC 48 48 8B 41 08 48 89 CE 48 89 D7 48 83 E0 F0 48 8B 48 38",
    ),
    EngineSite {
        site: Engine::VehiclePool,
        viper: "VEHICLE_FROM_ID (VEHICLE_POOL)",
        rva: 0x00BC_0170,
        bytes: "81 F9 FF FF 01 00 75 03 31 C0 C3 48 8B 15 46 E7 FF 09",
        pattern: "81 F9 FF FF 01 00 75 03 31 C0 C3 48 8B 15 ?? ?? ?? ??",
        global: Some((14, 18)),
    },
    site(
        Engine::GroundZ,
        "GROUND_Z",
        0x019A_FE80,
        "56 57 48 83 EC 38 C5 F8 28 01 C4 E2 79 18 0D B9 70 61 04 C4 E2 79 18 15",
        "56 57 48 83 EC 38 C5 F8 28 01 C4 E2 79 18 0D ?? ?? ?? ?? C4 E2 79 18 15",
    ),
    site(
        Engine::CollisionRequestAt,
        "COLLISION_REQUEST_AT",
        0x0446_BD00,
        "48 89 CA 48 8D 0D E6 BB 98 05 E9 D1 FC 7A FC CC",
        "48 89 CA 48 8D 0D ?? ?? ?? ?? E9 ?? ?? ?? ?? CC",
    ),
    site(
        Engine::VehiclePlaceOnGround,
        "VEHICLE_PLACE_ON_GROUND",
        0x01CC_8570,
        "56 53 48 81 EC 18 01 00 00 C5 FA 10 05 57 E9 2F 04 C5 FB 10 0D 37 16 49",
        "56 53 48 81 EC 18 01 00 00 C5 FA 10 05 ?? ?? ?? ?? C5 FB 10 0D ?? ?? ??",
    ),
    site(
        Engine::EntitySetPosition,
        "ENTITY_SET_POSITION",
        0x052A_E150,
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 58 40 8A AC 24 C0 00 00 00",
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 58 40 8A AC 24 C0 00 00 00",
    ),
    site(
        Engine::VehicleSetPosition,
        "VEHICLE_SET_POSITION",
        0x01A5_7430,
        "56 57 53 48 81 EC 90 00 00 00 8A 9C 24 D0 00 00 00 44 88 44 24 30 44 88",
        "56 57 53 48 81 EC 90 00 00 00 8A 9C 24 D0 00 00 00 44 88 44 24 30 44 88",
    ),
    EngineSite {
        site: Engine::PedPool,
        viper: "PED_FROM_ID (PED_POOL)",
        rva: 0x0082_65C0,
        bytes: "48 8B 15 51 03 39 0A 89 C8 25 FF FF 01 00 0F AF 42 08 48 03 02 C3",
        pattern: "48 8B 15 ?? ?? ?? ?? 89 C8 25 FF FF 01 00 0F AF 42 08 48 03 02 C3",
        global: Some((3, 7)),
    },
    EngineSite {
        site: Engine::ObjectPool,
        viper: "OBJECT_POOL_READ",
        rva: 0x01D3_2E49,
        bytes: "48 8B 05 98 B4 E8 08",
        pattern: "48 8B 05 ?? ?? ?? ??",
        global: Some((3, 7)),
    },
    site(
        Engine::VehicleDelete,
        "VEHICLE_DELETE",
        0x009E_A7E0,
        "56 48 83 EC 20 48 89 CE 8B 89 9C 00 00 00 E8 4D BB 3C 04 48 85 C0 74 12",
        "56 48 83 EC 20 48 89 CE 8B 89 9C 00 00 00 E8 ?? ?? ?? ?? 48 85 C0 74 12",
    ),
    site(
        Engine::PedDelete,
        "PED_DELETE",
        0x0124_D700,
        "56 48 83 EC 20 48 89 CE 48 85 C9 74 08 48 89 F1 E8 BB 87 25 01 48 85 F6",
        "56 48 83 EC 20 48 89 CE 48 85 C9 74 08 48 89 F1 E8 ?? ?? ?? ?? 48 85 F6",
    ),
    site(
        Engine::PedCanBeDeleted,
        "PED_CAN_BE_DELETED",
        0x004C_8910,
        "48 83 EC 28 C5 F9 6E C2 44 8A 5C 24 50 8A 44 24 60 44 8A 54 24 58 48 8D",
        "48 83 EC 28 C5 F9 6E C2 44 8A 5C 24 50 8A 44 24 60 44 8A 54 24 58 48 8D",
    ),
    site(
        Engine::VehicleNonrandomOccupant,
        "VEHICLE_NONRANDOM_OCCUPANT",
        0x002F_AE00,
        "41 56 56 57 55 53 48 83 EC 20 E8 71 89 BB 04 31 FF 48 85 C0 74 45 48 8B",
        "41 56 56 57 55 53 48 83 EC 20 E8 ?? ?? ?? ?? 31 FF 48 85 C0 74 45 48 8B",
    ),
    site(
        Engine::EntityScriptOwner,
        "ENTITY_SCRIPT_OWNER",
        0x00B8_2E60,
        "48 83 EC 28 E8 37 91 2B 04 8B 15 CD 09 F6 09 48 89 C1 E8 B9 C5 30 04 48",
        "48 83 EC 28 E8 ?? ?? ?? ?? 8B 15 ?? ?? ?? ?? 48 89 C1 E8 ?? ?? ?? ?? 48",
    ),
    site(
        Engine::PedParamsInit,
        "PED_PARAMS_INIT",
        0x009A_C2E0,
        "56 57 48 83 EC 38 C5 F8 29 74 24 20 31 FF 48 89 CE 66 89 39 89 79 04 C6",
        "56 57 48 83 EC 38 C5 F8 29 74 24 20 31 FF 48 89 CE 66 89 39 89 79 04 C6",
    ),
    site(
        Engine::CreatePedFromParams,
        "CREATE_PED_FROM_PARAMS",
        0x03B6_A750,
        "56 57 53 48 83 EC 30 80 79 08 22 48 89 CE 75 4A 83 7E 54 00 48 8D 7E 54",
        "56 57 53 48 83 EC 30 80 79 08 22 48 89 CE 75 4A 83 7E 54 00 48 8D 7E 54",
    ),
    site(
        Engine::PedPostCreate,
        "PED_POST_CREATE",
        0x0128_AC60,
        "56 53 48 83 EC 58 44 89 C3 41 89 D0 8B 15 7E B1 8B 09 31 C0 45 31 C9 48",
        "56 53 48 83 EC 58 44 89 C3 41 89 D0 8B 15 ?? ?? ?? ?? 31 C0 45 31 C9 48",
    ),
    site(
        Engine::StreamingRefRelease,
        "STREAMING_REF_RELEASE",
        0x050C_B0E0,
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 28 48 89 CF 48 8D 0D 56 42",
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 28 48 89 CF 48 8D 0D ?? ??",
    ),
    EngineSite {
        site: Engine::ScriptOwnerDefault,
        viper: "SCRIPT_OWNER_DEFAULT (PED_POST_CREATE)",
        rva: 0x0128_AC60,
        bytes: "56 53 48 83 EC 58 44 89 C3 41 89 D0 8B 15 7E B1 8B 09 31 C0 45 31 C9 48",
        pattern: "56 53 48 83 EC 58 44 89 C3 41 89 D0 8B 15 ?? ?? ?? ?? 31 C0 45 31 C9 48",
        global: Some((14, 18)),
    },
    site(
        Engine::ObjectCreateAt,
        "OBJECT_CREATE_AT",
        0x024E_6B90,
        "41 56 56 57 53 48 81 EC D8 00 00 00 4C 8D 74 24 2C 44 89 C3 48 89 D7 45",
        "41 56 56 57 53 48 81 EC D8 00 00 00 4C 8D 74 24 2C 44 89 C3 48 89 D7 45",
    ),
    site(
        Engine::GetArchetypeFromHash,
        "GET_ARCHETYPE_FROM_HASH",
        0x000B_F810,
        "56 57 55 53 48 85 C9 74 4B 44 8B 15 B4 64 61 07",
        "56 57 55 53 48 85 C9 74 4B 44 8B 15 ?? ?? ?? ??",
    ),
    site(
        Engine::HasModelLoaded,
        "HAS_MODEL_LOADED",
        0x04F1_6110,
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 28 89 CD 81 E5 FF FF 3F 00",
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 28 89 CD 81 E5 FF FF 3F 00",
    ),
    EngineSite {
        site: Engine::ScriptThreads,
        viper: "SCRIPT_THREADS_READ",
        rva: 0x029D_5EBC,
        bytes: "48 8B 0D 95 19 42 07 31 D2 4C 8B 04",
        pattern: "48 8B 0D ?? ?? ?? ?? 31 D2 4C 8B 04",
        global: Some((3, 7)),
    },
    EngineSite {
        site: Engine::ScriptThreadCount,
        viper: "SCRIPT_THREAD_COUNT_READ",
        rva: 0x029D_5EB0,
        bytes: "0F B7 05 A9 19 42 07 48 85 C0 74 27 48 8B 0D 95 19 42 07 31 D2 4C 8B 04",
        pattern: "0F B7 05 ?? ?? ?? ?? 48 85 C0 74 27 48 8B 0D ?? ?? ?? ?? 31 D2 4C 8B 04",
        global: Some((3, 7)),
    },
    EngineSite {
        site: Engine::AnimSceneManager,
        viper: "ANIM_SCENE_MANAGER_READ",
        rva: 0x0315_6012,
        bytes: "48 8B 0D AF 6A 89 07",
        pattern: "48 8B 0D ?? ?? ?? ??",
        global: Some((3, 7)),
    },
    EngineSite {
        site: Engine::AnimSceneManagerLock,
        viper: "ANIM_SCENE_MANAGER_LOCK_READ",
        rva: 0x0315_6001,
        bytes: "48 8D 15 10 D0 EA 04",
        pattern: "48 8D 15 ?? ?? ?? ??",
        global: Some((3, 7)),
    },
    site(
        Engine::AnimSceneCanSkip,
        "ANIM_SCENE_CAN_SKIP",
        0x0316_0340,
        "56 57 53 48 83 EC 30 83 79 08 00 74 5E 8B 51 08 48 8D 74 24 28 41 B0 01",
        "56 57 53 48 83 EC 30 83 79 08 00 74 5E 8B 51 08 48 8D 74 24 28 41 B0 01",
    ),
    site(
        Engine::AnimSceneSkip,
        "ANIM_SCENE_SKIP",
        0x0316_02A0,
        "56 57 48 83 EC 28 83 79 08 00 0F 84 86 00 00 00 8B 51 08 48 8D 74 24 20",
        "56 57 48 83 EC 28 83 79 08 00 0F 84 86 00 00 00 8B 51 08 48 8D 74 24 20",
    ),
    site(
        Engine::ReadLockEnter,
        "READ_LOCK_ENTER",
        0x0034_7FD0,
        "41 57 41 56 41 55 41 54 56 57 53 48 83 EC 30 48 89 11 48 89 D7 48 89 CE",
        "41 57 41 56 41 55 41 54 56 57 53 48 83 EC 30 48 89 11 48 89 D7 48 89 CE",
    ),
    site(
        Engine::ReadLockLeave,
        "READ_LOCK_LEAVE",
        0x002C_59F0,
        "41 57 41 56 56 57 55 53 48 83 EC 28 48 8B 79 18 65 48 8B 04 25 58 00 00",
        "41 57 41 56 56 57 55 53 48 83 EC 28 48 8B 79 18 65 48 8B 04 25 58 00 00",
    ),
    // Not VIper's: the pattern is modpapi/scripthook-vi's for 0x1402A6520 (`src/games/gta6/gta6_profile.cpp:283`),
    // with its two jump displacements as `??`. The "bytes" have 00 there, so the site is taken by the pattern.
    site(
        Engine::EntityMakeRef,
        "ENTITY_MAKE_SCRIPT_REF",
        0x002A_6520,
        "41 56 56 57 53 48 83 EC 38 C5 F8 57 C0 48 89 D6 48 89 CF C5 F8 29 44 24 20 41 83 F8 02 74 00 41 83 F8 01 75 00 48 89 F9 E8",
        "41 56 56 57 53 48 83 EC 38 C5 F8 57 C0 48 89 D6 48 89 CF C5 F8 29 44 24 20 41 83 F8 02 74 ?? 41 83 F8 01 75 ?? 48 89 F9 E8",
    ),
    site(
        Engine::PedSetDamageMultiplier,
        "PED_SET_DAMAGE_MULTIPLIER",
        0x04BE_3640,
        "56 48 83 EC 30 C5 F8 29 74 24 20 C5 F8 28 F2 89 D6 E8 5A 9F FF FF 48 85",
        "56 48 83 EC 30 C5 F8 29 74 24 20 C5 F8 28 F2 89 D6 E8 ?? ?? ?? ?? 48 85",
    ),
    site(
        Engine::VehParamsCtor,
        "VEH_PARAMS_CTOR",
        0x0528_5AB0,
        "56 57 53 48 83 EC 30 C5 F8 29 74 24 20 31 C0",
        "56 57 53 48 83 EC 30 C5 F8 29 74 24 20 31 C0",
    ),
    site(
        Engine::CreateVehicleFromParams,
        "CREATE_VEHICLE_FROM_PARAMS",
        0x0236_3CB0,
        "56 48 83 EC 20 48 89 CE E8 D3 FF FF FF 84 C0 74 4C",
        "56 48 83 EC 20 48 89 CE E8 ?? ?? ?? ?? 84 C0 74 4C",
    ),
    site(
        Engine::WorldRegisterNewEntity,
        "WORLD_REGISTER_NEW_ENTITY",
        0x00A7_E7E0,
        "56 57 53 48 83 EC 20 4C 89 C3 48 89 D7 48 89 CE",
        "56 57 53 48 83 EC 20 4C 89 C3 48 89 D7 48 89 CE",
    ),
    EngineSite {
        site: Engine::WorldEntityManager,
        viper: "WORLD_MANAGER_READ",
        rva: 0x00C2_FA70,
        bytes: "48 8B 0D B9 B2 D7 08",
        pattern: "48 8B 0D ?? ?? ?? ??",
        global: Some((3, 7)),
    },
    site(
        Engine::WorldAdd,
        "WORLD_ADD",
        0x0509_C0B0,
        "48 83 EC 58 31 C0 44 88 4C 24 28 45 31 C9 66 C7 44 24 30 FF FF C7 44 24",
        "48 83 EC 58 31 C0 44 88 4C 24 28 45 31 C9 66 C7 44 24 30 FF FF C7 44 24",
    ),
    EngineSite {
        site: Engine::VehicleCounter,
        viper: "VEHICLE_COUNTER_READ",
        rva: 0x04AB_8BED,
        bytes: "8B 05 5D 2B 76 05",
        pattern: "8B 05 ?? ?? ?? ??",
        global: Some((2, 6)),
    },
    site(
        Engine::VehParamsSubDtor,
        "VEH_PARAMS_SUB_DTOR",
        0x0528_58A0,
        "E9 2B 00 00 00 CC",
        "E9 2B 00 00 00 CC",
    ),
    site(
        Engine::VehParamsRelease,
        "VEH_PARAMS_RELEASE",
        0x0522_4170,
        "48 85 C9 0F 85 07 00 00 00 C3",
        "48 85 C9 0F 85 07 00 00 00 C3",
    ),
    site(
        Engine::GameFree,
        "GAME_FREE",
        0x04D9_C130,
        "E9 1B 00 00 00 CC",
        "E9 1B 00 00 00 CC",
    ),
];

/// How a site was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// At VIper's address, with VIper's bytes.
    AtViper,
    /// Its pattern, once, elsewhere.
    Moved,
}

/// What was found: each site's offset in the image (a global's own offset for a global).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineSites {
    found: [Option<(usize, How)>; ENGINE],
    /// One line for each site, for the log: where it was taken, or exactly why not.
    pub lines: Vec<String>,
}

impl Default for EngineSites {
    fn default() -> EngineSites {
        EngineSites {
            found: [None; ENGINE],
            lines: Vec::new(),
        }
    }
}

impl EngineSites {
    pub fn get(&self, site: Engine) -> Option<usize> {
        self.found[site as usize].map(|(at, _)| at)
    }
    pub fn how(&self, site: Engine) -> Option<How> {
        self.found[site as usize].map(|(_, how)| how)
    }
    pub fn has(&self, sites: &[Engine]) -> bool {
        sites.iter().all(|s| self.get(*s).is_some())
    }
    pub fn count(&self) -> usize {
        self.found.iter().flatten().count()
    }
    /// VIper's name of a site that is missing among `sites`, for a dimmed row's reason.
    pub fn first_missing(&self, sites: &[Engine]) -> Option<&'static str> {
        sites
            .iter()
            .find(|s| self.get(**s).is_none())
            .map(|s| ENGINE_SITES[*s as usize].viper)
    }
}

fn fixed(pattern: &str) -> usize {
    pattern
        .split_ascii_whitespace()
        .filter(|t| *t != "??")
        .count()
}

/// The bytes of `code` (offset in the image, bytes) from `rva` on, if a section has them.
fn bytes_at<'a>(code: &[(usize, &'a [u8])], rva: usize) -> Option<&'a [u8]> {
    code.iter()
        .find(|(start, b)| (*start..*start + b.len()).contains(&rva))
        .map(|(start, b)| &b[rva - start..])
}

/// Finds every site in an image whose executable sections are `code`, `image_size` bytes, with `timestamp`.
pub fn locate(code: &[(usize, &[u8])], image_size: usize, timestamp: u32) -> EngineSites {
    let vipers_build = timestamp == VIPER_TIMESTAMP && image_size == VIPER_SIZE as usize;
    let mut out = EngineSites::default();
    for s in &ENGINE_SITES {
        debug_assert_eq!(ENGINE_SITES[s.site as usize].viper, s.viper);
        let (Some(exact), Some(pattern)) = (Pattern::parse(s.bytes), Pattern::parse(s.pattern))
        else {
            out.lines
                .push(format!("{}: its bytes do not read (a bug)", s.viper));
            continue;
        };
        let short = fixed(s.bytes) < 12;
        let at_viper = bytes_at(code, s.rva as usize).is_some_and(|b| exact.matches(b))
            && (vipers_build || !short);
        let taken = if at_viper {
            Ok((s.rva as usize, How::AtViper))
        } else if fixed(s.pattern) >= STRONG {
            let mut hits = code
                .iter()
                .flat_map(|(start, b)| pattern.find(b, 2).into_iter().map(move |o| start + o));
            match (hits.next(), hits.next()) {
                (Some(at), None) => Ok((at, How::Moved)),
                (None, _) => Err(format!(
                    "VIper's bytes [{}] are not at +{:#x} and are nowhere else in the code",
                    s.bytes, s.rva
                )),
                (Some(_), Some(_)) => Err(format!(
                    "VIper's bytes are not at +{:#x}; its pattern [{}] is there more than once",
                    s.rva, s.pattern
                )),
            }
        } else if short
            && !vipers_build
            && bytes_at(code, s.rva as usize).is_some_and(|b| exact.matches(b))
        {
            Err(format!(
                "VIper's bytes are at +{:#x}, but they are too short to trust outside VIper's build",
                s.rva
            ))
        } else {
            Err(format!(
                "VIper's bytes [{}] are not at +{:#x}, and its pattern is too short ({} fixed bytes) to look for elsewhere",
                s.bytes,
                s.rva,
                fixed(s.pattern)
            ))
        };
        let taken = taken.and_then(|(at, how)| match s.global {
            None => Ok((at, how)),
            Some((disp, next)) => {
                let b = bytes_at(code, at)
                    .and_then(|b| b.get(disp..disp + 4))
                    .ok_or("its displacement does not read")?;
                let target =
                    (at + next) as i64 + i64::from(i32::from_le_bytes(b.try_into().unwrap()));
                usize::try_from(target)
                    .ok()
                    .filter(|t| *t > 0 && *t < image_size)
                    .map(|t| (t, how))
                    .ok_or_else(|| "its global is outside the image".to_owned())
            }
        });
        match taken {
            Ok((at, how)) => {
                let how_text = match how {
                    How::AtViper => "at VIper's address".to_owned(),
                    How::Moved => format!("moved from VIper's +{:#x}", s.rva),
                };
                let what = if s.global.is_some() {
                    "global"
                } else {
                    "function"
                };
                out.lines
                    .push(format!("{}: {what} at +{at:#x} ({how_text})", s.viper));
                out.found[s.site as usize] = Some((at, how));
            }
            Err(why) => out.lines.push(format!("{}: NOT found: {why}", s.viper)),
        }
    }
    out
}

/// [`locate`] in the image mapped at `base`. Reads the image's code and changes nothing.
///
/// # Safety
/// `base` is the mapped image `info` describes, whose code nothing writes meanwhile.
pub unsafe fn find(base: usize, info: &crate::pe::ImageInfo) -> EngineSites {
    let code: Vec<(usize, &[u8])> = info
        .sections
        .iter()
        .filter(|s| s.characteristics & crate::pe::SCN_MEM_EXECUTE != 0)
        .filter(|s| u64::from(s.rva) + u64::from(s.virtual_size) <= u64::from(info.size_of_image))
        .map(|s| {
            let (start, len) = (s.rva as usize, s.virtual_size as usize);
            // SAFETY: a section of the mapped image, readable, which nothing writes now.
            (start, unsafe {
                std::slice::from_raw_parts((base + start) as *const u8, len)
            })
        })
        .collect();
    locate(&code, info.size_of_image as usize, info.timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(text: &str) -> Vec<u8> {
        text.split_ascii_whitespace()
            .map(|t| u8::from_str_radix(t, 16).unwrap())
            .collect()
    }

    /// An image of VIper's size with every site's bytes at VIper's address (code only where the sites are).
    fn vipers_image() -> Vec<(usize, Vec<u8>)> {
        ENGINE_SITES
            .iter()
            .map(|s| (s.rva as usize, bytes(s.bytes)))
            .collect()
    }

    fn view(owned: &[(usize, Vec<u8>)]) -> Vec<(usize, &[u8])> {
        owned.iter().map(|(a, b)| (*a, b.as_slice())).collect()
    }

    #[test]
    fn the_table_is_in_order_and_patterns_agree_with_vipers_bytes() {
        for (i, s) in ENGINE_SITES.iter().enumerate() {
            assert_eq!(s.site as usize, i, "{}", s.viper);
            let (exact, pattern) = (
                Pattern::parse(s.bytes).unwrap(),
                Pattern::parse(s.pattern).unwrap(),
            );
            assert!(pattern.matches(&bytes(s.bytes)), "{}", s.viper);
            assert_eq!(
                s.bytes.split_ascii_whitespace().count(),
                s.pattern.split_ascii_whitespace().count(),
                "{}",
                s.viper
            );
            assert!(exact.matches(&bytes(s.bytes)));
            if let Some((disp, next)) = s.global {
                assert!(
                    disp + 4 <= next && next <= bytes(s.bytes).len(),
                    "{}",
                    s.viper
                );
            }
        }
    }

    #[test]
    fn in_vipers_build_every_site_is_at_vipers_address() {
        let image = vipers_image();
        let found = locate(&view(&image), VIPER_SIZE as usize, VIPER_TIMESTAMP);
        assert_eq!(found.count(), ENGINE, "{:#?}", found.lines);
        assert_eq!(found.get(Engine::CheatProcessPadInput), Some(0x01BA_E8B0));
        assert_eq!(found.how(Engine::TimeScaleSet), Some(How::AtViper));
        // The globals VIper names, read from their read sites.
        assert_eq!(found.get(Engine::ItemDefRegistry), Some(0x0ABB_75A0));
        assert_eq!(found.get(Engine::WaypointMgr), Some(0x074F_C268));
        assert_eq!(found.get(Engine::LocalPlayerPed), Some(0x0AB5_6E38));
        assert_eq!(found.get(Engine::ScriptThreadCount), Some(0x09DF_7860));
        assert_eq!(found.get(Engine::ScriptThreads), Some(0x09DF_7858));
        assert_eq!(found.get(Engine::ScriptOwnerDefault), Some(0x0AB4_5DF0));
        assert_eq!(found.get(Engine::AnimSceneManager), Some(0x0A9E_CAC8));
        // v0.5.3's vehicle creation globals, VIper's WORLD_ENTITY_MANAGER and VEHICLE_COUNTER.
        assert_eq!(found.get(Engine::WorldEntityManager), Some(0x099A_AD30));
        assert_eq!(found.get(Engine::VehicleCounter), Some(0x0A21_B750));
        // VIper's TIME_WARP_BLOCKED, from TIME_SCALE_SET's own bytes.
        let s = &ENGINE_SITES[Engine::TimeScaleSet as usize];
        let b = bytes(s.bytes);
        let (disp, end) = TIME_WARP_BLOCKED_DISP;
        let x = i32::from_le_bytes(b[disp..disp + 4].try_into().unwrap());
        assert_eq!(
            (s.rva as i64 + end as i64 + i64::from(x)) as u32,
            0x098F_8278
        );
    }

    #[test]
    fn another_build_takes_moved_strong_sites_and_dims_the_rest_with_reasons() {
        // Everything 0x40 further on, and another timestamp.
        let image: Vec<(usize, Vec<u8>)> = vipers_image()
            .into_iter()
            .map(|(a, b)| (a + 0x40, b))
            .collect();
        let found = locate(&view(&image), VIPER_SIZE as usize, 0x1234_5678);
        // Strong patterns (20+ fixed bytes) are found where they moved to.
        assert_eq!(found.get(Engine::HeightmapHeight), Some(0x04E7_8850));
        assert_eq!(found.how(Engine::HeightmapHeight), Some(How::Moved));
        assert_eq!(found.get(Engine::PedSetConfigFlag), Some(0x0126_73B0));
        // Short ones are not guessed.
        assert_eq!(found.get(Engine::PedComponent51), None);
        assert_eq!(found.get(Engine::WaypointMgr), None);
        let line = found
            .lines
            .iter()
            .find(|l| l.starts_with("PED_COMPONENT_51"))
            .unwrap();
        assert!(
            line.contains("NOT found") && line.contains("too short"),
            "{line}"
        );
        assert_eq!(
            found.first_missing(&[Engine::HeightmapHeight, Engine::InventoryGet]),
            Some("INVENTORY_GET")
        );
    }

    #[test]
    fn short_sites_at_vipers_address_need_vipers_build() {
        let image = vipers_image();
        let found = locate(&view(&image), VIPER_SIZE as usize, 0x1234_5678);
        assert_eq!(found.get(Engine::WaypointMgr), None);
        assert!(
            found
                .lines
                .iter()
                .any(|l| l.starts_with("WAYPOINT_MGR_READ") && l.contains("too short to trust"))
        );
        // Long ones are trusted at VIper's address in any build.
        assert_eq!(found.how(Engine::PedComponent15), Some(How::AtViper));
    }

    #[test]
    fn a_pattern_twice_is_not_taken() {
        let s = &ENGINE_SITES[Engine::HeightmapHeight as usize];
        let image = vec![(0x1000usize, bytes(s.bytes)), (0x2000, bytes(s.bytes))];
        let found = locate(&view(&image), VIPER_SIZE as usize, VIPER_TIMESTAMP);
        assert_eq!(found.get(Engine::HeightmapHeight), None);
        assert!(
            found
                .lines
                .iter()
                .any(|l| l.starts_with("HEIGHTMAP_HEIGHT") && l.contains("more than once"))
        );
    }
}
