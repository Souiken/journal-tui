use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct SubstanceFile {
    pub categories: Vec<Category>,
    pub substances: Vec<Substance>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Category {
    pub name: String,
    pub description: Option<String>,
    pub url: Option<String>,
    pub color: Option<i64>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Substance {
    pub name: String,
    #[serde(default)]
    pub common_names: Vec<String>,
    pub url: Option<String>,
    #[serde(default)]
    pub is_approved: bool,
    pub tolerance: Option<Tolerance>,
    #[serde(default)]
    pub cross_tolerances: Vec<String>,
    pub addiction_potential: Option<String>,
    #[serde(default)]
    pub toxicities: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    pub summary: Option<String>,
    pub effects_summary: Option<String>,
    pub dosage_remark: Option<String>,
    pub general_risks: Option<String>,
    pub longterm_risks: Option<String>,
    #[serde(default)]
    pub safer_use: Vec<String>,
    pub interactions: Option<Interactions>,
    #[serde(default)]
    pub roas: Vec<Roa>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Tolerance {
    pub full: Option<String>,
    pub half: Option<String>,
    pub zero: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Interactions {
    #[serde(default)]
    pub dangerous: Vec<String>,
    #[serde(default)]
    pub unsafe_interactions: Vec<String>,
    #[serde(default)]
    pub uncertain: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Roa {
    pub name: Option<String>,
    pub dose: Option<RoaDose>,
    pub duration: Option<RoaDuration>,
    pub bioavailability: Option<Bioavailability>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoaDose {
    pub units: Option<String>,
    pub threshold: Option<f64>,
    pub light: Option<DoseRange>,
    pub common: Option<DoseRange>,
    pub strong: Option<DoseRange>,
    pub heavy: Option<f64>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct DoseRange {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct RoaDuration {
    pub onset: Option<DurationRange>,
    pub comeup: Option<DurationRange>,
    pub peak: Option<DurationRange>,
    pub offset: Option<DurationRange>,
    pub total: Option<DurationRange>,
    pub afterglow: Option<DurationRange>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct DurationRange {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub units: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct Bioavailability {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl Substance {
    pub fn matches_query(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        if self.name.to_lowercase().contains(&query) {
            return true;
        }
        for cn in &self.common_names {
            if cn.to_lowercase().contains(&query) {
                return true;
            }
        }
        false
    }

    pub fn get_primary_category(&self) -> Option<&str> {
        self.categories.first().map(|s| s.as_str())
    }
}

impl RoaDose {
    pub fn format_range(&self) -> String {
        let mut parts = vec![];
        if let Some(t) = self.threshold {
            parts.push(format!("Threshold: {}", t));
        }
        if let Some(ref l) = self.light {
            if let (Some(min), Some(max)) = (l.min, l.max) {
                parts.push(format!("Light: {}-{}", min, max));
            }
        }
        if let Some(ref c) = self.common {
            if let (Some(min), Some(max)) = (c.min, c.max) {
                parts.push(format!("Common: {}-{}", min, max));
            }
        }
        if let Some(ref s) = self.strong {
            if let (Some(min), Some(max)) = (s.min, s.max) {
                parts.push(format!("Strong: {}-{}", min, max));
            }
        }
        if let Some(h) = self.heavy {
            parts.push(format!("Heavy: {}+", h));
        }
        let units = self.units.as_deref().unwrap_or("mg");
        if parts.is_empty() {
            "No dose info".to_string()
        } else {
            format!("{} ({})", parts.join(" | "), units)
        }
    }
}

impl DurationRange {
    pub fn format(&self) -> String {
        match (self.min, self.max, &self.units) {
            (Some(min), Some(max), Some(units)) => format!("{}-{} {}", min, max, units),
            (Some(min), None, Some(units)) => format!("{}+ {}", min, units),
            (None, Some(max), Some(units)) => format!("<{} {}", max, units),
            _ => "Unknown".to_string(),
        }
    }

    /// Convert to hours based on units field
    pub fn to_hours(&self) -> Option<(f64, f64)> {
        let units = self.units.as_deref().unwrap_or("minutes");
        let multiplier = match units.to_lowercase().as_str() {
            "seconds" => 1.0 / 3600.0,
            "minutes" => 1.0 / 60.0,
            "hours" => 1.0,
            "days" => 24.0,
            _ => 1.0 / 60.0, // default to minutes
        };

        let min_h = self.min.map(|v| v * multiplier);
        let max_h = self.max.map(|v| v * multiplier);

        match (min_h, max_h) {
            (Some(min), Some(max)) => Some((min, max)),
            (Some(min), None) => Some((min, min * 1.5)),
            (None, Some(max)) => Some((max * 0.5, max)),
            (None, None) => None,
        }
    }

    /// Get average value in hours
    pub fn avg_hours(&self) -> Option<f64> {
        self.to_hours().map(|(min, max)| (min + max) / 2.0)
    }
}
