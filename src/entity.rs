use std::collections::VecDeque;

pub struct Entity(u32);

impl Entity {
    pub const VERSION_BITS: u8 = 10;
    pub const VERSION_MASK: u16 = (1 << Self::VERSION_BITS) - 1;
    pub const INDEX_BITS: u8 = 22;
    pub const INDEX_MASK: u32 = (1 << Self::INDEX_BITS) - 1;

    pub fn new(id: u32, version: u16) -> Self {
        Self((version as u32) << Self::INDEX_BITS | id)
    }

    // pub fn root(&self) -> Self {
    //     Self(0)
    // }

    pub fn index(&self) -> usize {
        (self.0 & Self::INDEX_MASK) as usize
    }

    // pub fn version(&self) -> u16 {
    //     (self.0 >> Self::INDEX_BITS) as u16 & Self::VERSION_MASK
    // }
}

pub struct EntityManager {
    current: u32,
    recycled: VecDeque<u32>,
    limit: u32,
}

impl EntityManager {
    pub fn new(reserved: u32, limit: u32) -> Self {
        Self {
            current: 0,
            recycled: VecDeque::with_capacity(reserved as usize),
            limit,
        }
    }

    pub fn next(&mut self) -> Entity {
        if self.recycled.len() >= self.limit as usize {
            let prev = self.recycled.pop_front().unwrap();
            let id = prev & Entity::INDEX_MASK;
            let version = (prev >> Entity::INDEX_BITS) as u16 & Entity::VERSION_MASK;
            return Entity::new(id, version + 1)
        }

        self.current += 1;
        Entity::new(self.current, 0)
    }

    // pub fn destroy(&mut self, entity: Entity) {
    //     self.recycled.push_back(entity.0);
    // }
}
