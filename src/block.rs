pub mod block {

    use std::{io::{self, Write}, time::{Duration}};
    use rand::Rng;
    use crossterm::cursor::{EnableBlinking, Hide, RestorePosition, Show};
    use crossterm::style::Color;
    use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
    use crossterm::{
        ExecutableCommand, QueueableCommand, execute,
        terminal, cursor,
        style::{self, Stylize},
        event::{self, poll, read, Event, KeyCode}
    };

    const C: &str = "██";
    
    fn crossterm_color(color: u8) -> Color {
        match color {
            // 0 is reserved for empty cells
            1 => style::Color::Red,
            2 => style::Color::Green,
            3 => style::Color::Blue,
            4 => style::Color::Yellow,
            5 => style::Color::Cyan,
            6 => style::Color::Grey,
            7 => style::Color::Magenta,
            _ => style::Color::White,
        }
    }

    pub fn show_message(message: &str, stdout: &mut io::Stdout, width_max: u16, height_max: u16)  -> io::Result<()> {
        let max_length_of_lines = message
                                                .lines()
                                                .map(|line| line.len())
                                                .max()
                                                .unwrap_or(0);
        let number_of_lines = message.lines().count();
        let offset_x = (width_max - (max_length_of_lines as u16) - 2)/2;
        let mut offset_y = (height_max - (number_of_lines as u16))/2;

        let top_line = "┌─".to_owned() + &"─".repeat(max_length_of_lines) + "─┐";
        stdout
            .queue(cursor::MoveTo(offset_x, offset_y-1))?
            .queue(style::Print( top_line ))?;

        for line in message.lines() {
            let left_alignement = (max_length_of_lines - line.len())/2;
            let right_alignement = max_length_of_lines - line.len() - left_alignement;
            let line_aligned = "│ ".to_owned() + &" ".repeat(left_alignement) + line + &" ".repeat(right_alignement) + " │";
            stdout
                .queue(cursor::MoveTo(offset_x, offset_y))?
                .queue(style::Print( line_aligned ))?;
            offset_y += 1;
        }

        let bottom_line = "└─".to_owned() + &"─".repeat(max_length_of_lines) + "─┘";
        stdout
            .queue(cursor::MoveTo(offset_x, offset_y))?
            .queue(style::Print( bottom_line ))?;
        stdout.flush()?;
        Ok(())
    }
    
    fn draw_points(points: &[(u16, u16)], offset_x: u16, offset_y: u16, colors: &[u8], stdout: &mut io::Stdout) -> io::Result<()> {

        for (&(x, y), &color) in points.iter().zip(colors.iter()) {
            stdout
                .queue(cursor::MoveTo(2*(x+offset_x+1), y+offset_y))?
                .queue(style::PrintStyledContent( C.with(crossterm_color(color))) )?;
        }
        stdout.flush()?;
        Ok(())
    }

    fn clear_points(points: &[(u16, u16)], offset_x: u16, offset_y: u16, stdout: &mut io::Stdout,) -> io::Result<()> {

        for &(x, y) in points {
            stdout
                .queue(cursor::MoveTo(2*(x+offset_x+1), y+offset_y))?
                .queue(style::Print( "  " ))?;
        }
        stdout.flush()?;
        Ok(())
    }

    pub fn draw_borders(offset_x: u16, offset_y: u16, width: u16, height: u16, stdout: &mut io::Stdout) -> io::Result<()> {
        for y in 0..height+1 {
            stdout.queue(cursor::MoveTo(2*offset_x, y))?
                    .queue(style::PrintStyledContent(C.with(style::Color::White)))?
                    .queue(cursor::MoveTo(2*(offset_x+width+1), y))?
                    .queue(style::PrintStyledContent(C.with(style::Color::White)))?;
        }
        for x in 0..width {
            stdout.queue(cursor::MoveTo(2*(offset_x+x+1), height))?
                    .queue(style::PrintStyledContent(C.with(style::Color::White)))?;
        }
        stdout.flush()?;
        Ok(())
    }

    pub fn init_state_matrix(width: u16, height: u16) -> Vec<Vec<u8>> {
        let state_matrix: Vec<Vec<u8>> = vec![vec![0; width as usize]; height as usize];
        state_matrix
    }

    pub fn row_is_fully_occupied(row: u16, state_matrix: &[Vec<u8>], width: u16) -> bool {
        let mut fully_occupied: bool = true;
        for x in 0..width {
            if state_matrix[row as usize][x as usize] == 0 { fully_occupied = false; }
        }
        fully_occupied
    }

    pub fn is_in_frame(points: &[(i16, i16)], width: u16, height: u16) -> bool {
        for (x, y) in points {
            if !(0..width as i16).contains(x) || !(0..height as i16).contains(y) {
                return false;
            }
        }
        true
    }

    pub struct Block {
        x: i16,
        y: i16,
        id: u8,
        status: u8,
        color: u8,
    }
    
    impl Block {
        pub fn new(x: u16, y: u16) -> Self {
            Self { 
                x       : x as i16, 
                y       : y as i16,
                id      : rand::rng().random_range(0..=5),
                status  : rand::rng().random_range(0..=3),
                color   : rand::rng().random_range(1..=7), 
            }
        }

        fn renew(&mut self, x: u16, y: u16) {
            self.x       = x as i16;
            self.y       = y as i16;
            self.id      = rand::rng().random_range(0..=5);
            self.status  = rand::rng().random_range(0..=3);
            self.color   = rand::rng().random_range(1..=7); 
        }

        fn to_points(&self) -> Option<[(i16, i16); 4]> {
            match self.id {
                0 => match self.status {
                    0 => Some([(self.x, self.y), (self.x+1, self.y  ), (self.x+2, self.y  ), (self.x+3, self.y  )]),
                    1 => Some([(self.x, self.y), (self.x,   self.y-1), (self.x  , self.y-2), (self.x  , self.y-3)]),
                    2 => Some([(self.x, self.y), (self.x-1, self.y  ), (self.x-2, self.y  ), (self.x-3, self.y  )]),
                    3 => Some([(self.x, self.y), (self.x  , self.y+1), (self.x  , self.y+2), (self.x  , self.y+3)]),
                    _ => None,
                },

                1 => match self.status {
                    0 => Some([(self.x, self.y), (self.x  , self.y-1), (self.x  , self.y-2), (self.x+1, self.y  )]),
                    1 => Some([(self.x, self.y), (self.x  , self.y-1), (self.x-1, self.y  ), (self.x-2, self.y  )]),
                    2 => Some([(self.x, self.y), (self.x-1, self.y  ), (self.x  , self.y+1), (self.x  , self.y+2)]),
                    3 => Some([(self.x, self.y), (self.x  , self.y+1), (self.x+1, self.y  ), (self.x+2, self.y  )]),
                    _ => None,
                },

                2 => match self.status {
                    0 => Some([(self.x, self.y), (self.x  , self.y-1), (self.x  , self.y-2), (self.x-1, self.y  )]),
                    1 => Some([(self.x, self.y), (self.x  , self.y+1), (self.x-1, self.y  ), (self.x-2, self.y  )]),
                    2 => Some([(self.x, self.y), (self.x+1, self.y  ), (self.x  , self.y+1), (self.x  , self.y+2)]),
                    3 => Some([(self.x, self.y), (self.x  , self.y-1), (self.x+1, self.y  ), (self.x+2, self.y  )]),
                    _ => None,
                }

                3 => match self.status {
                    0 => Some([(self.x, self.y), (self.x+1, self.y), (self.x  , self.y-1), (self.x, self.y+1)]),
                    1 => Some([(self.x, self.y), (self.x+1, self.y), (self.x-1, self.y  ), (self.x, self.y-1)]),
                    2 => Some([(self.x, self.y), (self.x-1, self.y), (self.x  , self.y-1), (self.x, self.y+1)]),
                    3 => Some([(self.x, self.y), (self.x+1, self.y), (self.x-1, self.y  ), (self.x, self.y+1)]),
                    _ => None,
                }

                4 => match self.status {
                    0 => Some([(self.x, self.y), (self.x+1, self.y), (self.x  , self.y-1), (self.x+1, self.y-1)]),
                    1 => Some([(self.x, self.y), (self.x-1, self.y), (self.x  , self.y-1), (self.x-1, self.y-1)]),
                    2 => Some([(self.x, self.y), (self.x-1, self.y), (self.x-1, self.y+1), (self.x  , self.y+1)]),
                    3 => Some([(self.x, self.y), (self.x+1, self.y), (self.x  , self.y+1), (self.x+1, self.y+1)]),
                    _ => None,
                }

                5 => match self.status {
                    0 => Some([(self.x, self.y), (self.x  , self.y-1), (self.x+1, self.y-1), (self.x-1, self.y  )]),
                    1 => Some([(self.x, self.y), (self.x  , self.y+1), (self.x-1, self.y  ), (self.x-1, self.y-1)]),
                    2 => Some([(self.x, self.y), (self.x+1, self.y  ), (self.x  , self.y+1), (self.x-1, self.y+1)]),
                    3 => Some([(self.x, self.y), (self.x  , self.y-1), (self.x+1, self.y  ), (self.x+1, self.y+1)]),
                    _ => None,
                }

                _ => None,
            }
        }
    
        pub fn draw(&self, offset_x: u16, offset_y: u16, stdout: &mut io::Stdout) -> io::Result<()> {

            let points: Vec<(u16, u16)> = self.to_points()
                                                .unwrap()
                                                .into_iter()
                                                .map(|(x, y)| (x as u16, y as u16))
                                                .collect();

            let colors: Vec<u8> = vec![self.color; 4];
            draw_points(
                &points,
                offset_x,
                offset_y,
                &colors,
                stdout
            )
        }


        pub fn clear(&self, offset_x: u16, offset_y: u16, stdout: &mut io::Stdout) -> io::Result<()> {

            let points: Vec<(u16, u16)> = self.to_points()
                                                .unwrap()
                                                .into_iter()
                                                .map(|(x, y)| (x as u16, y as u16))
                                                .collect();
            clear_points(
                &points,
                offset_x,
                offset_y,
                stdout
            )
        }

        fn is_collided(&self, state_matrix: &[Vec<u8>], width: u16, height: u16) -> bool {
            let mut collided: bool = false;
            let points = self.to_points().unwrap();
            if is_in_frame(&points, width, height) {
                for (x, y) in points {
                    if state_matrix[y as usize][x as usize] != 0 {
                        collided = true;
                    }
                }
            } else {
                collided = true;
            }
            collided
        }


        pub fn rotate(&mut self, state_matrix: &[Vec<u8>], offset_x: u16, offset_y: u16, width: u16, height: u16, stdout: &mut io::Stdout) {
            let moved_block = Self { x: self.x, y: self.y, id: self.id, status: (self.status + 1) % 4, color: self.color };
            if !moved_block.is_collided(state_matrix, width, height) {
                self.clear(offset_x, offset_y, stdout);
                self.status += 1;
                self.status %= 4;
                self.draw(offset_x, offset_y, stdout);
            }
        }

        pub fn move_left(&mut self, state_matrix: &[Vec<u8>], offset_x: u16, offset_y: u16, width: u16, height: u16, stdout: &mut io::Stdout) {
            let moved_block = Self { x: self.x-1, y: self.y, id: self.id, status: self.status, color: self.color };
            if !moved_block.is_collided(state_matrix, width, height) {
                self.clear(offset_x, offset_y, stdout);
                self.x -= 1;
                self.draw(offset_x, offset_y, stdout);
            }
        }

        pub fn move_right(&mut self, state_matrix: &[Vec<u8>], offset_x: u16, offset_y: u16, width: u16, height: u16, stdout: &mut io::Stdout) {
            let moved_block = Self { x: self.x+1, y: self.y, id: self.id, status: self.status, color: self.color };
            if !moved_block.is_collided(state_matrix, width, height) {
                self.clear(offset_x, offset_y, stdout);
                self.x += 1;
                self.draw(offset_x, offset_y, stdout);
            }
        }

        pub fn move_down(&mut self, state_matrix: &mut [Vec<u8>], offset_x: u16, offset_y: u16, width: u16, height: u16, stdout: &mut io::Stdout) -> bool {
            let moved_block = Self { x: self.x, y: self.y+1, id: self.id, status: self.status, color: self.color };
            let mut game_over: bool = false;
            if !moved_block.is_collided(state_matrix, width, height) {
                self.clear(offset_x, offset_y, stdout);
                self.y += 1;
                self.draw(offset_x, offset_y, stdout);
            } else {
                game_over = self.update_state_matrix_and_screen(state_matrix, offset_x, offset_y, width, height, stdout);
            }
            game_over
        }

        fn update_state_matrix_and_screen(&mut self, state_matrix: &mut [Vec<u8>], offset_x: u16, offset_y: u16, width: u16, height: u16, stdout: &mut io::Stdout) -> bool {
            for (x, y) in self.to_points().unwrap() {
                state_matrix[y as usize][x as usize] = self.color;
            }

            for y in 0..height {
                
                if row_is_fully_occupied(y, &state_matrix, width) {
                    let mut row_idx = y as usize;
                    while ( row_idx > 0 ) {
                        state_matrix[row_idx] = state_matrix[row_idx-1].clone();
                        row_idx -= 1;
                    }
                    state_matrix[row_idx] = vec![0; width as usize];

                    let mut to_be_cleared_points: Vec<(u16, u16)> = (0..width).flat_map(|i| (0..=y).map(move |j| (i, j))).collect();
                    clear_points(&to_be_cleared_points, offset_x, offset_y, stdout);

                    let mut points: Vec<(u16, u16)> = Vec::new();
                    let mut colors: Vec<u8> = Vec::new();
                    for j in 0..=y {
                        for i in 0..width {
                            if state_matrix[j as usize][i as usize] != 0 {
                                points.push((i, j));
                                colors.push(state_matrix[j as usize][i as usize]);
                            }
                        }
                    }
                    draw_points(&points, offset_x, offset_y, &colors, stdout);
                }
            }

            self.renew(width/2, 3);
            let mut game_over: bool = false;
            if self.is_collided(state_matrix, width, height) {
                game_over = true;
            }
            game_over
        }

    }
}

