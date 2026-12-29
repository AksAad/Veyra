use super::*;
use serde_json::Value;
pub struct Forecast {
    pub temp: i32,
    pub day: bool,
    pub feels: i32,
    pub wind: i32,
    pub humidity: i32,
    pub code: i32,
    pub hours: Vec<(String, i32, i32, i32)>,
    pub days: Vec<(String, i32, i32, i32)>,
}
impl Forecast {
    fn parse(data: &[u8]) -> Option<Self> {
        let json: Value = serde_json::from_slice(data).ok()?;
        let current = &json["current"];
        let num = |v: &Value| v.as_f64().map(|n| n.round() as i32);
        let stamp = current["time"].as_str()?;
        let mut f = Self {
            day: current["is_day"].as_i64() != Some(0),
            temp: num(&current["temperature_2m"])?,
            feels: num(&current["apparent_temperature"])?,
            wind: num(&current["wind_speed_10m"])?,
            humidity: num(&current["relative_humidity_2m"])?,
            code: num(&current["weather_code"])?,
            days: vec![],
            hours: vec![],
        };
        let h = &json["hourly"];
        let d = &json["daily"];
        let first = h["time"]
            .as_array()?
            .iter()
            .position(|v| v.as_str().is_some_and(|s| s >= stamp))?;
        for i in (first..first + 14).step_by(2) {
            f.hours.push((
                h["time"][i].as_str()?.get(11..16)?.into(),
                num(&h["temperature_2m"][i])?,
                num(&h["precipitation_probability"][i])?,
                num(&h["weather_code"][i])?,
            ));
        }
        for i in 0..5 {
            f.days.push((
                d["time"][i].as_str()?.get(5..10)?.into(),
                num(&d["temperature_2m_min"][i])?,
                num(&d["temperature_2m_max"][i])?,
                num(&d["weather_code"][i])?,
            ));
        }
        Some(f)
    }
}
pub fn forecast([a, b]: [i32; 2]) -> Option<Forecast> {
    let url = wide(format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&timezone=auto&current=temperature_2m,relative_humidity_2m,apparent_temperature,wind_speed_10m,weather_code,is_day&hourly=temperature_2m,precipitation_probability,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5",
        a as f64 / 1000.,
        b as f64 / 1000.
    ));
    let bytes = download(&url)?;
    #[cfg(test)]
    eprintln!(
        "forecast payload {} bytes, JSON {}",
        bytes.len(),
        serde_json::from_slice::<Value>(&bytes).is_ok()
    );
    Forecast::parse(&bytes)
}
pub struct Town {
    pub name: String,
    pub context: String,
    pub coords: [i32; 2],
}
fn locations(bytes: &[u8]) -> Option<Vec<Town>> {
    let doc: Value = serde_json::from_slice(bytes).ok()?;
    let Some(items) = doc["results"].as_array() else {
        return Some(vec![]);
    };
    Some(
        items
            .iter()
            .take(5)
            .filter_map(|item| {
                let name = item["name"].as_str()?.chars().take(64).collect();
                let context = ["admin1", "country"]
                    .into_iter()
                    .filter_map(|key| item[key].as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let lat = item["latitude"].as_f64()?;
                let lon = item["longitude"].as_f64()?;
                if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
                    return None;
                }
                Some(Town {
                    name,
                    context,
                    coords: [(lat * 1000.).round() as i32, (lon * 1000.).round() as i32],
                })
            })
            .collect(),
    )
}
pub fn towns(q: &str) -> Option<Vec<Town>> {
    if q.trim().chars().count() < 2 || q.len() > 220 {
        return None;
    }
    let mut encoded = String::new();
    for byte in q.trim().bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte))
        } else {
            use std::fmt::Write;
            write!(&mut encoded, "%{byte:02X}").ok()?;
        }
    }
    let url = wide(format!(
        "https://geocoding-api.open-meteo.com/v1/search?language=en&count=5&name={encoded}"
    ));
    locations(&download(&url)?)
}
fn download(url: &[u16]) -> Option<Vec<u8>> {
    let mut code = 0;
    let first = request(url, &mut code);
    #[cfg(test)]
    eprintln!(
        "First provider response status {code}, size {:?}",
        first.as_ref().map(Vec::len)
    );
    if first.is_some() || !(code == 0 || code == 408 || code >= 500) {
        return first;
    }
    std::thread::sleep(std::time::Duration::from_millis(700));
    request(url, &mut code)
}
fn request(url: &[u16], status: &mut u32) -> Option<Vec<u8>> {
    struct Net(*mut std::ffi::c_void);
    impl Drop for Net {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    InternetCloseHandle(self.0);
                }
            }
        }
    }
    unsafe {
        let session = Net(InternetOpenW(
            w!("Veyra Weather"),
            INTERNET_OPEN_TYPE_PRECONFIG,
            null(),
            null(),
            0,
        ));
        if session.0.is_null() {
            return None;
        }
        for opt in [
            INTERNET_OPTION_CONNECT_TIMEOUT,
            INTERNET_OPTION_RECEIVE_TIMEOUT,
        ] {
            InternetSetOptionW(session.0, opt, (&8000u32 as *const u32).cast(), 4);
        }
        let reply = Net(InternetOpenUrlW(
            session.0,
            url.as_ptr(),
            null(),
            0,
            INTERNET_FLAG_RELOAD
                | INTERNET_FLAG_NO_COOKIES
                | INTERNET_FLAG_NO_CACHE_WRITE
                | INTERNET_FLAG_NO_AUTO_REDIRECT
                | INTERNET_FLAG_NO_AUTH
                | INTERNET_FLAG_NO_UI,
            0,
        ));
        if reply.0.is_null() {
            #[cfg(test)]
            eprintln!("Weather connection failed {}", GetLastError());
            return None;
        }
        let mut code = 0u32;
        let mut len = 4;
        if HttpQueryInfoW(
            reply.0,
            HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
            (&mut code as *mut u32).cast(),
            &mut len,
            null_mut(),
        ) == 0
            || code != 200
        {
            *status = code;
            return None;
        }
        let mut buf = [0u8; 4096];
        let mut bytes = Vec::new();
        while bytes.len() < 131072 {
            let mut n = 0;
            if InternetReadFile(reply.0, buf.as_mut_ptr().cast(), 4096, &mut n) == 0 {
                return None;
            }
            if n == 0 {
                return Some(bytes);
            }
            bytes.extend_from_slice(&buf[..n as usize]);
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_results_only() {
        let places=locations(br#"{"results":[{"name":"Test","latitude":19.9997,"longitude":-13.4561},{"latitude":91,"longitude":1,"name":"Invalid"}]}"#).unwrap();
        assert_eq!(places.len(), 1);
        assert_eq!(places[0].coords, [20000, -13456]);
        assert!(locations(b"{}").unwrap().is_empty());
        assert!(Forecast::parse(b"{}").is_none());
    }
    #[test]
    #[ignore = "Makes two public Open-Meteo test requests without using user settings"]
    fn public_forecast() {
        let towns = towns("London").expect("geocoder");
        let f = forecast(towns.first().unwrap().coords).expect("forecast");
        assert_eq!((f.hours.len(), f.days.len()), (7, 5));
    }
}
