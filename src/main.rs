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


    fn draw(&self, frame: &mut Frame) {

        let [display_area, keypad_area] = Layout::vertical([
            Constraint::Length(5),
            Constraint::Fill(1), //Length(10),
        ])
        .areas(
            frame.area()
            .centered(
                Constraint::Length(50), //Calculator width 
                Constraint::Length(15),  //Calculator Height
            )
        );

        //let keys_area = 

        let display_paragraph = Paragraph::new(self.display_text.clone())
            .alignment(Alignment::Center)
            .block(Block::bordered()
            .title(" Calculator ")
            .border_set(border::THICK)
        );


        let keypad_border = Block::bordered().border_set(border::THICK);
        let key_one = Paragraph::new("key")
            .alignment(Alignment::Center)
        ;

        frame.render_widget(display_paragraph, display_area);
        frame.render_widget(keypad_border, keypad_area);
        //frame.render_widget(key_one, )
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
