use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
    widgets::{List, ListState},
    widgets::{Tabs},
    Frame,
};

use crate::app::App;

/// Glue: split the screen and delegate each area.
pub fn render(app: &mut App, frame: &mut Frame) {
    let outer = Block::default()
        .title("Simple English Sentence Generator")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(Color::Yellow));
    let inner = outer.inner(frame.area());
    frame.render_widget(outer, frame.area());

    let choices = choices(app);
    let cols = match inner.width {
        0..=74 => 2,
        75..=99 => 3,
        _ => 4,
    };
    let options_height = choices.chunks(cols).map(row_height).sum();

    let [options, subject, object, sentence, help] = Layout::vertical([
        Constraint::Length(options_height),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .areas(inner);

    render_options(frame, options, &choices, cols);
    render_subject(app, frame, subject);
    render_object(app, frame, object);
    render_sentences(app, frame, sentence);
    render_help(frame, help);
}

fn render_choice_list(frame: &mut Frame, area: Rect, title: &str, items: &[&str], selected: usize) {
    let list = List::new(items.iter().copied())
        .block(Block::bordered().title(title))
        .highlight_symbol("> ")
        .highlight_style(Style::new().reversed());

    let mut state = ListState::default().with_selected(Some(selected));
    frame.render_stateful_widget(list, area, &mut state);
}

/// (title, items, selected index)
type Choice = (&'static str, &'static [&'static str], usize);

fn choices(app: &App) -> Vec<Choice> {
    vec![
        ("Time", &["Present", "Past", "Future"], app.time as usize),
        ("Aspect", &["Simple", "Continuous", "Perfect", "Perfect Continuous"], app.aspect as usize),
        ("Question", &["No", "Yes"], app.question as usize),
        ("Polarity", &["Positive", "Negative"], app.negative as usize),
        ("Mood", &["Indicative", "Conditional", "Imperative"], app.mood as usize),
        ("Adjective", &["None", "Subject", "Object", "Both"], app.adjective_options as usize),
        ("Article", &["the", "a/an"], app.article as usize),
        ("Voice", &["Active", "Passive"], app.voice as usize),
    ]
}

/// Longest list in the row + 2 for the border.
fn row_height(row: &[Choice]) -> u16 {
    row.iter().map(|c| c.1.len()).max().unwrap_or(0) as u16 + 2
}

fn render_options(frame: &mut Frame, area: Rect, choices: &[Choice], cols: usize) {
    let rows = Layout::vertical(choices.chunks(cols).map(|row| Constraint::Length(row_height(row))))
        .split(area);

    for (row, row_area) in choices.chunks(cols).zip(rows.iter()) {
        let cells = Layout::horizontal(vec![Constraint::Fill(1); cols]).split(*row_area);
        for (&(title, items, selected), cell) in row.iter().zip(cells.iter()) {
            render_choice_list(frame, *cell, title, items, selected);
        }
    }
}

fn render_object(app: &App, frame: &mut Frame, area: Rect) {
    let block = Block::bordered().title("Object");
    let inner = block.inner(area).centered_horizontally(Constraint::Length(53));
    frame.render_widget(block, area);

    let tabs = Tabs::new(["noun", "self", "me", "you", "him", "her", "it", "us", "them"])
        .select(app.object as usize)
        .highlight_style(Style::new().reversed());
    frame.render_widget(tabs, inner);
}

fn render_subject(app: &App, frame: &mut Frame, area: Rect) {
    let block = Block::bordered().title("Subject");
    // 44 length comes from uhh. Checking
    let inner = block.inner(area).centered_horizontally(Constraint::Length(44));
    frame.render_widget(block, area);

    let tabs = Tabs::new(["noun", "I", "you", "he", "she", "it", "we", "they"])
        .select(app.subject as usize)
        .highlight_style(Style::new().reversed());
    frame.render_widget(tabs, inner);
}

fn render_sentences(app: &mut App, frame: &mut Frame, area: Rect) {
    let lines: Vec<Line> = app.sentences
                            .iter()
                            .map(|s| Line::from(s.as_str()).centered())
                            .collect();
    let list = List::new(lines)
        .block(Block::bordered().title("Sentences"))
        .highlight_symbol("> ")
        .highlight_style(Style::new().reversed());
    frame.render_stateful_widget(list, area, &mut app.sentence_state);
}

fn render_help(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from("t: time · a: aspect · i: question · n: polarity"),
        Line::from("m: mood · s: subject · o: object · j: adjective · r: article · v: voice"),
        Line::from("Enter: generate · ↑/↓: select · q/Esc: quit · c: copy to clipboard"),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .dim(),
        area,
    );
}