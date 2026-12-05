use std::io;
use crossterm::event::{self, Event, KeyCode, KeyModifiers, KeyEvent, KeyEventKind};
use ratatui::{
    //buffer::Buffer,
    layout::Rect,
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


    const KEYPAD_KEYS: [[char; 4]; 4] = [
        ['7', '8', '9', '/'],
        ['4', '5', '6', '*'],
        ['1', '2', '3', '-'],
        ['C', '0', ',', '+'],
    ];

    const OPERATORS: [char; 4] = ['+', '-', '*', '/'];

    const KEYPAD_WIDTH: u16  = App::KEYPAD_KEYS[0].len() as u16;
    const KEYPAD_HEIGHT: u16 = App::KEYPAD_KEYS.len() as u16;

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

        let collums: [Rect; App::KEYPAD_WIDTH as usize] = Layout::horizontal([
            Constraint::Percentage(100/App::KEYPAD_WIDTH);
            App::KEYPAD_WIDTH as usize]
        ).areas( keypad_border.inner(keypad_area) );

        let display_paragraph = Paragraph::new(self.display_text.clone())
            .alignment(Alignment::Right)
            .block(Block::bordered()
            .title(" Calculator ")
            .border_set(border::THICK)
        );



        frame.render_widget(display_paragraph, display_area);
        frame.render_widget(keypad_border, keypad_area);

        for (i, colum) in collums.iter().enumerate() {

            let rows: [Rect; App::KEYPAD_HEIGHT as usize] = Layout::vertical([
                Constraint::Percentage(100/App::KEYPAD_HEIGHT as u16);
                App::KEYPAD_HEIGHT as usize]
            ).areas(*colum);

            for (j, _) in App::KEYPAD_KEYS[i].iter().enumerate() {
                frame.render_widget(
                    Paragraph::new(App::KEYPAD_KEYS[j][i].to_string())
                    .alignment(Alignment::Center)
                    .block(Block::bordered()),
                    rows[j]
                );
            }

        }
    }


    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)?; 
                //self.show_key_press(key_event)?;
            }
            //Event::Key(key_event) if key_event.kind == KeyEventKind::Release => self.show_key_release(key_event)?,
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> io::Result<()> {
        match key_event.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.exit(),
            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => self.exit(),

            KeyCode::Char('a') => {
                self.display_text = String::from("19\n+\n2");
            },
            KeyCode::Char('d') => {
                self.display_text = String::from("");
            },
            KeyCode::Char(c) if App::KEYPAD_KEYS.as_flattened().contains(&c) => 
                self.handle_keypad_keys(&c),
            _ => {},

        }
        Ok(())
    }

    //let mut calculatoions = vec![];

    fn handle_keypad_keys(&mut self, key: &char) {
        if key == &'c' {
            self.clear();
            return;
         }

        if App::OPERATORS.contains(key) { //&& App::calculatoions[App::calculatoions.len()] {
            return;
        }

        self.display_text = key.to_string();
    }

    fn clear(&mut self) {
        self.display_text = String::from("");
        //App::calculatoions = [];
    }

    fn exit(&mut self) {
        self.exit = true;
    }
    
    //fn show_key_release(&mut self, key_event: KeyEvent) {

    // }
}

