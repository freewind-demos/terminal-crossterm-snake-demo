use std::io::{stdout, Write};
use std::time::{Duration, Instant};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, size, Clear, ClearType, EnterAlternateScreen,
    LeaveAlternateScreen,
};

const GW: i32 = 16;
const GH: i32 = 16;
const MOVE_MS: u128 = 180;

type Cell = (i32, i32);

fn spawn_food(snake: &[Cell]) -> Option<Cell> {
    let mut used = std::collections::HashSet::new();
    for c in snake {
        used.insert(*c);
    }
    let mut free = Vec::new();
    for x in 0..GW {
        for y in 0..GH {
            let p = (x, y);
            if !used.contains(&p) {
                free.push(p);
            }
        }
    }
    if free.is_empty() {
        return None;
    }
    let idx = rand::random::<usize>() % free.len();
    Some(free[idx])
}

fn main() -> std::io::Result<()> {
    let mut stdout = stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide, Clear(ClearType::All))?;

    let mut snake: Vec<Cell> = vec![
        (GW / 2, GH / 2),
        (GW / 2 - 1, GH / 2),
        (GW / 2 - 2, GH / 2),
    ];
    let mut dir: Cell = (1, 0);
    let mut next_dir: Cell = (1, 0);
    let mut food = spawn_food(&snake).unwrap_or((0, 0));
    let mut game_over = false;
    let mut acc: u128 = 0;
    let mut last = Instant::now();
    let mut running = true;

    while running {
        let now = Instant::now();
        let dt = now.saturating_duration_since(last).as_millis();
        last = now;

        while event::poll(Duration::ZERO)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        running = false;
                    }
                    KeyCode::Char(' ') if game_over => {
                        snake = vec![
                            (GW / 2, GH / 2),
                            (GW / 2 - 1, GH / 2),
                            (GW / 2 - 2, GH / 2),
                        ];
                        dir = (1, 0);
                        next_dir = (1, 0);
                        game_over = false;
                        acc = 0;
                        food = spawn_food(&snake).unwrap_or((0, 0));
                    }
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                        if !game_over && dir != (0, 1) {
                            next_dir = (0, -1);
                        }
                    }
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                        if !game_over && dir != (0, -1) {
                            next_dir = (0, 1);
                        }
                    }
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                        if !game_over && dir != (1, 0) {
                            next_dir = (-1, 0);
                        }
                    }
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                        if !game_over && dir != (-1, 0) {
                            next_dir = (1, 0);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        if !game_over {
            acc += dt;
            if acc >= MOVE_MS {
                acc = 0;
                dir = next_dir;
                let head = snake[0];
                let nh = (head.0 + dir.0, head.1 + dir.1);
                if nh.0 < 0 || nh.0 >= GW || nh.1 < 0 || nh.1 >= GH {
                    game_over = true;
                } else {
                    let mut hit = false;
                    for i in 0..snake.len().saturating_sub(1) {
                        if snake[i] == nh {
                            hit = true;
                            break;
                        }
                    }
                    if hit {
                        game_over = true;
                    } else {
                        let eat = nh == food;
                        snake.insert(0, nh);
                        if eat {
                            match spawn_food(&snake) {
                                Some(f) => food = f,
                                None => game_over = true,
                            }
                        } else {
                            snake.pop();
                        }
                    }
                }
            }
        }

        let (tw, th) = size()?;
        execute!(stdout, MoveTo(0, 0), Clear(ClearType::FromCursorDown))?;
        let mut grid = vec![vec!['.'; GW as usize]; GH as usize];
        for (i, &(x, y)) in snake.iter().enumerate() {
            if x >= 0 && y >= 0 && x < GW && y < GH {
                let c = if i == 0 { 'H' } else { 's' };
                grid[y as usize][x as usize] = c;
            }
        }
        if food.0 >= 0 && food.1 >= 0 && food.0 < GW && food.1 < GH {
            grid[food.1 as usize][food.0 as usize] = 'o';
        }

        let mut lines: Vec<String> = Vec::new();
        lines.push(
            "Snake ASCII  H=head s=body o=food  WASD/arrows  space=retry  q/Esc=quit".to_string(),
        );
        let border: String = (0..GW as usize).map(|_| '-').collect();
        lines.push(format!("+{}+", border));
        for row in &grid {
            let mid: String = row.iter().collect();
            lines.push(format!("|{}|", mid));
        }
        lines.push(format!("+{}+", border));
        if game_over {
            lines.push("Game Over — 空格重开".to_string());
        }

        for (i, line) in lines.iter().enumerate() {
            if i as u16 >= th {
                break;
            }
            execute!(stdout, MoveTo(0, i as u16))?;
            let mut s = line.clone();
            if s.len() > tw as usize {
                s.truncate(tw as usize);
            }
            writeln!(stdout, "{}", s)?;
        }
        stdout.flush()?;

        std::thread::sleep(Duration::from_millis(16));
    }

    execute!(stdout, Show, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
