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

    let [options, subject, sentence, help] = Layout::vertical([
        Constraint::Length(16), // options: 6 (time/aspect) + 4 (type/polarity) + 6 (mood)
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(inner);

    render_options(app, frame, options);
    render_subject(app, frame, subject);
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

fn render_options(app: &App, frame: &mut Frame, area: Rect) {
    let [top, middle, bottom] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(4),
        Constraint::Length(6),
    ])
    .areas(area);

    let columns = || Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]);
    let [top_left, top_right] = columns().areas(top);
    let [middle_left, middle_right] = columns().areas(middle);
    let [bottom_left, bottom_right] = columns().areas(bottom);

    render_choice_list(frame, top_left, "Time", &["Present", "Past", "Future"], app.time as usize);
    
    render_choice_list(
        frame,
        top_right,
        "Aspect",
        &["Simple", "Continuous", "Perfect", "Perfect Continuous"],
        app.aspect as usize,
    );

    render_choice_list(
        frame,
        middle_left,
        "Question",
        &["No", "Yes"],
        app.question as usize,
    );

    render_choice_list(
        frame,
        middle_right,
        "Polarity",
        &["Positive", "Negative"],
        app.negative as usize,
    );

    render_choice_list(
        frame,
        bottom_left,
        "Mood",
        &["Indicative", "Conditional", "Imperative"],
        app.mood as usize,
    );

    render_choice_list(
        frame,
        bottom_right,
        "Adjective",
        &["None", "Subject", "Object", "Both"],
        app.adjective_options as usize,
    );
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

fn render_sentences(app: &App, frame: &mut Frame, area: Rect) {
    let lines: Vec<Line> = app.sentences
                            .iter()
                            .map(|s| Line::from(s.as_str()))
                            .collect();
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(Block::bordered().title("Sentence")),
        area,
    );
}

fn render_help(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from("t: time · a: aspect · i: question · n: polarity · m: mood · s: subject · j: adjective"),
        Line::from("Enter: generate · q/Esc: quit · c: copy to clipboard"),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .dim(),
        area,
    );
}