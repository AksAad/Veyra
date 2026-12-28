use super::*;
use serde_json::Value;
pub struct Forecast {
    pub temp: i32,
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
        let mut f = Self {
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
            .position(|v| v.as_str() >= current["time"].as_str())?;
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
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&timezone=auto&current=temperature_2m,relative_humidity_2m,apparent_temperature,wind_speed_10m,weather_code&hourly=temperature_2m,precipitation_probability,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5",
        a as f64 / 1000.,
        b as f64 / 1000.
    ));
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
            INTERNET_FLAG_NO_COOKIES
                | INTERNET_FLAG_NO_CACHE_WRITE
                | INTERNET_FLAG_NO_AUTO_REDIRECT
                | INTERNET_FLAG_NO_AUTH
                | INTERNET_FLAG_NO_UI,
            0,
        ));
        if reply.0.is_null() {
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
                return Forecast::parse(&bytes);
            }
            bytes.extend_from_slice(&buf[..n as usize]);
        }
        None
    }
}
