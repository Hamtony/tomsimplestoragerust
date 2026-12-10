//! Tom's Simple Storage for Horizon: cables, an aggregated item network, and the blocks
//! that build and use it.
//!
//! Ported from the MIT-licensed Tom's Simple Storage by Tom5454.
pub mod network;

use mod_api::*;

/// The mod's own namespace and block ids.
pub const INVENTORY_CONNECTOR: &str = "toms_storage:inventory_connector";
pub const INVENTORY_INTERFACE: &str = "toms_storage:inventory_interface";
pub const INVENTORY_PROXY: &str = "toms_storage:inventory_proxy";
pub const STORAGE_TERMINAL: &str = "toms_storage:storage_terminal";
pub const CRAFTING_TERMINAL: &str = "toms_storage:crafting_terminal";
pub const FILING_CABINET: &str = "toms_storage:filing_cabinet";
pub const OPEN_CRATE: &str = "toms_storage:open_crate";
pub const BASIC_INVENTORY_HOPPER: &str = "toms_storage:basic_inventory_hopper";
pub const LEVEL_EMITTER: &str = "toms_storage:level_emitter";
pub const TRIM: &str = "toms_storage:trim";
pub const PAINTED_TRIM: &str = "toms_storage:painted_trim";
pub const INVENTORY_CABLE: &str = "toms_storage:inventory_cable";
pub const INVENTORY_CABLE_FRAMED: &str = "toms_storage:inventory_cable_framed";
pub const INVENTORY_CABLE_CONNECTOR: &str = "toms_storage:inventory_cable_connector";
pub const INVENTORY_CABLE_CONNECTOR_FRAMED: &str =
    "toms_storage:inventory_cable_connector_framed";

/// The four cable shapes that carry the network.
pub const CABLES: &[&str] = &[
    INVENTORY_CABLE,
    INVENTORY_CABLE_FRAMED,
    INVENTORY_CABLE_CONNECTOR,
    INVENTORY_CABLE_CONNECTOR_FRAMED,
];

/// Every block entity type this mod owns, with the blocks that hold it.
const BLOCK_ENTITIES: &[(&str, &[&str])] = &[
    ("inventory_connector", &["inventory_connector"]),
    ("inventory_interface", &["inventory_interface"]),
    ("inventory_proxy", &["inventory_proxy"]),
    ("storage_terminal", &["storage_terminal"]),
    ("crafting_terminal", &["crafting_terminal"]),
    ("filing_cabinet", &["filing_cabinet"]),
    ("open_crate", &["open_crate"]),
    ("inventory_hopper", &["basic_inventory_hopper"]),
    ("level_emitter", &["level_emitter"]),
    ("painted_block", &["trim", "painted_trim"]),
];

#[derive(Default)]
struct TomStorage;

#[mod_api::horizon_mod]
impl Hooks for TomStorage {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for (id, blocks) in BLOCK_ENTITIES {
            registrar.block_entity_type(id).blocks(blocks).build();
        }
    }
}
