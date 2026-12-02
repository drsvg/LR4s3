#[derive(Clone, Copy)]
pub struct Date {
    pub d: i32,
    pub m: i32,
    pub y: i32,
}

pub struct Product {
    pub name: String,
    pub price: f64,
    pub maker: String,
    pub made: Date,      // дата изготовления
    pub shelf_days: i32, // срок годности в днях
}

pub fn days_from_civil(dt: Date) -> i64 {
    let y = dt.y as i64 - if dt.m <= 2 { 1 } else { 0 };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = if dt.m > 2 { dt.m as i64 - 3 } else { dt.m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + dt.d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[inline]
pub fn expired(p: &Product, today: i64) -> bool {
    days_from_civil(p.made) + (p.shelf_days as i64) < today
}
