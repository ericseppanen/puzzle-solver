use solver::{Board, Day, FlipMode, Month, Solver};

#[test]
#[cfg_attr(debug_assertions, ignore = "too slow, will only run in release mode")]
fn exhaustive() {
    let flip_mode = FlipMode::Top;
    let pieces = flip_mode.create_pieces();

    let mut month_solutions = Vec::new();
    for month in 1..=12 {
        let month = Month::new(month);
        let mut day_solutions = Vec::new();
        for day in 1..=31 {
            let day = Day::new(day);
            let board = Board::for_date(month, day);
            let mut solver = Solver::new(board, pieces.clone());
            let mut count = 0;
            while let Some(_sol) = solver.solve() {
                //eprintln!("{_sol}");
                count += 1;
            }
            eprintln!("Found {count} solutions for {month}/{day}");
            day_solutions.push(count);
        }
        month_solutions.push(day_solutions);
    }
    assert_eq!(month_solutions, TOP_SOLUTIONS_COUNT);
}

const TOP_SOLUTIONS_COUNT: &[[usize; 31]] = &[
    [
        2, 6, 3, 5, 2, 0, 3, 4, 8, 1, 1, 1, 5, 2, 1, 2, 6, 8, 6, 5, 7, 7, 13, 4, 7, 1, 5, 4, 2, 5,
        5,
    ],
    [
        2, 2, 1, 2, 5, 1, 2, 0, 1, 3, 2, 1, 3, 3, 2, 1, 3, 0, 2, 2, 0, 0, 6, 4, 1, 5, 8, 5, 6, 2,
        10,
    ],
    [
        0, 0, 0, 1, 1, 0, 0, 2, 1, 2, 1, 0, 0, 1, 1, 0, 1, 0, 4, 1, 0, 0, 2, 0, 2, 2, 1, 2, 1, 1, 3,
    ],
    [
        3, 3, 3, 4, 12, 1, 1, 19, 2, 8, 4, 2, 4, 2, 10, 6, 4, 2, 3, 5, 7, 2, 14, 1, 2, 8, 3, 3, 9,
        0, 15,
    ],
    [
        5, 5, 0, 0, 1, 0, 3, 0, 1, 2, 3, 0, 2, 0, 0, 4, 3, 2, 0, 7, 0, 0, 5, 2, 4, 1, 4, 5, 3, 2, 9,
    ],
    [
        3, 3, 3, 3, 4, 0, 7, 6, 2, 2, 2, 1, 2, 4, 1, 2, 2, 2, 1, 1, 0, 1, 7, 1, 11, 4, 0, 6, 3, 0,
        12,
    ],
    [
        6, 0, 0, 3, 6, 0, 7, 7, 5, 5, 3, 1, 2, 1, 2, 2, 1, 1, 3, 2, 1, 0, 2, 1, 2, 2, 2, 3, 4, 1, 3,
    ],
    [
        3, 7, 3, 4, 8, 0, 7, 9, 4, 5, 3, 1, 6, 2, 1, 1, 4, 4, 2, 1, 1, 0, 9, 4, 5, 3, 9, 5, 8, 2, 9,
    ],
    [
        0, 3, 1, 1, 0, 1, 1, 2, 1, 5, 0, 0, 2, 1, 2, 0, 0, 2, 0, 1, 1, 0, 3, 1, 0, 2, 1, 5, 1, 0, 6,
    ],
    [
        4, 3, 0, 4, 3, 0, 3, 2, 2, 1, 2, 0, 3, 6, 2, 3, 4, 3, 3, 2, 1, 0, 9, 2, 4, 2, 0, 6, 3, 1,
        13,
    ],
    [
        2, 4, 1, 1, 6, 0, 7, 2, 3, 5, 3, 5, 5, 2, 3, 4, 5, 4, 1, 5, 1, 0, 5, 3, 5, 2, 3, 12, 4, 2,
        7,
    ],
    [
        0, 0, 3, 2, 3, 3, 6, 1, 2, 1, 1, 4, 4, 0, 5, 5, 3, 2, 2, 4, 1, 0, 4, 3, 1, 0, 4, 11, 0, 2,
        3,
    ],
];
