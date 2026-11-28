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


    const KEYS: [[&str; 4]; 4] = [
        ["7", "8", "9", "_"],
        ["4", "5", "6", "*"],
        ["1", "2", "3", "-"],
        ["_", "0", ",", "+"],
    ];
    /*const KEYS: [&str; 4*4] = [
        "7", "8", "9", "_",
        "4", "5", "6", "*",
        "1", "2", "3", "-",
        "_", "0", ",", "+",
    ];*/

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
            .alignment(Alignment::Center)
            .block(Block::bordered()
            .title(" Calculator ")
            .border_set(border::THICK)
        );



        frame.render_widget(display_paragraph, display_area);
        frame.render_widget(keypad_border, keypad_area);
        //DEBUG: print!("\x1b[H rendered display and keypad border");

        let mut debug_index = 1;
        
        for (i, collum) in collums.iter().enumerate() {
            let [ row_0, row_1, row_2, row_3 ] = Layout::vertical([
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
            ]).areas( *collum );

            let rows = [ row_0, row_1, row_2, row_3];

            for j in 0..4 {
                frame.render_widget(
                    Paragraph::new(App::KEYS[j][i].to_string())
                    .alignment(Alignment::Center)
                    .block(Block::bordered())
                    , rows[j]);
                //DEBUG: println!("\x1b[{};1H rendered key: {},{}, index: {}       ", debug_index, i, j, App::KEYS[j][i]);
                //DEBUG: debug_index += 1;
            }

        }
            
        /*for (i, collum) in collums.iter().enumerate() {
            let key = Paragraph::new(i.to_string())
                .block(Block::bordered())
                .alignment(Alignment::Center);

            frame.render_widget(key, *collum);
            
        }*/
    }


    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') 
                | KeyCode::Char('Q') => self.exit(),
            KeyCode::Char('c') 
                if key_event.modifiers.contains(KeyModifiers::CONTROL) 
                    => self.exit(),
            KeyCode::Char('a') => {
                self.display_text = String::from("hello");
            },
            KeyCode::Char('d') => {
                self.display_text = String::from("");
            },
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

/*#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Style;

    #[test]
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

        app.render(buf.area, &mut buf);

        let mut expected = Buffer::with_lines(vec![
            "┏━━━━━━━━━━━━━━━━━ Counter App ━━━━━━━━━━━━━━━━━━┓",
            "┃                 Counter One: 0                 ┃",
            "┃                 Counter Two: 0                 ┃",
            "┗━ Decrement <Left> Increment <Right> Quit <Q> ━━┛",
        ]);
        let title_style = Style::new().bold();
        let counter_style = Style::new().yellow();
        let key_style = Style::new().blue().bold();
        expected.set_style(Rect::new(18, 0, 13, 1), title_style);
        //expected.set_style(Rect::new(32, 1, 1, 1), counter_style);
        //expected.set_style(Rect::new(32, 2, 1, 1), counter_style);
        expected.set_style(Rect::new(13, 3, 6, 1), key_style);
        expected.set_style(Rect::new(30, 3, 7, 1), key_style);
        expected.set_style(Rect::new(43, 3, 4, 1), key_style);

        assert_eq!(buf, expected);
    }

    #[test]
    fn handle_key_event() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Up.into());
        assert_eq!(app.counter_one, 1);

        app.handle_key_event(KeyCode::Down.into());
        assert_eq!(app.counter_one, 0);

        let mut app = App::default();
        app.handle_key_event(KeyCode::Char('q').into());
        assert!(app.exit);
    }
}*/
