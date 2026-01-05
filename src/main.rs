#![allow(unused)]

use std::{io::{self, Write}, time::Duration, thread::sleep};
use rand::Rng;
use crossterm::cursor::{EnableBlinking, Hide, RestorePosition, Show};
use crossterm::terminal::{Clear, ClearType, EnterAlternateScreen, disable_raw_mode, enable_raw_mode};
use crossterm::{
    ExecutableCommand, QueueableCommand, execute,
    terminal, cursor,
    style::{self, Stylize},
    event::{self, poll, read, Event, KeyCode}
};
use figlet_rs::FIGfont;

mod block;
use block::block::Block;

use crate::block::block::{draw_borders, init_state_matrix, show_message};

fn main() -> io::Result<()> {

    let mut stdout = io::stdout();
    let (width_max, height_max) = terminal::size().unwrap();
    let width: u16 = 20;
    let height: u16 = height_max-1;
    let offset_x: u16 = 10;
    let offset_y: u16 = 0;
    let mut matrix = init_state_matrix(width, height);
    let mut foo = Block::new(width/2, 3);
    let mut wait = -1;
    let mut game_over = false;
    let mut quit = false;

    execute!(
        stdout,
        EnterAlternateScreen,
        Hide,
    )?;

    show_message("Welcome to the world of Tetris!", &mut stdout, width_max, height_max)?;
    sleep(Duration::from_secs(5));

    stdout.execute(Clear(ClearType::All))?;
    draw_borders(offset_x, offset_y, width, height, &mut stdout);
    enable_raw_mode()?;

    while (!quit){
        while (!game_over && !quit) {
            wait += 1;
            wait %= 100;
            if wait == 0 {
                game_over = foo.move_down(&mut matrix, offset_x, offset_y, width, height, &mut stdout);
            }
            if poll(Duration::from_millis(10))? {
                let event = read().unwrap();
                match event {
                    Event::Key(event) => {
                        match event.code {
                            KeyCode::Char('q') => { quit = true; },
                            KeyCode::Char('a') => { foo.move_left(&matrix, offset_x, offset_y, width, height, &mut stdout); },
                            KeyCode::Char('d') => { foo.move_right(&matrix, offset_x, offset_y, width, height, &mut stdout); },
                            KeyCode::Char('s') => { game_over = foo.move_down(&mut matrix, offset_x, offset_y, width, height, &mut stdout); },
                            KeyCode::Char('w') => { foo.rotate(&matrix, offset_x, offset_y, width, height, &mut stdout); },
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        if (game_over && !quit) {
            show_message("Game Over :(\nDo you want to continue?([y]/n)", &mut stdout, width_max, height_max)?;
            if poll(Duration::from_millis(10))? {
                let event = read().unwrap();
                match event {
                    Event::Key(event) => {
                        match event.code {
                            KeyCode::Char('n') => {
                                quit = true;
                                stdout.execute(Clear(ClearType::All))?;
                                show_message("Thanks for playing Tetris ;)\nGood Bye!", &mut stdout, width_max, height_max)?;
                                sleep(Duration::from_secs(5));
                            },
                            KeyCode::Char('y') | KeyCode::Enter => {
                                game_over = false;
                                stdout.execute(Clear(ClearType::All))?;
                                draw_borders(offset_x, offset_y, width, height, &mut stdout);
                                matrix = init_state_matrix(width, height);
                                foo = Block::new(width/2, 3);
                            },
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        if (quit) {
            stdout.execute(Clear(ClearType::All))?;
            show_message("Thanks for playing Tetris ;)\nGood Bye!", &mut stdout, width_max, height_max)?;
            sleep(Duration::from_secs(5));
        }

    }

    disable_raw_mode();
    stdout.execute(Show)?;
    stdout.execute(Clear(ClearType::All))?;
    stdout.execute(cursor::MoveTo(0, 0))?;

    Ok(())
}
