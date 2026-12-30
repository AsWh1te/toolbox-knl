mod app;

use app::App;
use std::io;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let result = App::default().run(&mut terminal);

    ratatui::restore();

    return result;
}