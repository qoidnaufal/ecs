use std::collections::HashMap;
use std::any::{Any, TypeId};
use std::marker::PhantomData;

use crate::array::Array;
use crate::entity::Entity;
use crate::component::{Component, QueryData, Queryable, Query};

pub struct Table {
    pub inner: HashMap<TypeId, Box<dyn Any>>,
}

impl Table {
    pub fn new() -> Self {
        Self {
            inner: HashMap::new(),
        }
    }

    pub fn insert<C: Component>(&mut self, entity: &Entity, component: C) {
        if let Some(array) = self.inner
            .entry(TypeId::of::<C>())
            .or_insert(Box::new(Array::<C>::new()))
            .downcast_mut::<Array<C>>()
        {
            array.insert(entity, component);
        }
    }

    // pub fn get_raw<C: Component>(&self, entity: &Entity) -> Option<*mut C> {
    //     self.inner.get(&TypeId::of::<C>())
    //         .and_then(|any| any.downcast_ref::<Array<C>>())
    //         .and_then(|arr| arr.get_raw(entity))
    // }

    pub fn query_one<'a, Qd: QueryData<'a>>(&self) -> impl Iterator<Item = Qd::Output> {
        self.inner.get(&TypeId::of::<Qd::Fetch>())
            .and_then(|any| any.downcast_ref::<Array<Qd::Fetch>>())
            .map(|arr| arr.query_one::<Qd>())
            .unwrap()
    }

    pub fn query<'a, Q: Queryable<'a>>(&'a self) -> Query<'a, Q> {
        Query {
            inner: Q::query(self),
            marker: PhantomData,
        }
    }
}
