use std::io;
use crossterm::event::{self, Event, KeyCode, KeyModifiers, KeyEvent, KeyEventKind};
use ratatui::{
    //buffer::Buffer,
    //layout::Rect,
    //style::Stylize,
    symbols::border,
    layout::{Constraint, Layout, Alignment},
    //text::{Line, Text},
    widgets::{Block, Paragraph}, //, Widget},
    DefaultTerminal, Frame,

};

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    display_text: String,
}

impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }


    const KEYS: [[char; 4]; 4] = [
        ['7', '8', '9', '/'],
        ['4', '5', '6', '*'],
        ['1', '2', '3', '-'],
        ['C', '0', ',', '+'],
    ];

    fn draw(&self, frame: &mut Frame) {

        let [display_area, keypad_area] = Layout::vertical([
            Constraint::Length(5),
            Constraint::Fill(1), //Length(10),
        ])
        .areas(
            frame.area()
            .centered(
                Constraint::Length(50), //Calculator width 
                Constraint::Length(19),  //Calculator Height
            )
        );

        let keypad_border = Block::bordered().border_set(border::THICK);

        let [ collum_0,collum_1, collum_2, collum_3 ] = Layout::horizontal([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ]).areas( keypad_border.inner(keypad_area) );

        let collums = [collum_0, collum_1, collum_2, collum_3];

        let display_paragraph = Paragraph::new(self.display_text.clone())
            .alignment(Alignment::Right)
            .block(Block::bordered()
            .title(" Calculator ")
            .border_set(border::THICK)
        );



        frame.render_widget(display_paragraph, display_area);
        frame.render_widget(keypad_border, keypad_area);
        //DEBUG: print!('\x1b[H rendered display and keypad border');

        //DEBUG: let mut debug_index = 1;

        for (i, collum) in collums.iter().enumerate() {
            let [ row_0, row_1, row_2, row_3 ] = Layout::vertical([
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
            ]).areas( *collum );

            let rows = [ row_0, row_1, row_2, row_3];

            for (j, _) in App::KEYS[i].iter().enumerate() {
                frame.render_widget(
                    Paragraph::new(App::KEYS[j][i].to_string())
                    .alignment(Alignment::Center)
                    .block(Block::bordered())
                    , rows[j]);
            }

        }
    }


    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)?;
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> io::Result<()> {
        match key_event.code {
            KeyCode::Char('q') 
                | KeyCode::Char('Q') => self.exit(),
            KeyCode::Char('c') 
                if key_event.modifiers.contains(KeyModifiers::CONTROL) 
                    => self.exit(),
            KeyCode::Char('a') => {
                self.display_text = String::from("19\n+\n2");
            },
            KeyCode::Char('d') => {
                self.display_text = String::from("");
            },
            //_ => self.handle_keypad_keys(key_event),
            _ => {}

        }
        Ok(())
    }

    fn _handle_keypad_keys(&mut self, key_event: KeyEvent) -> io::Result<()> {
        for key in App::KEYS.iter().flatten() {
            if key_event.code == KeyCode::Char(*key) {
                //match key_event.code {
                    
                //}
            }
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

