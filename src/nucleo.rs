//! Historic roads core: age, heritage density, drive time, preservation priority.
use crate::json::Value;

pub const REFERENCE_YEAR: i64 = 2026;

#[derive(Debug, Clone)]
pub struct RoadResult {
    pub name: String,
    pub built_year: i64,
    pub age: i64,
    pub length_km: f64,
    pub drive_hours: f64,
    pub density: f64,
    pub condition: i64,
    pub priority: f64,
    pub tag: &'static str,
}

#[derive(Debug, Clone)]
pub struct AtlasResult {
    pub roads: Vec<RoadResult>,
    pub total_km: f64,
    pub oldest_year: i64,
    pub total_sites: i64,
    pub avg_priority: f64,
    pub warnings: Vec<&'static str>,
}

pub fn surface_speed(surface: &str) -> Result<f64, String> {
    match surface {
        "paved" => Ok(55.0),
        "gravel" => Ok(30.0),
        "dirt" => Ok(18.0),
        other => Err(format!("unknown surface '{other}' (paved|gravel|dirt)")),
    }
}

/// Priority = 2*density + 3*(6-condition) + min(age/100, 8).
pub fn priority(density: f64, condition: i64, age: i64) -> f64 {
    let raw = 2.0 * density + 3.0 * (6 - condition) as f64 + (age as f64 / 100.0).min(8.0);
    (raw * 10.0).round() / 10.0
}

pub fn atlas(input: &Value) -> Result<AtlasResult, String> {
    let roads = input.get("roads").and_then(Value::as_arr)
        .ok_or("input must have a 'roads' array")?;
    if roads.is_empty() { return Err("at least one road is required".into()); }
    let mut warnings: Vec<&'static str> = Vec::new();
    let warn = |code: &'static str, warnings: &mut Vec<&'static str>| {
        if !warnings.contains(&code) { warnings.push(code); }
    };
    let mut out = Vec::new();
    let mut total_sites = 0i64;
    for r in roads {
        let name = r.get("name").and_then(Value::as_str).ok_or("road missing name")?.to_string();
        let built = r.get("built_year").and_then(Value::as_f64).ok_or("road missing built_year")? as i64;
        let length = r.get("length_km").and_then(Value::as_f64).ok_or("road missing length_km")?;
        if length <= 0.0 { return Err(format!("{name}: length_km must be > 0")); }
        let surface = r.get("surface").and_then(Value::as_str).unwrap_or("paved");
        let speed = surface_speed(surface)?;
        let condition = r.get("condition").and_then(Value::as_f64).unwrap_or(3.0) as i64;
        if !(1..=5).contains(&condition) { return Err(format!("{name}: condition must be 1-5")); }
        let sites = r.get("heritage_sites").and_then(Value::as_f64).unwrap_or(0.0) as i64;
        total_sites += sites;
        let age = REFERENCE_YEAR - built;
        let density = ((sites as f64 / length * 100.0) * 10.0).round() / 10.0;
        let drive = ((length / speed) * 10.0).round() / 10.0;
        let prio = priority(density, condition, age);
        if condition <= 2 { warn("warn_condition", &mut warnings); }
        if surface == "dirt" { warn("warn_dirt", &mut warnings); }
        if drive > 8.0 { warn("warn_long", &mut warnings); }
        let tag = if prio >= 25.0 { "tag_preserve" } else if prio >= 15.0 { "tag_watch" } else { "tag_stable" };
        out.push(RoadResult { name, built_year: built, age, length_km: length,
            drive_hours: drive, density, condition, priority: prio, tag });
    }
    out.sort_by(|a, b| b.priority.partial_cmp(&a.priority).unwrap_or(std::cmp::Ordering::Equal));
    let total_km: f64 = out.iter().map(|r| r.length_km).sum();
    let oldest_year = out.iter().map(|r| r.built_year).min().unwrap_or(REFERENCE_YEAR);
    let avg_priority = ((out.iter().map(|r| r.priority).sum::<f64>() / out.len() as f64) * 10.0).round() / 10.0;
    Ok(AtlasResult { roads: out, total_km, oldest_year, total_sites, avg_priority, warnings })
}

pub const DEMO_JSON: &str = "{\"roads\": [{\"name\": \"Royal Ridge Road\", \"built_year\": 1877, \"length_km\": 412, \"surface\": \"gravel\", \"condition\": 2, \"heritage_sites\": 38, \"stops\": 14}, {\"name\": \"Old Salt Route\", \"built_year\": 1903, \"length_km\": 268, \"surface\": \"dirt\", \"condition\": 2, \"heritage_sites\": 29, \"stops\": 11}, {\"name\": \"Coastal Post Road\", \"built_year\": 1926, \"length_km\": 356, \"surface\": \"paved\", \"condition\": 4, \"heritage_sites\": 24, \"stops\": 18}, {\"name\": \"Desert Telegraph Road\", \"built_year\": 1911, \"length_km\": 624, \"surface\": \"dirt\", \"condition\": 3, \"heritage_sites\": 17, \"stops\": 9}, {\"name\": \"Imperial Stone Highway\", \"built_year\": 1898, \"length_km\": 890, \"surface\": \"paved\", \"condition\": 3, \"heritage_sites\": 31, \"stops\": 22}, {\"name\": \"Forest Timber Road\", \"built_year\": 1948, \"length_km\": 290, \"surface\": \"gravel\", \"condition\": 5, \"heritage_sites\": 9, \"stops\": 7}]}";
