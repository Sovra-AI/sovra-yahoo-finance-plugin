//! Read-only Yahoo-format imports and explicit provider readiness. No network access.
use serde_json::{Value, json};

const MAX_INPUT: usize = 140_000;
const MAX_CSV: usize = 131_072;
const MAX_BARS: usize = 366;
const UNAVAILABLE: &str = "Automatic Yahoo Finance prices are unavailable. Authorized provider access is required. You can use historical CSV data you already have permission to use.";

/// The host creates a fresh module for every bounded call and owns its lifetime.
#[unsafe(no_mangle)]
pub extern "C" fn sovra_alloc(length: usize) -> *mut u8 {
    if length > MAX_INPUT {
        return std::ptr::null_mut();
    }
    vec![0; length].leak().as_mut_ptr()
}

/// The Sovra host supplies buffers obtained from `sovra_alloc`.
///
/// # Safety
/// Both pointers must name initialized allocations of their corresponding lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sovra_call(
    name: *const u8,
    name_len: usize,
    args: *const u8,
    args_len: usize,
) -> u64 {
    let result = if name_len > 48 || args_len > MAX_INPUT || name.is_null() || args.is_null() {
        Err("The request is too large or incomplete.".to_owned())
    } else {
        // SAFETY: the host contract above supplies initialized, bounded buffers.
        let (name, args) = unsafe {
            (
                std::slice::from_raw_parts(name, name_len),
                std::slice::from_raw_parts(args, args_len),
            )
        };
        answer(name, args)
    };
    let reply = match result {
        Ok(value) => json!({"text":value.to_string()}),
        Err(error) => json!({"error":error}),
    };
    let bytes = reply.to_string().into_bytes().leak();
    ((bytes.as_ptr() as u64) << 32) | bytes.len() as u64
}

fn unavailable() -> Value {
    json!({"schema_version":1,"provider":"yahoo-finance","status":"unavailable","reason":"provider_access_required","message":UNAVAILABLE,"bars":[]})
}

pub fn answer(name: &[u8], args: &[u8]) -> Result<Value, String> {
    if args.len() > MAX_INPUT {
        return Err("The request is too large.".into());
    }
    let args: Value = serde_json::from_slice(args).map_err(|_| "Provide valid JSON arguments.")?;
    match name {
        b"provider_status" => {
            fields(&args, &[])?;
            Ok(unavailable())
        }
        b"market_history" => {
            fields(&args, &["symbol", "range"])?;
            let symbol = symbol(&args)?;
            let range = text(&args, "range")?;
            if !["1mo", "3mo", "6mo", "1y"].contains(&range) {
                return Err("Choose 1mo, 3mo, 6mo or 1y.".into());
            }
            let mut value = unavailable();
            value["symbol"] = symbol.into();
            value["range"] = range.into();
            Ok(value)
        }
        b"import_yahoo_csv" => import(&args),
        _ => Err("This plugin has no tool by that name.".into()),
    }
}
fn fields(value: &Value, allowed: &[&str]) -> Result<(), String> {
    let object = value.as_object().ok_or("Arguments must be an object.")?;
    if object.len() != allowed.len() || object.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err("Provide exactly the fields listed for this tool.".into());
    }
    Ok(())
}
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Provide {key} as text."))
}
fn symbol(value: &Value) -> Result<&str, String> {
    let symbol = text(value, "symbol")?;
    if !(1..=20).contains(&symbol.len())
        || !symbol
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b".^=-".contains(&b))
        || !symbol
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'^')
    {
        return Err("Use a symbol such as AAPL, BRK-B or ^GSPC.".into());
    }
    Ok(symbol)
}
fn import(args: &Value) -> Result<Value, String> {
    fields(args, &["symbol", "currency", "csv"])?;
    let symbol = symbol(args)?;
    let currency = text(args, "currency")?;
    if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err("Use a three-letter currency such as USD.".into());
    }
    let csv = text(args, "csv")?;
    if csv.len() > MAX_CSV {
        return Err("Use a CSV file smaller than 128 KiB.".into());
    }
    let mut lines = csv.trim_start_matches('\u{feff}').lines();
    if lines.next() != Some("Date,Open,High,Low,Close,Adj Close,Volume") {
        return Err("Use a Yahoo CSV with Date, Open, High, Low, Close, Adj Close and Volume columns in that order.".into());
    }
    let mut bars = Vec::new();
    let mut previous = 0;
    for (index, line) in lines.enumerate() {
        if bars.len() >= MAX_BARS {
            return Err("Use at most 366 daily prices.".into());
        }
        let parts: Vec<_> = line.split(',').collect();
        if parts.len() != 7 {
            return Err(format!("Row {} needs all seven columns.", index + 2));
        }
        let time = date(parts[0])
            .ok_or_else(|| format!("Row {} needs a real date after 1970.", index + 2))?;
        if time <= previous {
            return Err("Dates must be unique and go from oldest to newest.".into());
        }
        previous = time;
        let number = |i: usize| -> Result<f64, String> {
            parts[i]
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite() && *n > 0.0 && *n <= 1.0e12)
                .ok_or_else(|| format!("Row {} has a missing or invalid price.", index + 2))
        };
        let (open, high, low, close, adjusted) =
            (number(1)?, number(2)?, number(3)?, number(4)?, number(5)?);
        if low > open || low > close || high < open || high < close || low > high {
            return Err(format!(
                "Row {} has inconsistent high and low prices.",
                index + 2
            ));
        }
        let volume = parts[6]
            .parse::<u64>()
            .ok()
            .filter(|n| *n <= 9_007_199_254_740_991)
            .ok_or_else(|| format!("Row {} has invalid volume.", index + 2))?;
        bars.push(json!({"time":time,"open":open,"high":high,"low":low,"close":close,"adjusted_close":adjusted,"volume":volume}));
    }
    if bars.is_empty() {
        return Err("The file has no price rows.".into());
    }
    Ok(
        json!({"schema_version":1,"provider":"yahoo-finance","status":"historical","source":"user_import","symbol":symbol,"currency":currency,"as_of":previous,"bars":bars,"message":"Historical data supplied by you. These prices do not update automatically. The symbol and currency are the labels you supplied."}),
    )
}
fn date(text: &str) -> Option<i64> {
    let b = text.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || b.iter()
            .enumerate()
            .any(|(i, b)| i != 4 && i != 7 && !b.is_ascii_digit())
    {
        return None;
    }
    let y = text[0..4].parse::<i64>().ok()?;
    let m = text[5..7].parse::<i64>().ok()?;
    let d = text[8..10].parse::<i64>().ok()?;
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) {
        return None;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=days).contains(&d) {
        return None;
    }
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some((era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468) * 86400)
}

#[cfg(test)]
mod tests {
    use super::*;
    const CSV: &str = "Date,Open,High,Low,Close,Adj Close,Volume\n2024-02-29,10,12,9,11,10.5,100";
    fn imported(csv: &str) -> Result<Value, String> {
        answer(
            b"import_yahoo_csv",
            json!({"symbol":"AAPL","currency":"USD","csv":csv})
                .to_string()
                .as_bytes(),
        )
    }
    #[test]
    fn readiness_never_invents_prices() {
        let v = answer(b"market_history", br#"{"symbol":"AAPL","range":"1mo"}"#).expect("valid");
        assert_eq!(v["status"], "unavailable");
        assert_eq!(v["bars"], json!([]));
    }
    #[test]
    fn historical_import_preserves_provenance_and_adjustment() {
        let v = imported(CSV).expect("valid");
        assert_eq!(v["status"], "historical");
        assert_eq!(v["bars"][0]["time"], 1709164800i64);
        assert_eq!(v["bars"][0]["adjusted_close"], 10.5);
    }
    #[test]
    fn rejects_bad_dates_prices_and_csv() {
        for csv in [
            CSV.replace("2024-02-29", "2023-02-29"),
            CSV.replace(",10,12", ",NaN,12"),
            CSV.replace(",12,9", ",8,9"),
            CSV.replace(",100", ",-1"),
            CSV.replace(",100", ",9007199254740992"),
            CSV.replace("Adj Close", "Adjusted Close"),
            format!("{CSV}\n2024-02-29,10,12,9,11,11,100"),
        ] {
            assert!(imported(&csv).is_err(), "{csv}");
        }
    }
    #[test]
    fn rejects_unknown_or_missing_arguments_and_injected_symbols() {
        for args in [
            json!({}),
            json!({"symbol":"AAPL","range":"1mo","url":"https://bad.example"}),
            json!({"symbol":"../AAPL","range":"1mo"}),
            json!({"symbol":"AAPL","range":"max"}),
        ] {
            assert!(answer(b"market_history", args.to_string().as_bytes()).is_err());
        }
    }
    #[test]
    fn dates_handle_centuries_and_epoch() {
        assert_eq!(date("1970-01-01"), Some(0));
        assert!(date("2100-02-29").is_none());
        assert!(date("2000-02-29").is_some());
        assert!(date("２０２４-01-01").is_none());
    }
    #[test]
    fn input_and_row_budgets_are_enforced() {
        assert!(imported(&"x".repeat(MAX_CSV + 1)).is_err());
        assert!(answer(b"provider_status", &vec![b' '; MAX_INPUT + 1]).is_err());
    }
}
