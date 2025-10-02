use std::any::TypeId;
use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::slice::Iter;
use std::iter::Map;

use crate::table::Table;
use crate::array::Array;

pub trait Component: 'static {}

impl<T: 'static> Component for T {}

pub trait QueryData<'a> {
    type Fetch: Component;
    type Output: 'a;
    fn get(fetch: &UnsafeCell<Self::Fetch>) -> Self::Output;
}

impl<'a, T: Component> QueryData<'a> for &'a T {
    type Fetch = T;
    type Output = &'a T;

    fn get(fetch: &UnsafeCell<Self::Fetch>) -> Self::Output {
        unsafe { &*fetch.get() }
    }
}

impl<'a, T: Component> QueryData<'a> for &'a mut T {
    type Fetch = T;
    type Output = &'a mut T;

    fn get(fetch: &UnsafeCell<Self::Fetch>) -> Self::Output {
        unsafe { &mut *fetch.get() }
    }
}

pub struct Query<'a, Qd: Queryable<'a>> {
    pub(crate) inner: Option<Qd::Iter>,
    pub(crate) marker: PhantomData<fn() -> &'a Qd>,
}

pub trait Queryable<'a> {
    type Iter;

    fn query(source: &'a Table) -> Option<Self::Iter>;
}

fn map_query<'a, Qd: QueryData<'a>>(cell: &'a UnsafeCell<Qd::Fetch>) -> Qd::Output {
    Qd::get(cell)
}

type FnMapQuery<'a, Qd> = fn(&'a UnsafeCell<<Qd as QueryData<'a>>::Fetch>) -> <Qd as QueryData<'a>>::Output;

macro_rules! query {
    ($($name:ident),*) => {
        impl<'a, $($name: QueryData<'a>),*> Queryable<'a> for ($($name,)*) {
            type Iter = ($(Map<Iter<'a, UnsafeCell<$name::Fetch>>, FnMapQuery<'a, $name>>,)*);

            fn query(source: &'a Table) -> Option<Self::Iter> {
                Some(($(
                    source.inner
                        .get(&TypeId::of::<$name::Fetch>())
                        .and_then(|any| any.downcast_ref::<Array<$name::Fetch>>())
                        .map(|array| array.data.iter().map(map_query::<'a, $name> as FnMapQuery<'a, $name>))?,
                )*))
            }
        }

        impl<'a, $($name: QueryData<'a>),*> Iterator for Query<'a, ($($name,)*)> {
            type Item = ($($name::Output,)*);

            fn next(&mut self) -> Option<Self::Item> {
                #[allow(non_snake_case)]
                let Some(($($name,)*)) = self.inner.as_mut() else { return None };
                Some(($($name.next()?,)*))
            }
        }
    };
}

macro_rules! impl_tuple_macro {
    ($macro:ident, $next:tt) => {
        $macro!{$next}
    };
    ($macro:ident, $next:tt, $($rest:tt),*) => {
        $macro!{$next, $($rest),*}
        impl_tuple_macro!{$macro, $($rest),*}
    };
}

impl_tuple_macro!(
    query,
    A, B, C, D, E,
    F, G, H, I, J,
    K, L, M, N, O,
    P, Q, R, S, T,
    U, V, W, X, Y, Z
);
