// Live stock feed (Yahoo chart API via curl -4) + weather (Open-Meteo).
// --- Live stock feed (Yahoo chart API via curl -4) + monkey announcer ---

pub const TICKERS: [(&str, &str); 6] = [
    ("AAPL", "Apple"),
    ("MSFT", "Microsoft"),
    ("GOOGL", "Google"),
    ("AMZN", "Amazon"),
    ("NVDA", "Nvidia"),
    ("TSLA", "Tesla"),
];

pub const REFRESH_SECS: u64 = 60;
pub const ANNOUNCE_SECS: u64 = 300;

#[derive(Clone, Debug)]
pub struct Quote {
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change_pct: f64,
}

pub fn parse_quote(json: &str, symbol: &str, name: &str) -> Option<Quote> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let meta = v.pointer("/chart/result/0/meta")?;
    let price = meta.get("regularMarketPrice")?.as_f64()?;
    let change = meta
        .get("regularMarketChangePercent")
        .and_then(|c| c.as_f64())
        .unwrap_or(0.0);
    Some(Quote {
        symbol: symbol.to_string(),
        name: name.to_string(),
        price,
        change_pct: change,
    })
}

pub fn fetch_quote(symbol: &str, name: &str) -> Option<Quote> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?interval=1d&range=1d"
    );
    let out = std::process::Command::new("curl")
        .args([
            "-4",
            "-s",
            "--max-time",
            "10",
            "-H",
            "User-Agent: Mozilla/5.0",
            &url,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_quote(&String::from_utf8_lossy(&out.stdout), symbol, name)
}

pub fn fetch_all() -> Vec<Quote> {
    let mut quotes = Vec::new();
    for (sym, name) in TICKERS {
        if let Some(q) = fetch_quote(sym, name) {
            quotes.push(q);
        }
    }
    quotes
}

// --- Weather (Open-Meteo, no API key) ---

/// Where the weather is for. Never hard-code a real location here: it comes from
/// ~/.config/banana-calc/location.json, e.g. {"city": "New York", "lat": 40.71, "lon": -74.01}.
pub struct Location {
    pub city: String,
    pub lat: f64,
    pub lon: f64,
}

pub fn parse_location(text: &str) -> Option<Location> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let (lat, lon) = (v.get("lat")?.as_f64()?, v.get("lon")?.as_f64()?);
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return None;
    }
    Some(Location { city: v.get("city")?.as_str()?.to_string(), lat, lon })
}

pub fn location() -> &'static Location {
    static LOC: std::sync::OnceLock<Location> = std::sync::OnceLock::new();
    LOC.get_or_init(|| {
        std::env::var_os("HOME")
            .map(|h| std::path::Path::new(&h).join(".config/banana-calc/location.json"))
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| parse_location(&t))
            .unwrap_or(Location { city: "New York".into(), lat: 40.71, lon: -74.01 })
    })
}

#[derive(Clone, Debug)]
pub struct Weather {
    pub temp: f64,
    pub feels: f64,
    pub wind: f64,
    pub code: i64,
}

impl Weather {
    /// WMO weather interpretation code -> plain description.
    pub fn desc(&self) -> &'static str {
        match self.code {
            0 => "clear",
            1 => "mostly clear",
            2 => "partly cloudy",
            3 => "overcast",
            45 | 48 => "foggy",
            51 | 53 | 55 => "drizzly",
            56 | 57 => "freezing drizzle",
            61 | 63 | 65 => "rainy",
            66 | 67 => "freezing rain",
            71 | 73 | 75 | 77 => "snowy",
            80 | 81 | 82 => "rain showers",
            85 | 86 => "snow showers",
            95 => "a thunderstorm",
            96 | 99 => "a haily thunderstorm",
            _ => "weird weather",
        }
    }

    pub fn short(&self) -> String {
        format!(
            "{}\u{b0}F {} \u{b7} wind {} mph",
            self.temp.round(),
            self.desc(),
            self.wind.round()
        )
    }
}

pub fn parse_weather(json: &str) -> Option<Weather> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let cur = v.pointer("/current")?;
    Some(Weather {
        temp: cur.get("temperature_2m")?.as_f64()?,
        feels: cur
            .get("apparent_temperature")
            .and_then(|x| x.as_f64())
            .unwrap_or(0.0),
        wind: cur.get("wind_speed_10m").and_then(|x| x.as_f64()).unwrap_or(0.0),
        code: cur.get("weather_code").and_then(|x| x.as_i64()).unwrap_or(-1),
    })
}

pub fn fetch_weather() -> Option<Weather> {
    let Location { lat, lon, .. } = location();
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m\
         &temperature_unit=fahrenheit&wind_speed_unit=mph"
    );
    let out = std::process::Command::new("curl")
        .args(["-4", "-s", "--max-time", "10", &url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_weather(&String::from_utf8_lossy(&out.stdout))
}

/// One fetcher update: stocks plus whatever weather we got.
pub struct Batch {
    pub quotes: Vec<Quote>,
    pub weather: Option<Weather>,
}

pub fn spawn_fetcher(tx: std::sync::mpsc::Sender<Batch>) {
    std::thread::spawn(move || loop {
        let quotes = fetch_all();
        let weather = fetch_weather();
        if !quotes.is_empty() || weather.is_some() {
            let _ = tx.send(Batch { quotes, weather });
        }
        std::thread::sleep(std::time::Duration::from_secs(REFRESH_SECS));
    });
}

#[cfg(test)]
mod location_tests {
    use super::parse_location;

    #[test]
    fn reads_a_valid_location() {
        let l = parse_location(r#"{"city":"Testville","lat":1.5,"lon":-2.5}"#).unwrap();
        assert_eq!((l.city.as_str(), l.lat, l.lon), ("Testville", 1.5, -2.5));
    }

    #[test]
    fn rejects_bad_locations() {
        for t in ["", "{}", r#"{"city":"X","lat":91,"lon":0}"#, r#"{"city":"X","lat":0,"lon":"0"}"#] {
            assert!(parse_location(t).is_none(), "{t}");
        }
    }
}
