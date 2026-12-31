use clap::Parser;
use log::{error, info};
use solver::{Board, Day, FlipMode, Month, Solver};

#[derive(Parser)]
struct Options {
    /// Find all solutions, not just one.
    #[arg(long)]
    pub find_all: bool,
    /// Only use the tiles top-side up.
    #[arg(long)]
    pub top_only: bool,
    /// Only use the tiles bottom-side up.
    #[arg(long)]
    pub bottom_only: bool,
    /// Month as an integer (1-12).
    pub month: u8,
    /// Day as an integer (1-31).
    pub day: Option<u8>,
}

fn main() {
    dumb_logger::init_with_level(log::Level::Info);

    let options = Options::parse();
    let flip_mode = match (options.top_only, options.bottom_only) {
        (false, false) => FlipMode::Both,
        (true, false) => FlipMode::Top,
        (false, true) => FlipMode::Bottom,
        _ => panic!("can't use --top-only and --bottom-only together"),
    };
    let pieces = flip_mode.create_pieces();

    let day_range = match options.day {
        Some(d) => d..=d,
        None => 1..=31,
    };

    let month = Month::new(options.month);

    for day in day_range {
        let day = Day::new(day);

        info!("board for {}/{}", options.month, day);

        let board = Board::for_date(month, day);
        let mut solver = Solver::new(board, pieces.clone());
        let mut count = 0u32;
        loop {
            match solver.solve() {
                Some(sol) => {
                    info!("{}", sol);
                    count += 1;
                    if !options.find_all {
                        break;
                    }
                }
                None => {
                    if count == 0 {
                        error!("No solutions found!\n");
                    } else {
                        info!("Found {} solutions.", count);
                    }
                    break;
                }
            }
        }
    }
}
