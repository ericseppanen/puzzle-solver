use log::{error, info};
use solver::{board_for_date, FlipMode, Solver};
use structopt::StructOpt;

#[derive(StructOpt)]
struct Options {
    /// Find all solutions, not just one.
    #[structopt(long)]
    pub find_all: bool,
    #[structopt(long)]
    pub top_only: bool,
    #[structopt(long)]
    pub bottom_only: bool,
    /// Month as an integer (1-12).
    pub month: usize,
    /// Day as an integer (1-31).
    pub day: Option<usize>,
}

fn main() {
    dumb_logger::init_with_level(log::Level::Info);

    let options = Options::from_args();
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
    for day in day_range {
        let board = board_for_date(options.month, day);
        let mut solver = Solver::new(board, pieces.clone());
        loop {
            match solver.solve() {
                Some(sol) => {
                    info!("{}", sol);
                    if !options.find_all {
                        break;
                    }
                }
                None => {
                    let count = solver.solutions_count();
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
