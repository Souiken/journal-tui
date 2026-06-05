use crate::app::{App, InputField, Screen, Tab};
use chrono::{Local, Timelike};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Clear, Dataset, GraphType, List, ListItem, ListState, Paragraph, Tabs, Wrap},
    Frame,
};

mod colors {
    use ratatui::style::Color;

    pub const PRIMARY: Color = Color::Rgb(51, 153, 255);      // 3399FF
    // pub const PRIMARY: Color = Color::Rgb(126, 87, 194);      // Deep Purple

    pub const PSYCHEDELIC: Color = Color::Rgb(126, 87, 194);
    pub const STIMULANT: Color = Color::Rgb(239, 83, 80);
    pub const DEPRESSANT: Color = Color::Rgb(66, 165, 245);
    pub const DISSOCIATIVE: Color = Color::Rgb(38, 198, 218);
    pub const OPIOID: Color = Color::Rgb(141, 110, 99);
    pub const CANNABINOID: Color = Color::Rgb(102, 187, 106);
    pub const ENTACTOGEN: Color = Color::Rgb(236, 64, 122);
    pub const DANGEROUS: Color = Color::Rgb(244, 67, 54);
    pub const UNSAFE: Color = Color::Rgb(255, 152, 0);
    pub const UNCERTAIN: Color = Color::Rgb(255, 193, 7);
    pub const SAFE: Color = Color::Rgb(76, 175, 80);

    /// 根据背景色计算合适的前景色（黑色或白色）
    pub fn get_text_color(bg: Color) -> Color {
        match bg {
            Color::Rgb(r, g, b) => {
                // 使用相对亮度公式计算背景色的亮度
                let luminance = 0.299 * (r as f64) + 0.587 * (g as f64) + 0.114 * (b as f64);
                // 如果亮度 > 128，使用黑色；否则使用白色
                if luminance > 128.0 {
                    Color::Black
                } else {
                    Color::White
                }
            }
            _ => Color::White,
        }
    }
}

pub fn get_category_color(category: &str) -> Color {
    match category {
        "psychedelic" => colors::PSYCHEDELIC,
        "stimulant" => colors::STIMULANT,
        "depressant" => colors::DEPRESSANT,
        "dissociative" => colors::DISSOCIATIVE,
        "opioid" => colors::OPIOID,
        "cannabinoid" => colors::CANNABINOID,
        "entactogen" => colors::ENTACTOGEN,
        _ => Color::Gray,
    }
}

/// AdaptiveColor 转换为 RGB
fn adaptive_color_to_rgb(color_name: &str) -> Option<(u8, u8, u8)> {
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

    ADAPTIVE_COLORS.iter()
        .find(|(name, _)| *name == color_name)
        .map(|(_, rgb)| *rgb)
}

pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header/Tabs
            Constraint::Min(0),    // Content
            Constraint::Length(1), // Footer
        ])
        .split(frame.area());

    draw_header(frame, app, chunks[0]);

    match app.current_screen {
        Screen::Main => draw_main_content(frame, app, chunks[1]),
        Screen::SubstanceDetail => draw_detail(frame, app, chunks[1]),
        Screen::AddIngestion => draw_add_ingestion(frame, app, chunks[1], " Add Ingestion "),
        Screen::EditIngestion => draw_add_ingestion(frame, app, chunks[1], " Edit Ingestion "),
        Screen::ConfirmDelete => {
            draw_main_content(frame, app, chunks[1]);
            draw_confirm_delete(frame, app);
        }
    }

    draw_footer(frame, app, chunks[2]);

    if app.show_help {
        draw_help_popup(frame);
    }

    // Draw message if present
    if let Some((ref msg, is_error)) = app.message {
        draw_message(frame, msg, is_error);
    }
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let tab_info: Vec<(&str, &str)> = vec![
        ("Search", "1"),
        ("Journal", "2"),
        ("Stats", "3"),
        ("Safer Use", "4"),
    ];

    let titles: Vec<Line> = Tab::all()
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (title, key) = tab_info[i];
            let is_selected = *t == app.current_tab;

            if is_selected {
                Line::from(vec![
                    Span::styled(format!(" {} ", title), Style::default().fg(colors::PRIMARY).bold()),
                    Span::styled(format!("({})", key), Style::default().fg(Color::DarkGray)),
                    Span::raw(" "),
                ])
            } else {
                Line::from(vec![
                    Span::styled(format!(" {} ", title), Style::default().fg(Color::Gray)),
                    Span::styled(format!("({})", key), Style::default().fg(Color::DarkGray)),
                    Span::raw(" "),
                ])
            }
        })
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .title(" PsychonautWiki Journal TUI ")
                .title_style(Style::default().fg(colors::PRIMARY).bold()),
        )
        .highlight_style(Style::default().fg(colors::PRIMARY))
        .select(Tab::all().iter().position(|&t| t == app.current_tab).unwrap_or(0));

    frame.render_widget(tabs, area);
}

fn draw_main_content(frame: &mut Frame, app: &App, area: Rect) {
    match app.current_tab {
        Tab::Search => draw_search_tab(frame, app, area),
        Tab::Journal => draw_journal_tab(frame, app, area),
        Tab::Stats => draw_stats_tab(frame, app, area),
        Tab::Safer => draw_safer_tab(frame, area),
    }
}

fn draw_search_tab(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Search input
            Constraint::Min(0),    // Results list
        ])
        .split(area);

    // Search input
    let search_block = Block::default()
        .borders(Borders::ALL)
        .border_style(if app.search_focused {
            Style::default().fg(colors::PRIMARY).bold()
        } else {
            Style::default().fg(Color::Gray)
        })
        .title(" Search (type to filter) ");

    let search_text = if app.search_query.is_empty() {
        Span::styled("Type to search...", Style::default().fg(Color::DarkGray))
    } else {
        Span::raw(&app.search_query)
    };

    let search_input = Paragraph::new(search_text)
        .block(search_block)
        .style(Style::default());

    frame.render_widget(search_input, chunks[0]);

    // 显示光标
    if app.search_focused {
        frame.set_cursor(
            chunks[0].x + app.search_query.len() as u16 + 1,
            chunks[0].y + 1,
        );
    }

    // Calculate visible area height (subtract 2 for borders), each item takes 2 lines
    let visible_height = chunks[1].height.saturating_sub(2) as usize;
    let visible_items = visible_height / 2;

    // Calculate scroll offset to keep selected item visible
    let scroll_offset = if visible_items > 0 {
        let selected = app.selected_index;
        if selected >= visible_items {
            selected - visible_items + 1
        } else {
            0
        }
    } else {
        0
    };

    // Results list with scroll - two lines per item
    let items: Vec<ListItem> = app
        .filtered_substances
        .iter()
        .enumerate()
        .skip(scroll_offset)
        .take(visible_items)
        .map(|(i, &idx)| {
            let substance = &app.substances[idx];
            let is_selected = i == app.selected_index;

            // 先从 substanceCompanions 中获取颜色，没有则使用分类颜色
            let cat_color = if let Some(color) = app.journal.get_substance_color(&substance.name) {
                Color::Rgb(color.0, color.1, color.2)
            } else {
                substance
                    .get_primary_category()
                    .map(get_category_color)
                    .unwrap_or(Color::Gray)
            };

            let name_style = if is_selected {
                Style::default().fg(Color::White).bold()
            } else {
                Style::default().fg(Color::White)
            };

            // First line: name and aliases
            let mut name_spans = vec![
                Span::styled("│", Style::default().fg(cat_color)),
                Span::raw(" "),
                Span::styled(&substance.name, name_style),
            ];

            // Add aliases if available
            if !substance.common_names.is_empty() {
                let aliases: String = substance.common_names.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                name_spans.push(Span::styled(format!(" ({})", aliases), Style::default().fg(Color::DarkGray)));
            }

            let line1 = Line::from(name_spans);

            // Second line: tags (with color bar to match)
            let mut tag_spans: Vec<Span> = vec![
                Span::styled("│", Style::default().fg(cat_color)),
                Span::raw("  "),
            ];
            for (j, cat) in substance.categories.iter().take(4).enumerate() {
                if j > 0 {
                    tag_spans.push(Span::raw(" "));
                }
                tag_spans.push(Span::styled(
                    format!(" {} ", cat),
                    Style::default().fg(Color::Black).bg(get_category_color(cat)),
                ));
            }
            let line2 = Line::from(tag_spans);

            if is_selected {
                ListItem::new(vec![line1, line2]).style(Style::default().bg(Color::Rgb(40, 40, 60)))
            } else {
                ListItem::new(vec![line1, line2])
            }
        })
        .collect();

    let count = app.filtered_substances.len();
    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Substances ({}) [{}/{}] ", count, app.selected_index + 1, count)),
        )
        .highlight_style(Style::default().bg(Color::Rgb(40, 40, 60)));

    frame.render_widget(list, chunks[1]);
}

fn draw_journal_tab(frame: &mut Frame, app: &App, area: Rect) {
    if app.journal.experiences.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Journal - Press 'a' to add, 'd' to delete ");
        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "  No experiences recorded yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "  Press 'a' to add a new ingestion",
                Style::default().fg(Color::DarkGray),
            )),
        ])
        .block(block);
        frame.render_widget(text, area);
        return;
    }

    // 分割区域：搜索框 + 列表
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // 搜索框
            Constraint::Min(0),     // 列表
        ])
        .split(area);

    // 搜索框
    let search_block = Block::default()
        .borders(Borders::ALL)
        .border_style(if app.search_focused {
            Style::default().fg(colors::PRIMARY).bold()
        } else {
            Style::default().fg(Color::Gray)
        })
        .title(" Search Journal ");

    let search_text = if app.journal_search_query.is_empty() {
        Span::styled("Type to search...", Style::default().fg(Color::DarkGray))
    } else {
        Span::raw(&app.journal_search_query)
    };

    let search_input = Paragraph::new(search_text).block(search_block);
    frame.render_widget(search_input, chunks[0]);

    // 显示光标
    if app.search_focused {
        frame.set_cursor(
            chunks[0].x + app.journal_search_query.len() as u16 + 1,
            chunks[0].y + 1,
        );
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Journal - Press 'a' to add, 'd' to delete ");
    let inner = block.inner(chunks[1]);
    frame.render_widget(block, chunks[1]);

    // Build substance color map
    let substance_colors = [
        Color::Rgb(126, 87, 194), Color::Rgb(239, 83, 80), Color::Rgb(66, 165, 245),
        Color::Rgb(102, 187, 106), Color::Rgb(255, 167, 38), Color::Rgb(236, 64, 122),
        Color::Rgb(38, 198, 218), Color::Rgb(255, 238, 88),
    ];

    let mut substance_color_map: std::collections::HashMap<&str, Color> = std::collections::HashMap::new();

    // 先从 journal 的 substanceCompanions 中获取颜色
    for companion in &app.journal.substanceCompanions {
        let name = companion.get("substanceName")
            .or_else(|| companion.get("name"))
            .and_then(|v| v.as_str());

        if let Some(n) = name {
            if let Some(color_str) = companion.get("color").and_then(|v| v.as_str()) {
                if let Some((r, g, b)) = adaptive_color_to_rgb(color_str) {
                    substance_color_map.insert(n, Color::Rgb(r, g, b));
                }
            }
        }
    }

    // 对于没有记录的物质，使用默认颜色
    let mut substance_names: Vec<String> = app.journal.experiences.iter()
        .flat_map(|e| e.ingestions.iter().map(|i| i.substance_name.clone()))
        .collect();
    substance_names.sort();
    substance_names.dedup();

    for (i, name) in substance_names.iter().enumerate() {
        if !substance_color_map.contains_key(name.as_str()) {
            substance_color_map.insert(name.as_str(), substance_colors[i % substance_colors.len()]);
        }
    }

    let mut items: Vec<ListItem> = vec![];
    let mut idx = 0;

    for exp in app.journal.experiences.iter().rev() {
        // 过滤：检查 experience 或其 ingestions 是否匹配搜索
        let matches_search = if app.journal_search_query.is_empty() {
            true
        } else {
            let query = app.journal_search_query.to_lowercase();
            exp.title.to_lowercase().contains(&query) ||
            exp.ingestions.iter().any(|ing| ing.substance_name.to_lowercase().contains(&query))
        };

        if !matches_search {
            continue;
        }

        // Experience header
        let is_selected = idx == app.journal_selected;
        let style = if is_selected {
            Style::default().bg(Color::Rgb(40, 40, 60)).bold()
        } else {
            Style::default().bold()
        };

        items.push(ListItem::new(Line::from(vec![
            Span::styled("📅 ", Style::default()),
            Span::styled(&exp.title, style),
            Span::styled(format!(" ({})", exp.formatted_date()), Style::default().fg(Color::DarkGray)),
        ])));
        idx += 1;

        // Ingestions
        for ing in &exp.ingestions {
            let is_selected = idx == app.journal_selected;
            let sub_color = substance_color_map.get(ing.substance_name.as_str())
                .copied()
                .unwrap_or(Color::Gray);

            let style = if is_selected {
                Style::default().bg(Color::Rgb(40, 40, 60))
            } else {
                Style::default()
            };

            items.push(ListItem::new(Line::from(vec![
                Span::raw("  "),
                Span::styled("│", Style::default().fg(sub_color)),
                Span::raw(" "),
                Span::styled(&ing.substance_name, style.fg(Color::White)),
                Span::raw(" "),
                Span::styled(ing.dose_string(), Style::default().fg(sub_color)),
                Span::raw(" "),
                Span::styled(&ing.administration_route, Style::default().fg(Color::DarkGray)),
                Span::raw(" "),
                Span::styled(ing.formatted_time(), Style::default().fg(Color::DarkGray)),
            ])).style(style));
            idx += 1;
        }

        items.push(ListItem::new(Line::from("")));
        idx += 1;
    }

    let list = List::new(items);
    let mut list_state = ListState::default().with_selected(Some(app.journal_selected));
    frame.render_stateful_widget(list, inner, &mut list_state);
}

fn draw_stats_tab(frame: &mut Frame, app: &App, area: Rect) {
    let total_ingestions = app.journal.total_ingestions();

    if total_ingestions == 0 {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Statistics ");
        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "  No data to display",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "  Statistics will appear after logging ingestions",
                Style::default().fg(Color::DarkGray),
            )),
        ])
        .block(block);
        frame.render_widget(text, area);
        return;
    }

    // Split into chart area and stats area
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(12),    // Chart
            Constraint::Length(10), // Stats
        ])
        .split(area);

    // Draw concentration chart
    draw_concentration_chart(frame, app, chunks[0]);

    // Draw stats summary
    draw_stats_summary(frame, app, chunks[1]);
}

fn draw_concentration_chart(frame: &mut Frame, app: &App, area: Rect) {
    // Use local time
    let now_local = Local::now();
    let now_hour = now_local.hour() as u64;
    let now_ts = (now_local.timestamp() as u64) * 1000;  // 转换为毫秒

    let hours_back: u64 = 6;
    let hours_forward: u64 = 12;
    let total_hours = (hours_back + hours_forward) as f64;
    let start_time = now_ts - hours_back * 3600 * 1000;  // 毫秒

    // Line segment: from (x1, y1) to (x2, y2)
    #[derive(Clone)]
    struct LineSegment {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        is_curve: bool,  // 是否为曲线
        peak_height: f64,  // 峰值高度（仅用于完整曲线）
        peak_x: f64,     // 峰值位置（仅用于完整曲线）
    }

    impl LineSegment {
        fn is_inside(&self, x: f64) -> bool {
            self.x1 <= x && x <= self.x2
        }

        fn height_at(&self, x: f64) -> f64 {
            let dx = self.x2 - self.x1;
            if dx == 0.0 { return 0.0; }

            if self.is_curve && self.peak_height > 0.0 {
                // 完整的二次曲线：抛物线形状
                // 使用公式：y = peak_height * 4 * t * (1 - t)
                // 其中 t 是从 0 到 1 的参数
                let t = (x - self.x1) / dx;
                let t = t.max(0.0).min(1.0);
                self.peak_height * 4.0 * t * (1.0 - t)
            } else if self.is_curve {
                // 使用二次贝塞尔曲线（从 y1 到 y2）
                let t = (x - self.x1) / dx;
                let t = t.max(0.0).min(1.0);
                // 二次曲线：y = y1 + (y2 - y1) * (2*t - t^2)
                self.y1 + (self.y2 - self.y1) * (2.0 * t - t * t)
            } else {
                // 直线
                let m = (self.y2 - self.y1) / dx;
                let b = self.y1 - m * self.x1;
                m * x + b
            }
        }
    }

    // Group segments by substance
    let mut substance_segments: std::collections::HashMap<String, Vec<LineSegment>> = std::collections::HashMap::new();

    for exp in &app.journal.experiences {
        for ing in &exp.ingestions {
            let ing_time = ing.time;  // 毫秒
            if ing_time < start_time.saturating_sub(24 * 3600 * 1000) {
                continue;
            }

            let substance = app.substances.iter().find(|s| s.name == ing.substance_name);
            let (onset, comeup, peak, offset, has_comeup) = if let Some(sub) = substance {
                let roa = sub.roas.iter().find(|r| {
                    r.name.as_ref().map(|n| n.to_lowercase().contains(&ing.administration_route.to_lowercase())).unwrap_or(false)
                }).or_else(|| sub.roas.first());

                if let Some(roa) = roa {
                    if let Some(ref dur) = roa.duration {
                        let comeup_val = dur.comeup.as_ref().and_then(|d| d.avg_hours()).unwrap_or(0.5);
                        let has_comeup_val = dur.comeup.is_some();
                        (
                            dur.onset.as_ref().and_then(|d| d.avg_hours()).unwrap_or(0.25),
                            comeup_val,
                            dur.peak.as_ref().and_then(|d| d.avg_hours()).unwrap_or(2.0),
                            dur.offset.as_ref().and_then(|d| d.avg_hours()).unwrap_or(2.0),
                            has_comeup_val,
                        )
                    } else { (0.25, 0.5, 2.0, 2.0, false) }
                } else { (0.25, 0.5, 2.0, 2.0, false) }
            } else { (0.25, 0.5, 2.0, 2.0, false) };

            let ing_x = if ing_time >= start_time {
                (ing_time - start_time) as f64 / 3600000.0  // 毫秒转小时
            } else {
                -((start_time - ing_time) as f64 / 3600000.0)
            };

            let height = ing.dose.unwrap_or(0.0);
            let segments = substance_segments.entry(ing.substance_name.clone()).or_insert_with(Vec::new);

            if !has_comeup {
                // 没有 comeup：整个过程用一条二次曲线
                let onset_end = ing_x + onset;
                let peak_end = onset_end + peak;
                let offset_end = peak_end + offset;

                // 一条完整的二次曲线：从 ing_x 到 offset_end
                segments.push(LineSegment {
                    x1: ing_x,
                    y1: 0.0,
                    x2: offset_end,
                    y2: 0.0,
                    is_curve: true,
                    peak_height: height,  // 记录峰值
                    peak_x: peak_end,     // 记录峰值位置
                });
            } else {
                // 有 comeup：使用原来的逻辑
                let onset_end = ing_x + onset;
                let comeup_end = onset_end + comeup;
                let peak_end = comeup_end + peak;
                let offset_end = peak_end + offset;

                // Comeup: 直线
                segments.push(LineSegment {
                    x1: onset_end,
                    y1: 0.0,
                    x2: comeup_end,
                    y2: height,
                    is_curve: false,
                    peak_height: 0.0,
                    peak_x: 0.0,
                });
                // Peak: 直线
                segments.push(LineSegment {
                    x1: comeup_end,
                    y1: height,
                    x2: peak_end,
                    y2: height,
                    is_curve: false,
                    peak_height: 0.0,
                    peak_x: 0.0,
                });
                // Offset: 直线
                segments.push(LineSegment {
                    x1: peak_end,
                    y1: height,
                    x2: offset_end,
                    y2: 0.0,
                    is_curve: false,
                    peak_height: 0.0,
                    peak_x: 0.0,
                });
            }
        }
    }

    if substance_segments.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Timeline - No recent ingestions ");
        frame.render_widget(block, area);
        return;
    }

    let substance_colors = [
        Color::Rgb(126, 87, 194), Color::Rgb(239, 83, 80), Color::Rgb(66, 165, 245),
        Color::Rgb(102, 187, 106), Color::Rgb(255, 167, 38), Color::Rgb(236, 64, 122),
        Color::Rgb(38, 198, 218), Color::Rgb(255, 238, 88),
    ];

    let mut all_datasets: Vec<(String, Vec<(f64, f64)>, Color)> = vec![];
    let mut substance_names: Vec<&String> = substance_segments.keys().collect();
    substance_names.sort();

    for (color_idx, substance_name) in substance_names.iter().enumerate() {
        let segments = &substance_segments[*substance_name];

        // Sample points
        let num_points = (total_hours * 12.0) as i32;
        let mut points: Vec<(f64, f64)> = vec![];

        for i in 0..=num_points {
            let x = i as f64 / 12.0;

            // Sum heights from all segments of this substance at this x
            let total_height: f64 = segments.iter()
                .filter(|s| s.is_inside(x))
                .map(|s| s.height_at(x))
                .sum();

            points.push((x, total_height));
        }

        // 从 substanceCompanions 中获取颜色，没有则使用默认颜色
        let color = if let Some(rgb) = app.journal.get_substance_color(substance_name) {
            Color::Rgb(rgb.0, rgb.1, rgb.2)
        } else {
            substance_colors[color_idx % substance_colors.len()]
        };
        all_datasets.push(((*substance_name).clone(), points, color));
    }

    let max_conc = all_datasets.iter()
        .flat_map(|(_, points, _)| points.iter().map(|(_, y)| *y))
        .fold(0.0f64, |a, b| a.max(b));

    let y_max = if max_conc > 0.0 { max_conc * 1.2 } else { 100.0 };

    let datasets: Vec<Dataset> = all_datasets.iter()
        .map(|(name, points, color)| {
            Dataset::default()
                .name(name.as_str())
                .marker(symbols::Marker::Braille)
                .graph_type(GraphType::Line)
                .style(Style::default().fg(*color))
                .data(points)
        })
        .collect();

    // Generate hour labels using local time
    let start_h = ((now_hour + 24 - hours_back) % 24) as i32;
    let labels: Vec<Span> = (0..=total_hours as i32)
        .map(|i| {
            let h = ((start_h + i) % 24) as u64;
            if h == now_hour {
                Span::styled("▲", Style::default().fg(colors::PRIMARY))
            } else {
                Span::raw(format!("{}", h))
            }
        })
        .collect();

    let chart = Chart::new(datasets)
        .block(Block::default().borders(Borders::ALL).title(" Timeline "))
        .x_axis(
            Axis::default()
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, total_hours])
                .labels(labels)
        )
        .y_axis(
            Axis::default()
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, y_max])
                .labels(vec![Span::raw(""), Span::raw("")])
        );

    frame.render_widget(chart, area);
}

// Calculate concentration at time t (hours) after ingestion
// Based on PsychonautWiki Journal's timeline: onset -> comeup -> peak -> offset
#[allow(dead_code)]
fn calculate_concentration(t: f64, onset: f64, comeup: f64, peak: f64, offset: f64, _total: f64) -> f64 {
    if t < 0.0 {
        return 0.0;
    }

    // Phase boundaries (in hours)
    let onset_end = onset;
    let comeup_end = onset_end + comeup;
    let peak_end = comeup_end + peak;
    let offset_end = peak_end + offset;

    if t < onset_end {
        // Onset phase - no effects yet
        0.0
    } else if t < comeup_end {
        // Comeup phase - linear rise from 0 to 1
        let progress = (t - onset_end) / comeup;
        progress.min(1.0).max(0.0)
    } else if t < peak_end {
        // Peak phase - stay at maximum
        1.0
    } else if t < offset_end {
        // Offset phase - linear decline from 1 to 0
        let progress = (t - peak_end) / offset;
        (1.0 - progress).min(1.0).max(0.0)
    } else {
        0.0
    }
}

fn draw_stats_summary(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Summary ");

    let total_ingestions = app.journal.total_ingestions();
    let total_experiences = app.journal.experiences.len();

    // Count substances
    let mut substance_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for exp in &app.journal.experiences {
        for ing in &exp.ingestions {
            *substance_counts.entry(ing.substance_name.clone()).or_insert(0) += 1;
        }
    }

    let mut sorted: Vec<_> = substance_counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(25),
            Constraint::Min(0),
        ])
        .split(inner);

    // Left: totals
    let totals = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(" Experiences: ", Style::default().fg(Color::Gray)),
            Span::styled(total_experiences.to_string(), Style::default().fg(colors::PRIMARY).bold()),
        ]),
        Line::from(vec![
            Span::styled(" Ingestions: ", Style::default().fg(Color::Gray)),
            Span::styled(total_ingestions.to_string(), Style::default().fg(colors::PRIMARY).bold()),
        ]),
    ]);
    frame.render_widget(totals, chunks[0]);

    // Right: top substances
    let mut lines = vec![Line::from(Span::styled(" Top Substances:", Style::default().bold()))];
    for (name, count) in sorted.iter().take(5) {
        // 先从 substanceCompanions 中获取颜色，没有则使用分类颜色
        let cat_color = if let Some(rgb) = app.journal.get_substance_color(name) {
            Color::Rgb(rgb.0, rgb.1, rgb.2)
        } else {
            app
                .substances
                .iter()
                .find(|s| &s.name == name)
                .and_then(|s| s.get_primary_category())
                .map(get_category_color)
                .unwrap_or(Color::Gray)
        };

        lines.push(Line::from(vec![
            Span::styled(" │", Style::default().fg(cat_color)),
            Span::raw(" "),
            Span::styled(name, Style::default().fg(Color::White)),
            Span::raw(": "),
            Span::styled(count.to_string(), Style::default().fg(colors::PRIMARY)),
        ]));
    }

    let top_substances = Paragraph::new(lines);
    frame.render_widget(top_substances, chunks[1]);
}

fn draw_safer_tab(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Safer Use Guidelines ");

    let guidelines = vec![
        ("Research", "Know your substance before use"),
        ("Start Low", "Begin with lower doses"),
        ("Test", "Use reagent testing kits"),
        ("Set & Setting", "Environment matters"),
        ("Trip Sitter", "Have a sober friend present"),
        ("Hydration", "Drink water, but don't overdo it"),
        ("No Mixing", "Avoid combining substances"),
        ("Know Limits", "Respect your body and mind"),
    ];

    let lines: Vec<Line> = guidelines
        .iter()
        .flat_map(|(title, desc)| {
            vec![
                Line::from(vec![
                    Span::styled("  ● ", Style::default().fg(colors::SAFE)),
                    Span::styled(*title, Style::default().fg(Color::White).bold()),
                ]),
                Line::from(Span::styled(
                    format!("    {}", desc),
                    Style::default().fg(Color::Gray),
                )),
                Line::from(""),
            ]
        })
        .collect();

    let text = Paragraph::new(lines).block(block);
    frame.render_widget(text, area);
}

fn draw_detail(frame: &mut Frame, app: &App, area: Rect) {
    let substance = match app.selected_substance {
        Some(idx) => &app.substances[idx],
        None => return,
    };

    let cat_color = substance
        .get_primary_category()
        .map(get_category_color)
        .unwrap_or(Color::Gray);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cat_color))
        .title(Line::from(vec![
            Span::styled(format!(" {} ", substance.name), Style::default().fg(cat_color).bold()),
            Span::styled("(press a to add)", Style::default().fg(Color::DarkGray)),
            Span::raw(" "),
        ]));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![];

    // Categories
    if !substance.categories.is_empty() {
        let cats: Vec<Span> = substance
            .categories
            .iter()
            .map(|c| {
                Span::styled(
                    format!(" {} ", c),
                    Style::default().fg(Color::Black).bg(get_category_color(c)),
                )
            })
            .collect();
        lines.push(Line::from(cats));
        lines.push(Line::from(""));
    }

    // Common names
    if !substance.common_names.is_empty() {
        lines.push(Line::from(Span::styled(
            "Also known as: ",
            Style::default().fg(Color::Gray),
        )));
        lines.push(Line::from(substance.common_names.join(", ")));
        lines.push(Line::from(""));
    }

    // Summary
    if let Some(ref summary) = substance.summary {
        lines.push(Line::from(Span::styled(
            "Summary",
            Style::default().fg(colors::PRIMARY).bold(),
        )));
        for line in summary.lines() {
            lines.push(Line::from(line.to_string()));
        }
        lines.push(Line::from(""));
    }

    // Dosage
    if !substance.roas.is_empty() {
        lines.push(Line::from(Span::styled(
            "Dosage",
            Style::default().fg(colors::PRIMARY).bold(),
        )));
        for roa in &substance.roas {
            if let Some(ref name) = roa.name {
                lines.push(Line::from(Span::styled(
                    format!("  {}", name),
                    Style::default().fg(Color::White).bold(),
                )));
                if let Some(ref dose) = roa.dose {
                    lines.push(Line::from(format!("    {}", dose.format_range())));
                }
                if let Some(ref dur) = roa.duration {
                    let mut dur_parts = vec![];
                    if let Some(ref onset) = dur.onset {
                        dur_parts.push(format!("Onset: {}", onset.format()));
                    }
                    if let Some(ref peak) = dur.peak {
                        dur_parts.push(format!("Peak: {}", peak.format()));
                    }
                    if let Some(ref total) = dur.total {
                        dur_parts.push(format!("Total: {}", total.format()));
                    }
                    if !dur_parts.is_empty() {
                        lines.push(Line::from(format!("    {}", dur_parts.join(" | "))));
                    }
                }
            }
        }
        lines.push(Line::from(""));
    }

    // Interactions
    if let Some(ref interactions) = substance.interactions {
        let has_interactions = !interactions.dangerous.is_empty()
            || !interactions.unsafe_interactions.is_empty()
            || !interactions.uncertain.is_empty();

        if has_interactions {
            lines.push(Line::from(Span::styled(
                "Interactions",
                Style::default().fg(colors::PRIMARY).bold(),
            )));

            if !interactions.dangerous.is_empty() {
                lines.push(Line::from(vec![
                    Span::styled("  ⚠ Dangerous: ", Style::default().fg(colors::DANGEROUS).bold()),
                    Span::raw(interactions.dangerous.join(", ")),
                ]));
            }
            if !interactions.unsafe_interactions.is_empty() {
                lines.push(Line::from(vec![
                    Span::styled("  ⚠ Unsafe: ", Style::default().fg(colors::UNSAFE).bold()),
                    Span::raw(interactions.unsafe_interactions.join(", ")),
                ]));
            }
            if !interactions.uncertain.is_empty() {
                lines.push(Line::from(vec![
                    Span::styled("  ? Uncertain: ", Style::default().fg(colors::UNCERTAIN)),
                    Span::raw(interactions.uncertain.join(", ")),
                ]));
            }
            lines.push(Line::from(""));
        }
    }

    // Safer use
    if !substance.safer_use.is_empty() {
        lines.push(Line::from(Span::styled(
            "Safer Use",
            Style::default().fg(colors::SAFE).bold(),
        )));
        for tip in &substance.safer_use {
            lines.push(Line::from(format!("  • {}", tip)));
        }
    }

    let scroll = app.detail_scroll as usize;
    let visible_lines: Vec<Line> = lines.into_iter().skip(scroll).collect();

    let paragraph = Paragraph::new(visible_lines).wrap(Wrap { trim: false });
    frame.render_widget(paragraph, inner);
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let keys: Vec<(&str, &str)> = match app.current_screen {
        Screen::Main => match app.current_tab {
            Tab::Search => vec![
                ("1", "Search"),
                ("2", "Journal"),
                ("3", "Stats"),
                ("4", "Safer"),
                ("Tab", "Switch"),
                ("↑↓/jk", "Navigate"),
                ("Enter", "Open"),
                ("a", "Add"),
                ("Esc", "Clear"),
                ("?", "Help"),
                ("^C", "Quit"),
            ],
            Tab::Journal => vec![
                ("1", "Search"),
                ("2", "Journal"),
                ("3", "Stats"),
                ("4", "Safer"),
                ("Tab", "Switch"),
                ("↑↓/jk", "Navigate"),
                ("a", "Add"),
                ("e", "Edit"),
                ("d", "Delete"),
                ("?", "Help"),
                ("^C", "Quit"),
            ],
            Tab::Stats => vec![
                ("1", "Search"),
                ("2", "Journal"),
                ("3", "Stats"),
                ("4", "Safer"),
                ("Tab", "Switch"),
                ("↑↓/jk", "Navigate"),
                ("?", "Help"),
                ("^C", "Quit"),
            ],
            Tab::Safer => vec![
                ("1", "Search"),
                ("2", "Journal"),
                ("3", "Stats"),
                ("4", "Safer"),
                ("Tab", "Switch"),
                ("↑↓/jk", "Navigate"),
                ("?", "Help"),
                ("^C", "Quit"),
            ],
        },
        Screen::SubstanceDetail => vec![
            ("Esc", "Back"),
            ("↑↓/jk", "Scroll"),
            ("a", "Add"),
            ("?", "Help"),
            ("^C", "Quit"),
        ],
        Screen::AddIngestion | Screen::EditIngestion => vec![
            ("Tab/ShiftTab", "Next/Prev"),
            ("↑↓", "Select"),
            ("Enter", "Submit"),
            ("Esc", "Cancel"),
            ("^C", "Quit"),
        ],
        Screen::ConfirmDelete => vec![
            ("y", "Yes"),
            ("n/Esc", "No"),
            ("^C", "Quit"),
        ],
    };

    let spans: Vec<Span> = keys
        .iter()
        .flat_map(|(key, desc)| {
            let text_color = colors::get_text_color(colors::PRIMARY);
            vec![
                Span::styled(
                    format!(" {} ", key),
                    Style::default().fg(text_color).bg(colors::PRIMARY),
                ),
                Span::styled(format!(" {} ", desc), Style::default().fg(Color::Gray)),
                Span::raw(" "),
            ]
        })
        .collect();

    let footer = Paragraph::new(Line::from(spans));
    frame.render_widget(footer, area);
}

fn draw_help_popup(frame: &mut Frame) {
    let area = centered_rect(60, 70, frame.area());

    frame.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(colors::PRIMARY))
        .title(" Help ");

    let help_text = vec![
        Line::from(Span::styled("Navigation", Style::default().bold())),
        Line::from("  Tab / Shift+Tab    Switch between tabs"),
        Line::from("  ↑ / k              Move up"),
        Line::from("  ↓ / j              Move down"),
        Line::from("  Enter              Open substance detail"),
        Line::from("  Esc / Backspace    Go back"),
        Line::from(""),
        Line::from(Span::styled("Search", Style::default().bold())),
        Line::from("  Type               Filter substances"),
        Line::from("  Ctrl+U             Clear search"),
        Line::from(""),
        Line::from(Span::styled("Journal", Style::default().bold())),
        Line::from("  a                  Add ingestion"),
        Line::from("  d                  Delete selected"),
        Line::from(""),
        Line::from(Span::styled("General", Style::default().bold())),
        Line::from("  ?                  Toggle this help"),
        Line::from("  Ctrl+C / q         Quit application"),
    ];

    let paragraph = Paragraph::new(help_text).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_confirm_delete(frame: &mut Frame, app: &App) {
    let area = centered_rect(50, 30, frame.area());

    frame.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red))
        .title(" Confirm Delete ");

    let text = if let Some(ref target) = app.delete_target {
        match target {
            crate::app::DeleteTarget::Experience(idx) => {
                let title = app.journal.experiences.get(*idx)
                    .map(|e| e.title.as_str())
                    .unwrap_or("Unknown");
                format!("Delete experience \"{}\"?\n\n(y)es / (n)o", title)
            }
            crate::app::DeleteTarget::Ingestion(exp_idx, ing_idx) => {
                let name = app.journal.experiences.get(*exp_idx)
                    .and_then(|e| e.ingestions.get(*ing_idx))
                    .map(|i| i.substance_name.as_str())
                    .unwrap_or("Unknown");
                format!("Delete ingestion \"{}\"?\n\n(y)es / (n)o", name)
            }
        }
    } else {
        "Delete?\n\n(y)es / (n)o".to_string()
    };

    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(ratatui::layout::Alignment::Center);
    frame.render_widget(paragraph, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn draw_add_ingestion(frame: &mut Frame, app: &App, area: Rect, title: &str) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(colors::PRIMARY))
        .title(title);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Substance
            Constraint::Length(8), // Substance list
            Constraint::Length(3), // Dose
            Constraint::Length(3), // Units
            Constraint::Length(3), // Route
            Constraint::Length(3), // Time
            Constraint::Min(0),    // Spacer
        ])
        .margin(1)
        .split(inner);

    let form = &app.ingestion_form;

    // Substance field
    let substance_style = if form.current_field == InputField::Substance {
        Style::default().fg(colors::PRIMARY)
    } else {
        Style::default().fg(Color::Gray)
    };
    let substance_block = Block::default()
        .borders(Borders::ALL)
        .border_style(substance_style)
        .title(" Substance (type to search) ");
    let substance_text = if form.substance_query.is_empty() {
        Span::styled("Type to search...", Style::default().fg(Color::DarkGray))
    } else {
        Span::raw(&form.substance_query)
    };
    frame.render_widget(Paragraph::new(substance_text).block(substance_block), chunks[0]);

    // Calculate visible height for substance list (subtract 2 for borders)
    let list_height = chunks[1].height.saturating_sub(2) as usize;
    let list_height = list_height.max(1);

    // Calculate scroll offset
    let scroll_offset = if form.substance_index >= list_height {
        form.substance_index - list_height + 1
    } else {
        0
    };

    // Substance suggestions with scroll
    let total_substances = form.filtered_substances.len();
    let items: Vec<ListItem> = form
        .filtered_substances
        .iter()
        .enumerate()
        .skip(scroll_offset)
        .take(list_height)
        .map(|(i, &idx)| {
            let substance = &app.substances[idx];
            let is_selected = i == form.substance_index && form.current_field == InputField::Substance;
            let cat_color = substance
                .get_primary_category()
                .map(get_category_color)
                .unwrap_or(Color::Gray);

            let style = if is_selected {
                Style::default().bg(Color::Rgb(40, 40, 60))
            } else {
                Style::default()
            };

            ListItem::new(Line::from(vec![
                Span::styled("│", Style::default().fg(cat_color)),
                Span::raw(" "),
                Span::styled(&substance.name, style.fg(Color::White)),
            ])).style(style)
        })
        .collect();

    let list_title = if total_substances > 0 {
        format!(" [{}/{}] ", form.substance_index + 1, total_substances)
    } else {
        " [0/0] ".to_string()
    };
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::LEFT | Borders::RIGHT | Borders::BOTTOM)
            .title(list_title)
    );
    frame.render_widget(list, chunks[1]);

    // Dose field
    let dose_style = if form.current_field == InputField::Dose {
        Style::default().fg(colors::PRIMARY)
    } else {
        Style::default().fg(Color::Gray)
    };
    let dose_block = Block::default()
        .borders(Borders::ALL)
        .border_style(dose_style)
        .title(" Dose ");
    let dose_text = if form.dose.is_empty() {
        Span::styled("Enter dose...", Style::default().fg(Color::DarkGray))
    } else {
        Span::raw(&form.dose)
    };
    frame.render_widget(Paragraph::new(dose_text).block(dose_block), chunks[2]);

    // Units field
    let units_style = if form.current_field == InputField::Units {
        Style::default().fg(colors::PRIMARY)
    } else {
        Style::default().fg(Color::Gray)
    };
    let units_block = Block::default()
        .borders(Borders::ALL)
        .border_style(units_style)
        .title(format!(" Units (↑↓ to change) [{}] ", form.available_units.len()));

    let units_display = if form.available_units.is_empty() {
        "mg".to_string()
    } else {
        form.available_units.join(" / ")
    };
    frame.render_widget(Paragraph::new(units_display).block(units_block), chunks[3]);

    // Route field
    let route_style = if form.current_field == InputField::Route {
        Style::default().fg(colors::PRIMARY)
    } else {
        Style::default().fg(Color::Gray)
    };
    let route_block = Block::default()
        .borders(Borders::ALL)
        .border_style(route_style)
        .title(" Route (↑↓ to change) ");
    frame.render_widget(
        Paragraph::new(Span::styled(form.current_route(), Style::default().fg(Color::White))).block(route_block),
        chunks[4],
    );

    // Time field
    let time_style = if form.current_field == InputField::Time {
        Style::default().fg(colors::PRIMARY)
    } else {
        Style::default().fg(Color::Gray)
    };
    let time_block = Block::default()
        .borders(Borders::ALL)
        .border_style(time_style)
        .title(" Time (YYYY-MM-DD HH:MM or HH:MM) ");
    let time_text = if form.time_str.is_empty() {
        Span::styled("now", Style::default().fg(Color::DarkGray))
    } else {
        Span::raw(&form.time_str)
    };
    frame.render_widget(Paragraph::new(time_text).block(time_block), chunks[5]);

    // 显示光标
    match form.current_field {
        InputField::Substance => {
            frame.set_cursor(
                chunks[0].x + form.substance_query.len() as u16 + 1,
                chunks[0].y + 1,
            );
        }
        InputField::Dose => {
            frame.set_cursor(
                chunks[2].x + form.dose.len() as u16 + 1,
                chunks[2].y + 1,
            );
        }
        InputField::Units => {
            frame.set_cursor(
                chunks[3].x + form.units.len() as u16 + 1,
                chunks[3].y + 1,
            );
        }
        InputField::Time => {
            frame.set_cursor(
                chunks[5].x + form.time_str.len() as u16 + 1,
                chunks[5].y + 1,
            );
        }
        _ => {}
    }
}

fn draw_message(frame: &mut Frame, msg: &str, is_error: bool) {
    let area = frame.area();
    let popup_area = Rect {
        x: area.width.saturating_sub(msg.len() as u16 + 4) / 2,
        y: area.height - 3,
        width: msg.len() as u16 + 4,
        height: 3,
    };

    let color = if is_error { colors::DANGEROUS } else { colors::SAFE };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color));

    frame.render_widget(Clear, popup_area);
    frame.render_widget(
        Paragraph::new(Span::styled(msg, Style::default().fg(color))).block(block),
        popup_area,
    );
}
