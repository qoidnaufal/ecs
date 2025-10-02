use std::cell::UnsafeCell;
use crate::entity::Entity;
use crate::component::{Component, QueryData};

pub struct Array<T> {
    ptr: Vec<usize>,
    pub data: Vec<UnsafeCell<T>>,
}

impl<T: 'static> Array<T> {
    pub fn new() -> Self {
        Self {
            ptr: Vec::new(),
            data: Vec::new(),
        }
    }

    pub fn insert(&mut self, entity: &Entity, data: T) {
        let index = entity.index();

        if let Some(data_index) = self.ptr.get(index) {
            *self.data[*data_index].get_mut() = data;
            return;
        }

        if index >= self.ptr.len() {
            self.ptr.resize(index + 1, usize::MAX);
        }

        let len = self.data.len();
        self.data.push(UnsafeCell::new(data));
        self.ptr[index] = len;
    }

    // pub fn get_raw(&self, entity: &Entity) -> Option<*mut T> {
    //     self.ptr.get(entity.index())
    //         .map(|index| self.data[*index].get())
    // }

    // pub fn iter(&self) -> impl Iterator<Item = *mut T> {
    //     self.data.iter().map(|cell| cell.get())
    // }
}

impl<T: Component> Array<T> {
    pub fn query_one<'a, Qd: QueryData<'a, Fetch = T>>(&self) -> impl Iterator<Item = Qd::Output> {
        self.data.iter().map(|cell| Qd::get(cell))
    }
}
