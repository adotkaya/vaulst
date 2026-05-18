use eframe::egui;

use crate::session::Session;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Entries,
    Insights,
}

pub fn render_insights(ui: &mut egui::Ui, session: &Session) {
    let entries = &session.entries;
    let total = entries.len();
    let dist = if total > 0 {
        strength_distribution(entries)
    } else {
        [0usize; 5]
    };

    ui.add_space(8.0);

    // header
    ui.heading(egui::RichText::new("Security Insights").size(18.0));
    ui.add_space(12.0);

    // summary cards
    egui::Grid::new("insights_summary")
        .spacing([24.0, 12.0])
        .min_col_width(120.0)
        .show(ui, |ui| {
            ui.label("Total Entries:");
            ui.strong(format!("{}", total));
            ui.end_row();

            // strength distribution
            let weak_total: usize = dist[0] + dist[1];
            ui.label("Weak Passwords:");
            ui.strong(
                egui::RichText::new(format!("{}", weak_total))
                    .color(if weak_total > 0 {
                        egui::Color32::from_rgb(220, 100, 100)
                    } else {
                        egui::Color32::from_rgb(100, 200, 100)
                    }),
            );
            ui.end_row();

            // reused count
            let reuse_count = reused_passwords_count(entries);
            ui.label("Reused Passwords:");
            ui.strong(
                egui::RichText::new(format!("{}", reuse_count))
                    .color(if reuse_count > 0 {
                        egui::Color32::from_rgb(220, 180, 60)
                    } else {
                        egui::Color32::from_rgb(100, 200, 100)
                    }),
            );
            ui.end_row();

            // average entropy
            let avg_entropy = average_entropy(entries);
            ui.label("Avg Entropy:");
            ui.strong(format!("{:.1} bits", avg_entropy));
            ui.end_row();
        });

    ui.add_space(16.0);

    // strength distribution bars
    if total > 0 {
        ui.strong(
            egui::RichText::new("Password Strength Distribution")
                .size(14.0)
                .color(egui::Color32::from_rgb(170, 170, 170)),
        );
        ui.add_space(8.0);

        let labels = ["Very Weak", "Weak", "Fair", "Strong", "Very Strong"];
        let colors: [[f32; 3]; 5] = [
            [0.80, 0.15, 0.15],
            [0.85, 0.50, 0.10],
            [0.85, 0.80, 0.15],
            [0.30, 0.75, 0.30],
            [0.10, 0.65, 0.50],
        ];

        let max_count = *dist.iter().max().unwrap_or(&1).max(&1);

        for i in 0..5 {
            let count = dist[i];
            if count == 0 {
                continue;
            }
            let frac = count as f32 / max_count as f32;
            let bar_width = ui.available_width() - 160.0;

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(labels[i])
                        .size(12.0)
                        .color(egui::Color32::from_rgb(
                            (colors[i][0] * 255.0) as u8,
                            (colors[i][1] * 255.0) as u8,
                            (colors[i][2] * 255.0) as u8,
                        )),
                );
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(bar_width.max(40.0), 14.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect(
                    rect,
                    egui::Rounding::same(3.0),
                    egui::Color32::from_rgb(30, 30, 30),
                    egui::Stroke::new(0.0, egui::Color32::TRANSPARENT),
                );
                if frac > 0.0 {
                    let mut fill = rect;
                    fill.max.x = rect.min.x + rect.width() * frac;
                    ui.painter().rect(
                        fill,
                        egui::Rounding::same(3.0),
                        egui::Color32::from_rgb(
                            (colors[i][0] * 255.0) as u8,
                            (colors[i][1] * 255.0) as u8,
                            (colors[i][2] * 255.0) as u8,
                        ),
                        egui::Stroke::new(0.0, egui::Color32::TRANSPARENT),
                    );
                }
                // count label
                ui.strong(format!("{}", count));
            });
            ui.add_space(2.0);
        }

        ui.add_space(16.0);
    }

    // reused passwords detail
    if total > 0 {
        let mut password_map: std::collections::BTreeMap<&str, Vec<&str>> =
            std::collections::BTreeMap::new();
        for entry in entries {
            password_map
                .entry(entry.password.as_str())
                .or_default()
                .push(entry.name.as_str());
        }

        let reused: Vec<(&&str, &Vec<&str>)> =
            password_map.iter().filter(|(_, v)| v.len() > 1).collect();

        if !reused.is_empty() {
            ui.strong(
                egui::RichText::new("Reused Passwords")
                    .size(14.0)
                    .color(egui::Color32::from_rgb(200, 180, 60)),
            );
            ui.add_space(6.0);

            for (&pw, names) in &reused {
                ui.label(
                    egui::RichText::new(format!(
                        "· \"{}\" → {}",
                        pw_repr(pw),
                        names.join(", ")
                    ))
                    .size(12.0)
                    .color(egui::Color32::from_rgb(190, 190, 190)),
                );
            }
            ui.add_space(12.0);
        }
    }

    // weak passwords list
    if total > 0 {
        let weak: Vec<&crate::vault::Entry> = entries
            .iter()
            .filter(|e| {
                let r = crate::strength::evaluate(&e.password);
                matches!(r.level, crate::strength::StrengthLevel::VeryWeak | crate::strength::StrengthLevel::Weak)
            })
            .collect();

        if !weak.is_empty() {
            ui.strong(
                egui::RichText::new("Weak Passwords")
                    .size(14.0)
                    .color(egui::Color32::from_rgb(220, 100, 100)),
            );
            ui.add_space(6.0);

            for entry in &weak {
                let r = crate::strength::evaluate(&entry.password);
                let first_hint = r.feedback.first().map(|s| s.as_str()).unwrap_or("");
                ui.label(
                    egui::RichText::new(format!(
                        "· {}  ({})  {}",
                        entry.name,
                        r.level.as_label(),
                        first_hint
                    ))
                    .size(12.0)
                    .color(egui::Color32::from_rgb(190, 190, 190)),
                );
            }
        }
    }

    if total == 0 {
        ui.colored_label(
            egui::Color32::from_rgb(140, 140, 140),
            "No entries yet — add passwords to see insights.",
        );
    }
}

fn strength_distribution(entries: &[crate::vault::Entry]) -> [usize; 5] {
    let mut dist = [0usize; 5];
    for entry in entries {
        let r = crate::strength::evaluate(&entry.password);
        let score = r.level.as_score() as usize;
        if score < 5 {
            dist[score] += 1;
        }
    }
    dist
}

fn reused_passwords_count(entries: &[crate::vault::Entry]) -> usize {
    let mut seen = std::collections::HashSet::new();
    let mut reused = std::collections::HashSet::new();
    for entry in entries {
        if !seen.insert(&entry.password) {
            reused.insert(&entry.password);
        }
    }
    reused.len()
}

fn average_entropy(entries: &[crate::vault::Entry]) -> f64 {
    if entries.is_empty() {
        return 0.0;
    }
    let sum: f64 = entries
        .iter()
        .map(|e| crate::strength::evaluate(&e.password).entropy)
        .sum();
    sum / entries.len() as f64
}

fn pw_repr(pw: &str) -> String {
    if pw.len() <= 4 {
        format!("{:·<1$}", "****", pw.len())
    } else {
        let _stars = pw.len().saturating_sub(4);
        format!("{}···{}", &pw[..2], &pw[pw.len() - 2..])
    }
}
