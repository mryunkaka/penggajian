pub fn calculate_late_from_record(
    status: Option<&str>,
    arrival: Option<&str>,
    shift: Option<i32>,
    role: Option<&str>,
    tolerance_minutes: Option<i32>,
    scheduled_start: Option<&str>,
) -> i32 {
    if !status.is_some_and(|value| value.trim().eq_ignore_ascii_case("hadir")) {
        return 0;
    }

    calculate_late_minutes(arrival, shift, role, tolerance_minutes, scheduled_start)
}

pub fn is_valid_time(value: &str) -> bool {
    let Some((hour, minute)) = value.split_once(':') else {
        return false;
    };
    hour.len() == 2
        && minute.len() == 2
        && hour.bytes().all(|byte| byte.is_ascii_digit())
        && minute.bytes().all(|byte| byte.is_ascii_digit())
        && hour.parse::<u8>().is_ok_and(|hour| hour < 24)
        && minute.parse::<u8>().is_ok_and(|minute| minute < 60)
}

pub fn calculate_late_minutes(
    arrival: Option<&str>,
    shift: Option<i32>,
    role: Option<&str>,
    tolerance_minutes: Option<i32>,
    scheduled_start: Option<&str>,
) -> i32 {
    let (Some(arrival), Some(shift)) = (arrival, shift) else {
        return 0;
    };
    let Some((hour, minute)) = parse_hour_minute(arrival) else {
        return 0;
    };

    let mut arrival_minutes = hour * 60 + minute;
    let role = role.unwrap_or_default().trim().to_ascii_lowercase();
    let tolerance = tolerance_minutes.unwrap_or(0).max(0);

    if let Some((scheduled_hour, scheduled_minute)) = scheduled_start.and_then(parse_hour_minute) {
        let target = scheduled_hour * 60 + scheduled_minute;
        if target >= 18 * 60 && arrival_minutes < 12 * 60 {
            arrival_minutes += 1440;
        }
        return (arrival_minutes - (target + tolerance)).max(0);
    }

    if role == "security" {
        let target = match shift {
            1 => 8 * 60,
            2 => 16 * 60,
            3 => 23 * 60 + 59,
            _ => return 0,
        };

        if shift == 3 {
            if hour < 23 || (hour == 23 && minute < 59) {
                return 0;
            }
            if hour < 12 {
                arrival_minutes += 1440;
            }
        }
        return (arrival_minutes - (target + tolerance)).max(0);
    }

    if role == "general" {
        return match shift {
            1 => (arrival_minutes - (7 * 60 + tolerance)).max(0),
            2 => {
                if arrival_minutes < 7 * 60 {
                    arrival_minutes += 1440;
                }
                (arrival_minutes - (19 * 60 + tolerance)).max(0)
            }
            _ => 0,
        };
    }

    let target = match shift {
        1 => 7 * 60,
        2 => 15 * 60,
        3 => 23 * 60,
        _ => return 0,
    };
    if shift == 3 && arrival_minutes < 7 * 60 {
        arrival_minutes += 1440;
    }
    (arrival_minutes - (target + tolerance)).max(0)
}

fn parse_hour_minute(value: &str) -> Option<(i32, i32)> {
    let time = value.trim().get(..5)?;
    let bytes = time.as_bytes();
    if bytes[2] != b':' || !bytes[0..2].iter().all(u8::is_ascii_digit) || !bytes[3..5].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let hour = i32::from(time[0..2].parse::<u8>().ok()?);
    let minute = i32::from(time[3..5].parse::<u8>().ok()?);
    Some((hour, minute))
}
