use crate::product::{days_from_civil, Date, Product};
use crate::rng::Rng;

const NAMES: [&str; 8] = ["Молоко", "Кефир", "Хлеб", "Сыр", "Йогурт", "Колбаса", "Печенье", "Сок"];
const MAKERS: [&str; 5] = ["Вимм-Билль-Данн", "Простоквашино", "Дымов", "Хлебозавод №1", "Данон"];

pub fn generate_products(n: usize, today: i64) -> Vec<Product> {
    let mut rng = Rng::new(12345); // фиксированный seed
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        let name = NAMES[rng.int(0, 7) as usize];
        let maker = MAKERS[rng.int(0, 4) as usize];
        let mut made = Date { d: rng.int(1, 28), m: rng.int(1, 12), y: rng.int(2024, 2026) };
        if days_from_civil(made) > today {
            made.y = 2025; // изготовлено не в будущем
        }
        let price = rng.float(20.0, 1000.0);
        let shelf_days = rng.int(1, 730);
        v.push(Product { name: name.to_string(), price, maker: maker.to_string(), made, shelf_days });
    }
    v
}
