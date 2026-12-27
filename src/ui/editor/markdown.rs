use super::*;
use egui::text::{LayoutJob, TextFormat};

pub(super) fn task(line: &str) -> Option<(bool, &str)> {
    if let Some(text) = line.strip_prefix("- [ ] ") {
        return Some((false, text));
    }
    line.strip_prefix("- [x] ")
        .or_else(|| line.strip_prefix("- [X] "))
        .map(|text| (true, text))
}

pub(super) fn toggle_task(body: &mut String, at: usize) {
    if let Some((done, _)) = task(&body[at..]) {
        body.replace_range(at + 3..at + 4, if done { " " } else { "x" });
    }
}

fn prefix(line: &str) -> &'static str {
    ["- [ ] ", "- [x] ", "- [X] ", "- ", "# ", "## "]
        .into_iter()
        .find(|p| line.starts_with(p))
        .unwrap_or_default()
}

pub(super) fn format(body: &mut String, selection: CCursorRange, mark: &str) -> CCursorRange {
    let range = selection.as_sorted_char_range();
    let mut start = body.byte_index_from_char_index(range.start);
    let mut end = body.byte_index_from_char_index(range.end);
    let inline = mark.starts_with('*');
    if end > start && body[..end].ends_with('\n') {
        end -= 1;
    }
    if inline {
        let left = body[..start]
            .bytes()
            .rev()
            .take_while(|&c| c == b'*')
            .count();
        let right = body[end..].bytes().take_while(|&c| c == b'*').count();
        let stars = left.min(right);
        if (mark == "*" && stars % 2 == 1) || (mark == "**" && stars >= 2) {
            start -= mark.len();
            end += mark.len();
        }
    } else {
        start = body[..start].rfind('\n').map_or(0, |p| p + 1);
        end = body[end..].find('\n').map_or(body.len(), |p| end + p);
    }
    let lines = body[start..end].split('\n');
    let remove = lines.clone().all(|line| {
        if inline {
            line.trim_end_matches('\r')
                .strip_prefix(mark)
                .is_some_and(|s| s.ends_with(mark))
        } else {
            prefix(line) == mark || (mark == "- [ ] " && task(line).is_some())
        }
    });
    let mut new = String::new();
    for (i, line) in lines.enumerate() {
        if i > 0 {
            new.push('\n');
        }
        if inline {
            let s = line.strip_suffix('\r').unwrap_or(line);
            if remove {
                new.push_str(&s[mark.len()..s.len() - mark.len()]);
            } else {
                new.push_str(mark);
                new.push_str(s);
                new.push_str(mark);
            }
            if s.len() < line.len() {
                new.push('\r');
            }
        } else {
            if !remove {
                if mark == "- [ ] " && task(line).is_some() {
                    new.push_str(line);
                    continue;
                }
                new.push_str(mark);
            }
            new.push_str(&line[prefix(line).len()..]);
        }
    }
    let base = body[..start].chars().count();
    let cursor = if !inline && selection.is_empty() {
        let position = range
            .start
            .saturating_sub(base + prefix(&body[start..]).len());
        CCursorRange::one(CCursor::new(
            base + position + if remove { 0 } else { mark.len() },
        ))
    } else {
        let inset = if inline && !remove { mark.len() } else { 0 };
        let from = CCursor::new(base + inset);
        let to = CCursor::new(base + new.chars().count() - inset);
        if selection.primary.index >= selection.secondary.index {
            CCursorRange::two(from, to)
        } else {
            CCursorRange::two(to, from)
        }
    };
    body.replace_range(start..end, &new);
    cursor
}

fn styled(ui: &Ui, mut text: &str, bold: &FontFamily, done: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let color = if done {
        ui.visuals().weak_text_color()
    } else {
        ui.visuals().text_color()
    };
    let mut style = TextFormat {
        color,
        font_id: FontId::proportional(15.),
        ..Default::default()
    };
    if done {
        style.strikethrough = egui::Stroke::new(1_f32, color);
    }
    match prefix(text) {
        p @ ("# " | "## ") => {
            style.font_id = FontId::new(if p == "# " { 22. } else { 18. }, bold.clone());
            text = &text[p.len()..];
        }
        "- " => {
            job.append("•  ", 0., style.clone());
            text = &text[2..];
        }
        _ => {}
    }
    while let Some(at) = text.find('*') {
        let n = text[at..]
            .bytes()
            .take(3)
            .take_while(|&ch| ch == b'*')
            .count();
        let mark = &text[at..at + n];
        let Some((inner, rest)) = text[at + n..].split_once(mark) else {
            break;
        };
        job.append(&text[..at], 0., style.clone());
        let mut emphasis = style.clone();
        if n >= 2 {
            emphasis.font_id.family = bold.clone();
        }
        emphasis.italics = n != 2;
        job.append(inner, 0., emphasis);
        text = rest;
    }
    job.append(text, 0., style);
    job
}

pub(super) fn preview(ui: &mut Ui, body: &str, bold: FontFamily) -> Option<usize> {
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
    if body.is_empty() {
        ui.weak("Nota vazia");
    }
    let mut changed = None;
    let mut at = 0;
    for raw in body.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\r', '\n']);
        if let Some((mut done, text)) = task(line) {
            let label = styled(ui, text, &bold, done);
            if crate::ui::theme::check(ui, &mut done, label).changed() {
                changed = Some(at);
            }
        } else if line.is_empty() {
            ui.add_space(12.);
        } else {
            ui.add(
                egui::Label::new(styled(ui, line, &bold, false))
                    .wrap()
                    .selectable(true),
            );
        }
        at += raw.len();
    }
    changed
}
