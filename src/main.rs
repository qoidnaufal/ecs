mod array;
mod component;
mod entity;
mod table;

fn main() {
    const COUNT: u32 = 10;
    let mut manager = entity::EntityManager::new(COUNT, 10);
    let mut storage = table::Table::new();

    for i in 0..COUNT {
        let id = manager.next();
        storage.insert(&id, (i as i32) * -1);
        storage.insert(&id, i as f32);
        storage.insert(&id, (i as u8 + b'a') as char);
    }

    let query_many = storage.query::<(&char, &mut f32, &i32)>();
    for (c, mut_f32, signed_32) in query_many {
        *mut_f32 *= *signed_32 as f32;
        println!("{c} . {mut_f32}");
    }

    println!();
    let query_f32 = storage.query_one::<&f32>();
    for float in query_f32 {
        println!("query one: {float}");
    }
}
