use crate::data::{Ingestion, JournalData, Substance};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Search,
    Journal,
    Stats,
    Safer,
}

impl Tab {
    pub fn all() -> Vec<Tab> {
        vec![Tab::Search, Tab::Journal, Tab::Stats, Tab::Safer]
    }

    #[allow(dead_code)]
    pub fn title(&self) -> &str {
        match self {
            Tab::Search => "Search",
            Tab::Journal => "Journal",
            Tab::Stats => "Stats",
            Tab::Safer => "Safer Use",
        }
    }

    pub fn next(&self) -> Tab {
        match self {
            Tab::Search => Tab::Journal,
            Tab::Journal => Tab::Stats,
            Tab::Stats => Tab::Safer,
            Tab::Safer => Tab::Search,
        }
    }

    pub fn prev(&self) -> Tab {
        match self {
            Tab::Search => Tab::Safer,
            Tab::Journal => Tab::Search,
            Tab::Stats => Tab::Journal,
            Tab::Safer => Tab::Stats,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Main,
    SubstanceDetail,
    AddIngestion,
    EditIngestion,
    ConfirmDelete,
}

#[derive(Debug, Clone)]
pub enum DeleteTarget {
    Experience(usize),
    Ingestion(usize, usize), // (exp_idx, ing_idx)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputField {
    Substance,
    Dose,
    Units,
    Route,
    Time,
}

impl InputField {
    pub fn next(&self) -> Self {
        match self {
            InputField::Substance => InputField::Dose,
            InputField::Dose => InputField::Units,
            InputField::Units => InputField::Route,
            InputField::Route => InputField::Time,
            InputField::Time => InputField::Substance,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            InputField::Substance => InputField::Time,
            InputField::Dose => InputField::Substance,
            InputField::Units => InputField::Dose,
            InputField::Route => InputField::Units,
            InputField::Time => InputField::Route,
        }
    }
}

pub struct IngestionForm {
    pub substance_query: String,
    pub substance_index: usize,
    pub dose: String,
    pub units: String,
    pub route_index: usize,
    pub current_field: InputField,
    pub filtered_substances: Vec<usize>,
    pub time_str: String,  // Format: "YYYY-MM-DD HH:MM" or "HH:MM" (today) or empty (now)
    pub available_routes: Vec<String>,  // 该物质可用的 routes
    pub available_units: Vec<String>,   // 该物质可用的 units
}

impl IngestionForm {
    pub fn new() -> Self {
        Self {
            substance_query: String::new(),
            substance_index: 0,
            dose: String::new(),
            units: "mg".to_string(),
            route_index: 0,
            current_field: InputField::Substance,
            filtered_substances: Vec::new(),
            time_str: String::new(),  // Empty means "now"
            available_routes: Self::routes().iter().map(|s| s.to_string()).collect(),
            available_units: vec!["mg".to_string()],
        }
    }

    pub fn routes() -> Vec<&'static str> {
        vec![
            "Oral",
            "Sublingual",
            "Insufflated",
            "Inhaled",
            "Smoked",
            "Rectal",
            "Transdermal",
            "Intramuscular",
            "Intravenous",
        ]
    }

    pub fn current_route(&self) -> String {
        self.available_routes.get(self.route_index)
            .cloned()
            .unwrap_or_else(|| "Oral".to_string())
    }

    pub fn next_route(&mut self) {
        if !self.available_routes.is_empty() {
            self.route_index = (self.route_index + 1) % self.available_routes.len();
        }
    }

    pub fn prev_route(&mut self) {
        if !self.available_routes.is_empty() {
            self.route_index = self
                .route_index
                .checked_sub(1)
                .unwrap_or(self.available_routes.len() - 1);
        }
    }

    pub fn reset(&mut self) {
        self.substance_query.clear();
        self.substance_index = 0;
        self.dose.clear();
        self.units = "mg".to_string();
        self.route_index = 0;
        self.current_field = InputField::Substance;
        self.filtered_substances.clear();
        self.time_str.clear();
        self.available_routes = Self::routes().iter().map(|s| s.to_string()).collect();
        self.available_units = vec!["mg".to_string()];
    }

    /// 根据选中的物质更新可用的 routes 和 units
    pub fn update_available_options(&mut self, substance: &Substance) {
        // 获取所有可用的 routes
        let mut routes = std::collections::HashSet::new();
        for roa in &substance.roas {
            if let Some(name) = &roa.name {
                routes.insert(name.clone());
            }
        }

        // 如果没有 routes，使用默认的
        if routes.is_empty() {
            self.available_routes = Self::routes().iter().map(|s| s.to_string()).collect();
        } else {
            self.available_routes = routes.into_iter().collect();
            self.available_routes.sort();
        }

        // 获取所有可用的 units
        let mut units = std::collections::HashSet::new();
        for roa in &substance.roas {
            if let Some(dose) = &roa.dose {
                if let Some(unit) = &dose.units {
                    units.insert(unit.clone());
                }
            }
        }

        // 如果没有 units，使用默认的
        if units.is_empty() {
            self.available_units = vec!["mg".to_string()];
        } else {
            self.available_units = units.into_iter().collect();
            self.available_units.sort();
        }

        self.route_index = 0;
    }
}

pub struct App {
    pub running: bool,
    pub current_tab: Tab,
    pub current_screen: Screen,
    pub substances: Vec<Substance>,
    pub filtered_substances: Vec<usize>,
    pub search_query: String,
    pub selected_index: usize,
    pub selected_substance: Option<usize>,
    pub detail_scroll: u16,
    pub show_help: bool,
    pub journal: JournalData,
    pub journal_path: PathBuf,
    pub ingestion_form: IngestionForm,
    pub journal_selected: usize,
    pub journal_search_query: String,
    pub search_focused: bool,
    pub message: Option<(String, bool)>,
    pub delete_target: Option<DeleteTarget>,
    pub editing_ingestion: Option<(usize, usize)>,
}

impl App {
    pub fn new(substances: Vec<Substance>, journal: JournalData, journal_path: PathBuf) -> Self {
        let mut app = Self {
            running: true,
            current_tab: Tab::Search,
            current_screen: Screen::Main,
            substances,
            filtered_substances: vec![],
            search_query: String::new(),
            selected_index: 0,
            selected_substance: None,
            detail_scroll: 0,
            show_help: false,
            journal,
            journal_path,
            ingestion_form: IngestionForm::new(),
            journal_selected: 0,
            journal_search_query: String::new(),
            search_focused: false,
            message: None,
            delete_target: None,
            editing_ingestion: None,
        };
        app.filter_substances();
        app
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn next_tab(&mut self) {
        self.current_tab = self.current_tab.next();
    }

    pub fn prev_tab(&mut self) {
        self.current_tab = self.current_tab.prev();
    }

    pub fn filter_substances(&mut self) {
        let mut filtered: Vec<(usize, Option<u64>)> = self
            .substances
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                if self.search_query.is_empty() {
                    true
                } else {
                    s.matches_query(&self.search_query)
                }
            })
            .map(|(i, s)| {
                // 获取该物质最后一次的 ingestion 时间
                let last_time = self.journal.experiences.iter()
                    .rev()
                    .flat_map(|e| e.ingestions.iter())
                    .find(|ing| ing.substance_name == s.name)
                    .map(|ing| ing.time);
                (i, last_time)
            })
            .collect();

        // 按最后使用时间排序：有使用记录的排在前面，越最近越靠前
        filtered.sort_by(|a, b| {
            match (b.1, a.1) {
                (Some(b_time), Some(a_time)) => b_time.cmp(&a_time),  // 都有记录，按时间倒序
                (Some(_), None) => std::cmp::Ordering::Greater,        // b 有记录，a 没有，b 靠前
                (None, Some(_)) => std::cmp::Ordering::Less,           // a 有记录，b 没有，a 靠前
                (None, None) => std::cmp::Ordering::Equal,             // 都没有记录，保持原序
            }
        });

        self.filtered_substances = filtered.into_iter().map(|(i, _)| i).collect();
        self.selected_index = 0;
    }

    pub fn select_next(&mut self) {
        match self.current_tab {
            Tab::Search => {
                if !self.filtered_substances.is_empty() {
                    self.selected_index = (self.selected_index + 1) % self.filtered_substances.len();
                }
            }
            Tab::Journal => {
                let total = self.journal.experiences.iter().map(|e| e.ingestions.len()).sum::<usize>()
                    + self.journal.experiences.len();
                if total > 0 {
                    self.journal_selected = (self.journal_selected + 1) % total;
                }
            }
            _ => {}
        }
    }

    pub fn select_prev(&mut self) {
        match self.current_tab {
            Tab::Search => {
                if !self.filtered_substances.is_empty() {
                    self.selected_index = self
                        .selected_index
                        .checked_sub(1)
                        .unwrap_or(self.filtered_substances.len() - 1);
                }
            }
            Tab::Journal => {
                let total = self.journal.experiences.iter().map(|e| e.ingestions.len()).sum::<usize>()
                    + self.journal.experiences.len();
                if total > 0 {
                    self.journal_selected = self
                        .journal_selected
                        .checked_sub(1)
                        .unwrap_or(total - 1);
                }
            }
            _ => {}
        }
    }

    pub fn open_detail(&mut self) {
        if let Some(&idx) = self.filtered_substances.get(self.selected_index) {
            self.selected_substance = Some(idx);
            self.current_screen = Screen::SubstanceDetail;
            self.detail_scroll = 0;
        }
    }

    pub fn close_detail(&mut self) {
        self.current_screen = Screen::Main;
        self.selected_substance = None;
    }

    pub fn scroll_detail_down(&mut self) {
        self.detail_scroll = self.detail_scroll.saturating_add(1);
    }

    pub fn scroll_detail_up(&mut self) {
        self.detail_scroll = self.detail_scroll.saturating_sub(1);
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    pub fn push_char(&mut self, c: char) {
        self.search_query.push(c);
        self.filter_substances();
    }

    pub fn pop_char(&mut self) {
        self.search_query.pop();
        self.filter_substances();
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.filter_substances();
    }

    // Journal 搜索方法
    pub fn journal_push_char(&mut self, c: char) {
        self.journal_search_query.push(c);
    }

    pub fn journal_pop_char(&mut self) {
        self.journal_search_query.pop();
    }

    pub fn journal_clear_search(&mut self) {
        self.journal_search_query.clear();
    }

    // Ingestion form methods
    pub fn open_add_ingestion(&mut self) {
        self.ingestion_form.reset();
        self.ingestion_form.filtered_substances = (0..self.substances.len()).collect();
        self.current_screen = Screen::AddIngestion;
    }

    pub fn open_add_ingestion_with_substance(&mut self, substance_idx: usize) {
        self.ingestion_form.reset();
        self.ingestion_form.filtered_substances = (0..self.substances.len()).collect();

        // Pre-select the substance
        let substance_name = &self.substances[substance_idx].name;
        self.ingestion_form.substance_query = substance_name.clone();

        // Find the index in filtered list
        if let Some(pos) = self.ingestion_form.filtered_substances.iter().position(|&i| i == substance_idx) {
            self.ingestion_form.substance_index = pos;
        }

        // 更新可用的 routes 和 units
        self.ingestion_form.update_available_options(&self.substances[substance_idx]);

        // Move to dose field
        self.ingestion_form.current_field = InputField::Dose;
        self.current_screen = Screen::AddIngestion;
    }

    pub fn close_add_ingestion(&mut self) {
        self.current_screen = Screen::Main;
    }

    pub fn filter_form_substances(&mut self) {
        if self.ingestion_form.substance_query.is_empty() {
            self.ingestion_form.filtered_substances = (0..self.substances.len()).collect();
        } else {
            self.ingestion_form.filtered_substances = self
                .substances
                .iter()
                .enumerate()
                .filter(|(_, s)| s.matches_query(&self.ingestion_form.substance_query))
                .map(|(i, _)| i)
                .collect();
        }
        self.ingestion_form.substance_index = 0;
    }

    pub fn form_next_field(&mut self) {
        self.ingestion_form.current_field = self.ingestion_form.current_field.next();
    }

    pub fn form_prev_field(&mut self) {
        self.ingestion_form.current_field = self.ingestion_form.current_field.prev();
    }

    pub fn form_push_char(&mut self, c: char) {
        match self.ingestion_form.current_field {
            InputField::Substance => {
                self.ingestion_form.substance_query.push(c);
                self.filter_form_substances();
            }
            InputField::Dose => {
                if c.is_ascii_digit() || c == '.' {
                    self.ingestion_form.dose.push(c);
                }
            }
            InputField::Units => {
                self.ingestion_form.units.push(c);
            }
            InputField::Route => {}
            InputField::Time => {
                // Allow digits, colon, dash, space for datetime format
                if c.is_ascii_digit() || c == ':' || c == '-' || c == ' ' {
                    self.ingestion_form.time_str.push(c);
                }
            }
        }
    }

    pub fn form_pop_char(&mut self) {
        match self.ingestion_form.current_field {
            InputField::Substance => {
                self.ingestion_form.substance_query.pop();
                self.filter_form_substances();
            }
            InputField::Dose => {
                self.ingestion_form.dose.pop();
            }
            InputField::Units => {
                self.ingestion_form.units.pop();
            }
            InputField::Route => {}
            InputField::Time => {
                self.ingestion_form.time_str.pop();
            }
        }
    }

    pub fn form_select_next(&mut self) {
        match self.ingestion_form.current_field {
            InputField::Substance => {
                if !self.ingestion_form.filtered_substances.is_empty() {
                    self.ingestion_form.substance_index =
                        (self.ingestion_form.substance_index + 1) % self.ingestion_form.filtered_substances.len();
                    // 更新可用的 routes 和 units
                    let substance_idx = self.ingestion_form.filtered_substances[self.ingestion_form.substance_index];
                    self.ingestion_form.update_available_options(&self.substances[substance_idx]);
                }
            }
            InputField::Route => {
                self.ingestion_form.next_route();
            }
            _ => {}
        }
    }

    pub fn form_select_prev(&mut self) {
        match self.ingestion_form.current_field {
            InputField::Substance => {
                if !self.ingestion_form.filtered_substances.is_empty() {
                    self.ingestion_form.substance_index = self
                        .ingestion_form
                        .substance_index
                        .checked_sub(1)
                        .unwrap_or(self.ingestion_form.filtered_substances.len() - 1);
                    // 更新可用的 routes 和 units
                    let substance_idx = self.ingestion_form.filtered_substances[self.ingestion_form.substance_index];
                    self.ingestion_form.update_available_options(&self.substances[substance_idx]);
                }
            }
            InputField::Route => {
                self.ingestion_form.prev_route();
            }
            _ => {}
        }
    }

    pub fn submit_ingestion(&mut self) -> bool {
        // Validate
        let substance_idx = self
            .ingestion_form
            .filtered_substances
            .get(self.ingestion_form.substance_index)
            .copied();

        let substance_name = match substance_idx {
            Some(idx) => self.substances[idx].name.clone(),
            None => {
                self.message = Some(("Please select a substance".to_string(), true));
                return false;
            }
        };

        let dose: f64 = match self.ingestion_form.dose.parse() {
            Ok(d) if d > 0.0 => d,
            _ => {
                self.message = Some(("Please enter a valid dose".to_string(), true));
                return false;
            }
        };

        if self.ingestion_form.units.is_empty() {
            self.message = Some(("Please enter units".to_string(), true));
            return false;
        }

        // Parse time if provided, otherwise use now
        let timestamp = if self.ingestion_form.time_str.is_empty() {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64
        } else {
            match parse_datetime(&self.ingestion_form.time_str) {
                Some(ts) => ts,
                None => {
                    self.message = Some(("Format: YYYY-MM-DD HH:MM or HH:MM".to_string(), true));
                    return false;
                }
            }
        };

        let mut ingestion = Ingestion::new(
            substance_name.clone(),
            dose,
            self.ingestion_form.units.clone(),
            self.ingestion_form.current_route().to_string(),
        );
        ingestion.time = timestamp;

        // 检查当天是否有 experience，如果没有就创建一个新的
        let today_date = {
            use chrono::{Local, Datelike, Timelike};
            let local_time = Local::now();
            let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            let month_name = months[(local_time.month() - 1) as usize];
            format!("{:02} {} {}", local_time.day(), month_name, local_time.year())
        };

        let has_today_experience = self.journal.experiences.iter()
            .any(|exp| exp.title == today_date);

        if !has_today_experience {
            // 创建新的 experience
            let new_exp = crate::data::Experience::new(today_date);
            self.journal.experiences.push(new_exp);
        }

        // Add to current experience
        let exp = self.journal.get_current_experience();
        exp.add_ingestion(ingestion);

        // 如果物质没有颜色记录，生成随机颜色并保存
        if self.journal.get_substance_color(&substance_name).is_none() {
            let random_color = generate_random_color();
            self.journal.set_substance_color(substance_name.clone(), random_color);
        }

        // Save
        if let Err(e) = crate::data::save_journal(&self.journal_path, &self.journal) {
            self.message = Some((format!("Failed to save: {}", e), true));
            return false;
        }

        self.message = Some((format!("Added {} {} {}", dose, self.ingestion_form.units, substance_name), false));
        self.close_add_ingestion();
        self.current_tab = Tab::Journal;
        true
    }

    pub fn clear_message(&mut self) {
        self.message = None;
    }

    // Delete methods
    pub fn request_delete(&mut self) {
        // Find what's selected in journal view
        let target = self.get_selected_journal_item();
        if let Some(t) = target {
            self.delete_target = Some(t);
            self.current_screen = Screen::ConfirmDelete;
        }
    }

    fn get_selected_journal_item(&self) -> Option<DeleteTarget> {
        let mut idx = 0;
        // 反向遍历，和 UI 显示一致
        for (exp_idx, exp) in self.journal.experiences.iter().enumerate().rev() {
            if idx == self.journal_selected {
                return Some(DeleteTarget::Experience(exp_idx));
            }
            idx += 1;

            for (ing_idx, _ing) in exp.ingestions.iter().enumerate() {
                if idx == self.journal_selected {
                    return Some(DeleteTarget::Ingestion(exp_idx, ing_idx));
                }
                idx += 1;
            }
            idx += 1; // Empty line
        }
        None
    }

    pub fn confirm_delete(&mut self) {
        if let Some(ref target) = self.delete_target.take() {
            let deleted = match target {
                DeleteTarget::Experience(idx) => self.journal.delete_experience(*idx),
                DeleteTarget::Ingestion(exp_idx, ing_idx) => {
                    let result = self.journal.delete_ingestion(*exp_idx, *ing_idx);

                    // 如果删除成功，检查该 experience 是否为空，如果为空就删除它
                    if result && *exp_idx < self.journal.experiences.len() {
                        if self.journal.experiences[*exp_idx].ingestions.is_empty() {
                            self.journal.delete_experience(*exp_idx);
                        }
                    }

                    result
                }
            };

            if deleted {
                if let Err(e) = crate::data::save_journal(&self.journal_path, &self.journal) {
                    self.message = Some((format!("Failed to save: {}", e), true));
                } else {
                    self.message = Some(("Deleted".to_string(), false));
                }
                // Adjust selection
                let max_idx = self.journal_item_count().saturating_sub(1);
                if self.journal_selected > max_idx {
                    self.journal_selected = max_idx;
                }
            }
        }
        self.current_screen = Screen::Main;
    }

    pub fn cancel_delete(&mut self) {
        self.delete_target = None;
        self.current_screen = Screen::Main;
    }

    fn journal_item_count(&self) -> usize {
        let mut count = 0;
        for exp in &self.journal.experiences {
            count += 1; // Experience header
            count += exp.ingestions.len();
            count += 1; // Empty line
        }
        count
    }

    // Edit methods
    pub fn request_edit(&mut self) {
        // Find selected ingestion
        if let Some(DeleteTarget::Ingestion(exp_idx, ing_idx)) = self.get_selected_journal_item() {
            // Find the ingestion and populate form
            if let Some(exp) = self.journal.experiences.get(exp_idx) {
                if let Some(ing) = exp.ingestions.get(ing_idx) {
                    self.ingestion_form.reset();
                    self.ingestion_form.substance_query = ing.substance_name.clone();
                    self.ingestion_form.dose = ing.dose.map(|d| d.to_string()).unwrap_or_default();
                    self.ingestion_form.units = ing.units.clone().unwrap_or_default();

                    // Find route index
                    let routes = IngestionForm::routes();
                    self.ingestion_form.route_index = routes.iter()
                        .position(|r| r.to_lowercase() == ing.administration_route.to_lowercase())
                        .unwrap_or(0);

                    // Format time from timestamp
                    use chrono::{Local, TimeZone};
                    let secs = ing.time / 1000;
                    let dt = Local.timestamp_opt(secs as i64, 0).single();
                    if let Some(dt) = dt {
                        self.ingestion_form.time_str = dt.format("%Y-%m-%d %H:%M").to_string();
                    }

                    // Find substance in list
                    self.ingestion_form.filtered_substances = (0..self.substances.len()).collect();
                    if let Some(pos) = self.substances.iter().position(|s| s.name == ing.substance_name) {
                        self.ingestion_form.substance_index = pos;
                    }

                    self.ingestion_form.current_field = InputField::Dose;
                    self.editing_ingestion = Some((exp_idx, ing_idx));
                    self.current_screen = Screen::EditIngestion;
                }
            }
        } else {
            self.message = Some(("Select an ingestion to edit".to_string(), true));
        }
    }

    pub fn submit_edit(&mut self) -> bool {
        let (exp_idx, ing_idx) = match self.editing_ingestion {
            Some(ids) => ids,
            None => return false,
        };

        // Validate
        let substance_idx = self.ingestion_form.filtered_substances
            .get(self.ingestion_form.substance_index)
            .copied();

        let substance_name = match substance_idx {
            Some(idx) => self.substances[idx].name.clone(),
            None => {
                self.message = Some(("Please select a substance".to_string(), true));
                return false;
            }
        };

        let dose: f64 = match self.ingestion_form.dose.parse() {
            Ok(d) if d > 0.0 => d,
            _ => {
                self.message = Some(("Please enter a valid dose".to_string(), true));
                return false;
            }
        };

        if self.ingestion_form.units.is_empty() {
            self.message = Some(("Please enter units".to_string(), true));
            return false;
        }

        // Parse time
        let timestamp = if self.ingestion_form.time_str.is_empty() {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64
        } else {
            match parse_datetime(&self.ingestion_form.time_str) {
                Some(ts) => ts,
                None => {
                    self.message = Some(("Format: YYYY-MM-DD HH:MM or HH:MM".to_string(), true));
                    return false;
                }
            }
        };

        // Update the ingestion
        if let Some(exp) = self.journal.experiences.get_mut(exp_idx) {
            if let Some(ing) = exp.ingestions.get_mut(ing_idx) {
                ing.substance_name = substance_name.clone();
                ing.dose = Some(dose);
                ing.units = Some(self.ingestion_form.units.clone());
                ing.administration_route = self.ingestion_form.current_route().to_string();
                ing.time = timestamp;
            }
            // 更新 experience 的 sortDate 为最新的 ingestion 时间
            if let Some(latest_ing) = exp.ingestions.iter().max_by_key(|i| i.time) {
                exp.sort_date = latest_ing.time;
            }
        }

        // Save
        if let Err(e) = crate::data::save_journal(&self.journal_path, &self.journal) {
            self.message = Some((format!("Failed to save: {}", e), true));
            return false;
        }

        // 重新加载 journal 以确保数据一致
        match crate::data::load_journal(&self.journal_path) {
            Ok(journal) => {
                self.journal = journal;
            }
            Err(e) => {
                self.message = Some((format!("Failed to reload: {}", e), true));
                return false;
            }
        }

        self.message = Some(("Updated".to_string(), false));
        self.close_edit();
        true
    }

    pub fn close_edit(&mut self) {
        self.editing_ingestion = None;
        self.current_screen = Screen::Main;
    }
}

/// Parse datetime string in various formats:
/// - "YYYY-MM-DD HH:MM" -> full datetime
/// - "HH:MM" -> today at that time
#[allow(dead_code)]
fn parse_datetime(s: &str) -> Option<u64> {
    use chrono::{Local, NaiveDateTime, NaiveTime, TimeZone};

    let s = s.trim();

    // Try full datetime format: "YYYY-MM-DD HH:MM"
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M") {
        return Local.from_local_datetime(&dt).single().map(|d| (d.timestamp() as u64) * 1000);
    }

    // Try time only format: "HH:MM" (use today's date)
    if let Ok(time) = NaiveTime::parse_from_str(s, "%H:%M") {
        let today = Local::now().date_naive();
        let dt = today.and_time(time);
        return Local.from_local_datetime(&dt).single().map(|d| (d.timestamp() as u64) * 1000);
    }

    None
}

/// 生成随机颜色名称（从 AdaptiveColor 中选择）
fn generate_random_color() -> &'static str {
    const COLORS: &[&str] = &[
        "RED", "ORANGE", "YELLOW", "GREEN", "MINT", "TEAL",
        "CYAN", "BLUE", "INDIGO", "PURPLE", "PINK", "BROWN",
    ];

    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();

    let idx = (nanos as usize) % COLORS.len();
    COLORS[idx]
}
