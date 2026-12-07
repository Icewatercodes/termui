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
    display_text: String,
    calculatoions: Vec<Token>,
    //current_number_buffer: Vec<char>,
    temp_char: char,
    temp_char_2: char,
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

        let mut last_operator: Token = Token::Plus;
        let mut _last_number: f64 = 0 as f64;
        let mut first_number: f64 = 0 as f64;

        if self.calculatoions.len() != 0 && self.calculatoions.len() == 1{
            if let Some(Token::Num(number)) = self.calculatoions.last() {
                first_number = *number;
            }
        } else if self.calculatoions.len() >= 2 {
            if !matches!(self.calculatoions.last(), Some(Token::Num(_))) {
                last_operator = self.calculatoions.last().cloned().unwrap_or(Token::Plus);

            }
        }

        let last_operator_char = match last_operator {
            Token::Plus => '+',
            Token::Minus => '-',
            Token::Multiply => '*',
            Token::Divide => '7',
            _ => ' '
        };

        let display = format!("{}\n{}\n{}", first_number, last_operator_char, 1);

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
                let key_char: char;
                if App::KEYPAD_KEYS[j][i] == 'C' {
                    key_char = self.temp_char_2;
                } else {
                    key_char = App::KEYPAD_KEYS[j][i];
                }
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
            KeyCode::Char(c) if App::KEYPAD_KEYS.as_flattened().contains(&c) => 
                self.handle_keypad_keys(c),
            _ => {},

        }
        Ok(())
    }


    fn handle_keypad_keys(&mut self, key: char) {
        self.calculatoions = vec![Token::Num(30.0), Token::Minus, Token::Num(20.0)];
        if key == 'c' {
            self.clear();
            return;
         }

        if App::OPERATORS.contains(&key) {
            if matches!(self.calculatoions.last(), Some(Token::Num(_))) || self.calculatoions.len() != 0 { return; }
            //self.calculatoions.push(self.char_buffer_to_float(self.current_number_buffer));
            self.calculatoions.push(Token::Num((self.temp_char as i32) as f64));
            match key {
                '+' => self.calculatoions.push(Token::Plus),
                '-' => self.calculatoions.push(Token::Minus),
                '*' => self.calculatoions.push(Token::Multiply),
                '/' => self.calculatoions.push(Token::Divide),
                _ =>  {}
            }
            return;
        }
        self.temp_char = key;
        println!("{:?}", self.calculatoions);
        //self.current_number_buffer.push(*key);
    }

    fn clear(&mut self) {
        self.display_text = String::from("");
        self.calculatoions = vec![];
    }

    fn exit(&mut self) {
        self.exit = true;
    }

}

#[derive(Debug, Clone, Copy)]
enum Token {
    Num(f64),
    Plus,
    Minus,
    Multiply,
    Divide,
}
