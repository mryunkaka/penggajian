pub fn closing_period(month: i32, year: i32, start_day: i32, end_day: i32) -> Option<(String, String)> {
    if !(1..=12).contains(&month) || !(2000..=2100).contains(&year) {
        return None;
    }

    let end_day = end_day.clamp(1, days_in_month(year, month));
    let (start_year, start_month) = if month == 1 { (year - 1, 12) } else { (year, month - 1) };
    let start_day = start_day.clamp(1, days_in_month(start_year, start_month));

    Some((
        format!("{start_year:04}-{start_month:02}-{start_day:02}"),
        format!("{year:04}-{month:02}-{end_day:02}"),
    ))
}

fn days_in_month(year: i32, month: i32) -> i32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => 31,
    }
}
