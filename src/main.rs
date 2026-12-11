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

#[derive( Default)]
pub struct App {
    exit: bool,
    current_number_buffer: Vec<u8>,
    last_number: Token,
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

    const KEYPAD_WIDTH: u16  = App::KEYPAD_KEYS[0].len() as u16;
    const KEYPAD_HEIGHT: u16 = App::KEYPAD_KEYS.len() as u16;

    const OPERATORS: [char; 4] = ['+', '-', '*', '/'];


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

    
        
        let display_buffer: String = self.current_number_buffer.iter().map(|&d| (d + b'0') as char).collect();
        println!("\x1b[0;2H{:?}{}", self.current_number_buffer, display_buffer);

        let display = format!("{}\n\n{}", 
            match self.last_number { 
                Token::Num(num) => format!("{}", num), 
                _ => String::from(" ")
            },
            display_buffer
        );

        let display_paragraph = Paragraph::new(display)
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
                let key_char = App::KEYPAD_KEYS[j][i];
                frame.render_widget(
                    Paragraph::new(key_char.to_string())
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
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> io::Result<()> {
        match key_event.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.exit(),
            KeyCode::Char('c') => self.clear(),
            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => self.exit(),
            KeyCode::Char(c) if App::KEYPAD_KEYS.as_flattened().contains(&c) => 
                self.handle_keypad_keys(c, key_event),
            _ => {},

        }
        Ok(())
    }


    fn handle_keypad_keys(&mut self, key: char, key_event: KeyEvent) {

        if App::OPERATORS.contains(&key) {
            if matches!(self.last_number, Token::None) {
                self.last_number = Token::Num(self.current_number_buffer.iter().fold(0, |acc, &d| acc * 10 + d as u64) as f64);
                self.current_number_buffer = vec![];
                return;
            }

            let new_number: u64 = self.current_number_buffer.iter().fold(0, |acc, &d| acc * 10 + d as u64);
            let last_number_f64 = match self.last_number {
                Token::Num(num) => num,
                _ => 0 as f64
            };

            let calculated_number: f64 = match key_event.code {
                KeyCode::Char('/') => last_number_f64 / new_number as f64,
                KeyCode::Char('+') => last_number_f64 + new_number as f64,
                KeyCode::Char('-') => last_number_f64 - new_number as f64,
                KeyCode::Char('*') => last_number_f64 * new_number as f64,
                _ => 0 as f64,
            };
            self.last_number = Token::Num(calculated_number);
            self.current_number_buffer = vec![];
            return;
        }
        println!("\x1b[H{}", key);
        self.current_number_buffer.push(key.to_digit(10).unwrap_or(0) as u8);
    }

    fn clear(&mut self) {
        self.current_number_buffer = vec![];
        self.last_number = Token::None;
        print!("\x1b[H cleared");  
    }

    fn exit(&mut self) {
        self.exit = true;
    }

}

#[derive(Debug, Clone, Copy, Default)]
enum Token {
    Num(f64),
    /*Plus,
    Minus,
    Multiply,
    Divide,*/
    #[default] 
    None
}
