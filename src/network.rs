//! The inventory network: which storage one connector reaches, what the network holds,
//! and how a move is planned across its slots.
//!
//! Everything here is plain data over positions and item keys. The host-facing glue reads
//! the world and hands the answers in, so the rules below are unit-tested without a game.

use mod_api::ItemKey;

/// The most blocks one scan may visit. A cable loop or a large build cannot make the scan
/// unbounded; a scan that hits the cap reports `truncated`.
pub const MAX_NODES: usize = 4096;

/// A block position, independent of the host's own position type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos(pub [i32; 3]);

/// The six face neighbours, in vanilla's direction order (down, up, north, south, west, east).
const DIRECTIONS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

impl Pos {
    pub fn neighbors(self) -> [Pos; 6] {
        DIRECTIONS.map(|d| Pos([self.0[0] + d[0], self.0[1] + d[1], self.0[2] + d[2]]))
    }
}

/// What one scan found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// Every cable position reached, in visit order (the start included).
    pub cables: Vec<Pos>,
    /// Every storage position touching a reached cable, in discovery order, each once.
    pub storage: Vec<Pos>,
    /// Whether [`MAX_NODES`] stopped the walk before it ran out of cables.
    pub truncated: bool,
}

/// Walk the cables reachable from `start`, one face at a time.
///
/// `is_cable` answers whether a position holds a cable; the walk only continues through
/// cables. `is_storage` answers whether a position holds something the network stores, and
/// only positions next to a reached cable are asked. A storage block is never crossed: it is
/// a leaf, so two cables hidden behind one storage block are not part of the same network.
pub fn scan(
    start: Pos,
    mut is_cable: impl FnMut(Pos) -> bool,
    mut is_storage: impl FnMut(Pos) -> bool,
) -> Scan {
    let mut found = Scan::default();
    if !is_cable(start) {
        return found;
    }
    let mut seen = std::collections::HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    seen.insert(start);
    queue.push_back(start);
    while let Some(pos) = queue.pop_front() {
        if found.cables.len() >= MAX_NODES {
            found.truncated = true;
            break;
        }
        found.cables.push(pos);
        for next in pos.neighbors() {
            if seen.contains(&next) {
                continue;
            }
            if is_cable(next) {
                seen.insert(next);
                queue.push_back(next);
            } else if is_storage(next) {
                seen.insert(next);
                found.storage.push(next);
            }
        }
    }
    found
}

/// One item and how much of it the network holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub item: ItemKey,
    pub count: u32,
}

/// Merge entries of the same item, keeping first-seen order and dropping empty ones.
pub fn merge(entries: impl IntoIterator<Item = Entry>) -> Vec<Entry> {
    let mut merged: Vec<Entry> = Vec::new();
    for entry in entries {
        if entry.count == 0 {
            continue;
        }
        match merged.iter_mut().find(|held| held.item == entry.item) {
            Some(held) => held.count = held.count.saturating_add(entry.count),
            None => merged.push(entry),
        }
    }
    merged
}

/// One slot of the network, as a move plan sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// What the slot holds; `None` is empty.
    pub item: Option<ItemKey>,
    /// How much it holds.
    pub count: u32,
    /// The most it may hold.
    pub limit: u32,
}

impl Slot {
    pub fn empty(limit: u32) -> Self {
        Self {
            item: None,
            count: 0,
            limit,
        }
    }

    pub fn holding(item: ItemKey, count: u32, limit: u32) -> Self {
        Self {
            item: Some(item),
            count,
            limit,
        }
    }

    fn room_for(&self, item: ItemKey) -> u32 {
        match self.item {
            Some(held) if held != item => 0,
            _ => self.limit.saturating_sub(self.count),
        }
    }
}

/// Where `amount` of `item` should go: existing stacks are topped up first, in slot order,
/// and only then are empty slots filled. `(slot, count)` pairs sum to at most `amount`.
pub fn insert_plan(slots: &[Slot], item: ItemKey, amount: u32) -> Vec<(usize, u32)> {
    let mut left = amount;
    let mut plan = Vec::new();
    for (index, slot) in slots.iter().enumerate() {
        if left == 0 {
            break;
        }
        if slot.item != Some(item) {
            continue;
        }
        let moved = slot.room_for(item).min(left);
        if moved > 0 {
            plan.push((index, moved));
            left -= moved;
        }
    }
    for (index, slot) in slots.iter().enumerate() {
        if left == 0 {
            break;
        }
        if slot.item.is_some() {
            continue;
        }
        let moved = slot.room_for(item).min(left);
        if moved > 0 {
            plan.push((index, moved));
            left -= moved;
        }
    }
    plan
}

/// Where `amount` of `item` should come from: matching slots in slot order, never more than
/// each holds. `(slot, count)` pairs sum to at most `amount`.
pub fn extract_plan(slots: &[Slot], item: ItemKey, amount: u32) -> Vec<(usize, u32)> {
    let mut left = amount;
    let mut plan = Vec::new();
    for (index, slot) in slots.iter().enumerate() {
        if left == 0 {
            break;
        }
        if slot.item != Some(item) {
            continue;
        }
        let moved = slot.count.min(left);
        if moved > 0 {
            plan.push((index, moved));
            left -= moved;
        }
    }
    plan
}

/// How much room the network has for `item`.
pub fn room(slots: &[Slot], item: ItemKey) -> u32 {
    slots.iter().fold(0u32, |total, slot| {
        total.saturating_add(slot.room_for(item))
    })
}

/// Whether an item name matches a search query: trimmed, case-insensitive, and every word of
/// the query must appear in the name.
pub fn matches(name: &str, query: &str) -> bool {
    let name = name.to_lowercase();
    query
        .split_whitespace()
        .all(|word| name.contains(&word.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{Identifier, prelude::ItemsHost, testing::FakeHost};

    fn item_keys(count: u32) -> Vec<ItemKey> {
        let mut host = FakeHost::new();
        host.registries
            .resolve_items((1..=count).map(|i| {
                Identifier::parse(&format!("test:item_{i}")).expect("identifier")
            }))
            .expect("resolve items");
        (1..=count)
            .map(|i| {
                host.item_key(&Identifier::parse(&format!("test:item_{i}")).expect("identifier"))
                    .expect("item key")
            })
            .collect()
    }

    fn line(from: i32, to: i32) -> impl Fn(Pos) -> bool {
        move |p: Pos| p.0[1] == 0 && p.0[2] == 0 && (from..=to).contains(&p.0[0])
    }

    #[test]
    fn scan_reaches_storage_through_a_cable_line() {
        let cable = line(0, 2);
        let storage = |p: Pos| p == Pos([-1, 0, 0]) || p == Pos([3, 0, 0]);
        let found = scan(Pos([0, 0, 0]), cable, storage);
        assert_eq!(
            found.cables,
            vec![Pos([0, 0, 0]), Pos([1, 0, 0]), Pos([2, 0, 0])]
        );
        assert_eq!(found.storage, vec![Pos([-1, 0, 0]), Pos([3, 0, 0])]);
        assert!(!found.truncated);
    }

    #[test]
    fn a_storage_block_is_a_leaf_not_a_bridge() {
        // Two cable runs with a storage block between them: the far run is not reached.
        let cable = |p: Pos| line(0, 1)(p) || line(3, 4)(p);
        let storage = |p: Pos| p == Pos([2, 0, 0]);
        let found = scan(Pos([0, 0, 0]), cable, storage);
        assert_eq!(found.cables, vec![Pos([0, 0, 0]), Pos([1, 0, 0])]);
        assert_eq!(found.storage, vec![Pos([2, 0, 0])]);
    }

    #[test]
    fn scan_starts_only_on_a_cable() {
        let found = scan(Pos([0, 0, 0]), |_| false, |_| true);
        assert_eq!(found, Scan::default());
    }

    #[test]
    fn scan_stops_at_the_node_cap() {
        let found = scan(Pos([0, 0, 0]), |_| true, |_| false);
        assert_eq!(found.cables.len(), MAX_NODES);
        assert!(found.truncated);
    }

    #[test]
    fn merge_sums_the_same_item_and_drops_empty_entries() {
        let keys = item_keys(2);
        let merged = merge([
            Entry {
                item: keys[0],
                count: 3,
            },
            Entry {
                item: keys[1],
                count: 64,
            },
            Entry {
                item: keys[0],
                count: 4,
            },
            Entry {
                item: keys[1],
                count: 0,
            },
        ]);
        assert_eq!(
            merged,
            vec![
                Entry {
                    item: keys[0],
                    count: 7
                },
                Entry {
                    item: keys[1],
                    count: 64
                },
            ]
        );
    }

    #[test]
    fn insert_fills_matching_stacks_before_empty_slots() {
        let keys = item_keys(2);
        let slots = [
            Slot::holding(keys[0], 60, 64),
            Slot::holding(keys[1], 1, 64),
            Slot::empty(64),
            Slot::holding(keys[0], 1, 64),
        ];
        assert_eq!(
            insert_plan(&slots, keys[0], 20),
            vec![(0, 4), (3, 16)]
        );
        assert_eq!(room(&slots, keys[0]), 131);
    }

    #[test]
    fn insert_uses_only_empty_slots_when_none_match() {
        let keys = item_keys(2);
        let slots = [Slot::holding(keys[1], 1, 64), Slot::empty(16)];
        assert_eq!(insert_plan(&slots, keys[0], 20), vec![(1, 16)]);
    }

    #[test]
    fn extract_takes_in_slot_order_and_never_more_than_held() {
        let keys = item_keys(2);
        let slots = [
            Slot::holding(keys[1], 64, 64),
            Slot::holding(keys[0], 2, 64),
            Slot::holding(keys[0], 5, 64),
        ];
        assert_eq!(extract_plan(&slots, keys[0], 6), vec![(1, 2), (2, 4)]);
        assert_eq!(extract_plan(&slots, keys[0], 100), vec![(1, 2), (2, 5)]);
    }

    #[test]
    fn search_is_case_insensitive_and_needs_every_word() {
        assert!(matches("minecraft:oak_planks", "OAK"));
        assert!(matches("minecraft:oak_planks", "oak planks"));
        assert!(!matches("minecraft:oak_planks", "oak stone"));
        assert!(matches("minecraft:oak_planks", "  "));
        assert!(!matches("minecraft:oak_planks", "oaks"));
    }
}
