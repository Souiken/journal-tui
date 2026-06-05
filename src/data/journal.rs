use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use crate::data::timestamp_serde;

#[allow(non_snake_case)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experience {
    pub title: String,
    pub text: String,
    #[serde(rename = "creationDate", deserialize_with = "timestamp_serde::deserialize_timestamp")]
    pub creation_date: u64,
    #[serde(rename = "sortDate", deserialize_with = "timestamp_serde::deserialize_timestamp")]
    pub sort_date: u64,
    #[serde(default)]
    pub isFavorite: bool,
    #[serde(default)]
    pub ingestions: Vec<Ingestion>,
    #[serde(default)]
    pub location: Option<serde_json::Value>,
    #[serde(default)]
    pub ratings: Vec<serde_json::Value>,
    #[serde(default)]
    pub timedNotes: Vec<serde_json::Value>,
}

#[allow(non_snake_case)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingestion {
    #[serde(rename = "substanceName")]
    pub substance_name: String,
    #[serde(deserialize_with = "timestamp_serde::deserialize_timestamp")]
    pub time: u64,
    #[serde(default, deserialize_with = "timestamp_serde::deserialize_optional_timestamp")]
    pub endTime: Option<u64>,
    #[serde(rename = "administrationRoute")]
    pub administration_route: String,
    #[serde(default)]
    pub dose: Option<f64>,
    #[serde(default)]
    pub isDoseAnEstimate: bool,
    #[serde(default)]
    pub estimatedDoseStandardDeviation: Option<f64>,
    #[serde(default)]
    pub units: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub stomachFullness: Option<String>,
    #[serde(default)]
    pub consumerName: Option<String>,
    #[serde(default)]
    pub customUnitId: Option<i32>,
    #[serde(default, deserialize_with = "timestamp_serde::deserialize_optional_timestamp")]
    pub creationDate: Option<u64>,
}

impl Experience {
    pub fn new(title: String) -> Self {
        let now = current_timestamp();
        Self {
            title,
            text: String::new(),
            creation_date: now,
            sort_date: now,
            isFavorite: false,
            ingestions: Vec::new(),
            location: None,
            ratings: Vec::new(),
            timedNotes: Vec::new(),
        }
    }

    pub fn add_ingestion(&mut self, ingestion: Ingestion) {
        self.ingestions.push(ingestion);
    }

    pub fn formatted_date(&self) -> String {
        format_timestamp(self.sort_date)
    }
}

impl Ingestion {
    pub fn new(substance_name: String, dose: f64, units: String, route: String) -> Self {
        let now = current_timestamp();
        Self {
            substance_name,
            time: now,
            endTime: None,
            administration_route: route,
            dose: Some(dose),
            isDoseAnEstimate: false,
            estimatedDoseStandardDeviation: None,
            units: Some(units),
            notes: None,
            stomachFullness: None,
            consumerName: None,
            customUnitId: None,
            creationDate: Some(now),
        }
    }

    #[allow(dead_code)]
    pub fn with_timestamp(substance_name: String, dose: f64, units: String, route: String, timestamp: u64) -> Self {
        let now = current_timestamp();

        Self {
            substance_name,
            time: timestamp,
            endTime: None,
            administration_route: route,
            dose: Some(dose),
            isDoseAnEstimate: false,
            estimatedDoseStandardDeviation: None,
            units: Some(units),
            notes: None,
            stomachFullness: None,
            consumerName: None,
            customUnitId: None,
            creationDate: Some(now),
        }
    }

    pub fn formatted_time(&self) -> String {
        format_timestamp(self.time)
    }

    pub fn dose_string(&self) -> String {
        match (&self.dose, &self.units) {
            (Some(d), Some(u)) => format!("{} {}", d, u),
            (Some(d), None) => format!("{}", d),
            _ => String::new(),
        }
    }
}

fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn format_timestamp(ts: u64) -> String {
    // ts is in milliseconds
    let secs = ts / 1000;
    let dt = Local.timestamp_opt(secs as i64, 0)
        .single()
        .unwrap_or_else(|| Local::now());
    dt.format("%Y-%m-%d %H:%M").to_string()
}

#[allow(dead_code)]
pub fn format_iso8601_display(ts: u64) -> String {
    format_timestamp(ts)
}

#[allow(non_snake_case)]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JournalData {
    pub experiences: Vec<Experience>,
    #[serde(default)]
    pub substanceCompanions: Vec<serde_json::Value>,
    #[serde(default)]
    pub customSubstances: Vec<serde_json::Value>,
    #[serde(default)]
    pub customUnits: Vec<serde_json::Value>,
}

impl JournalData {
    pub fn new() -> Self {
        Self {
            experiences: Vec::new(),
            substanceCompanions: Vec::new(),
            customSubstances: Vec::new(),
            customUnits: Vec::new(),
        }
    }

    #[allow(dead_code)]
    pub fn add_experience(&mut self, exp: Experience) {
        self.experiences.push(exp);
    }

    pub fn get_current_experience(&mut self) -> &mut Experience {
        if self.experiences.is_empty() {
            let exp = Experience::new("New Experience".to_string());
            self.experiences.push(exp);
        }
        self.experiences.last_mut().unwrap()
    }

    pub fn total_ingestions(&self) -> usize {
        self.experiences.iter().map(|e| e.ingestions.len()).sum()
    }

    pub fn delete_ingestion(&mut self, exp_idx: usize, ing_idx: usize) -> bool {
        if let Some(exp) = self.experiences.get_mut(exp_idx) {
            if ing_idx < exp.ingestions.len() {
                exp.ingestions.remove(ing_idx);
                return true;
            }
        }
        false
    }

    pub fn delete_experience(&mut self, exp_idx: usize) -> bool {
        if exp_idx < self.experiences.len() {
            self.experiences.remove(exp_idx);
            return true;
        }
        false
    }

    /// 获取物质的颜色（从 substanceCompanions 中）
    pub fn get_substance_color(&self, substance_name: &str) -> Option<(u8, u8, u8)> {
        for companion in &self.substanceCompanions {
            // 检查 substanceName 或 name 字段
            let name = companion.get("substanceName")
                .or_else(|| companion.get("name"))
                .and_then(|v| v.as_str());

            if let Some(n) = name {
                if n == substance_name {
                    if let Some(color_name) = companion.get("color").and_then(|v| v.as_str()) {
                        return adaptive_color_to_rgb(color_name);
                    }
                }
            }
        }
        None
    }

    /// 保存物质的颜色到 substanceCompanions
    pub fn set_substance_color(&mut self, substance_name: String, color_name: &str) {
        // 查找是否已存在
        for companion in &mut self.substanceCompanions {
            let name = companion.get("substanceName")
                .or_else(|| companion.get("name"))
                .and_then(|v| v.as_str());

            if let Some(n) = name {
                if n == substance_name {
                    // 更新颜色
                    if let Some(obj) = companion.as_object_mut() {
                        obj.insert("color".to_string(), serde_json::json!(color_name));
                    }
                    return;
                }
            }
        }

        // 不存在则创建新的（使用 substanceName 字段以匹配 Android 版本）
        let companion = serde_json::json!({
            "substanceName": substance_name,
            "color": color_name,
        });
        self.substanceCompanions.push(companion);
    }
}

/// AdaptiveColor 枚举，对应 Android 版本
const ADAPTIVE_COLORS: &[(&str, (u8, u8, u8))] = &[
    ("RED", (255, 69, 58)),
    ("ORANGE", (255, 159, 10)),
    ("YELLOW", (255, 214, 10)),
    ("GREEN", (48, 209, 88)),
    ("MINT", (102, 212, 207)),
    ("TEAL", (64, 200, 224)),
    ("CYAN", (100, 210, 255)),
    ("BLUE", (10, 132, 255)),
    ("INDIGO", (94, 92, 230)),
    ("PURPLE", (191, 90, 242)),
    ("PINK", (255, 55, 95)),
    ("BROWN", (172, 142, 104)),
];

fn adaptive_color_to_rgb(color_name: &str) -> Option<(u8, u8, u8)> {
    ADAPTIVE_COLORS.iter()
        .find(|(name, _)| *name == color_name)
        .map(|(_, rgb)| *rgb)
}
