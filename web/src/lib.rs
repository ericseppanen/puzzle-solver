#![no_std]

extern crate alloc;
extern crate wee_alloc;

// Use `wee_alloc` as the global allocator.
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

use js_sys::JsString;
//use log::{debug, info, Level};
use solver::{board_for_date, FlipMode, PieceKind, Solver, Square};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

struct Geometry {
    x_lines: u32,
    y_lines: u32,
    width: f64,
    height: f64,
    x_step: f64,
    y_step: f64,
}

impl Geometry {
    fn from_board(board: &Board) -> Self {
        let x_lines = 7;
        let y_lines = 7;

        let width = f64::from(board.canvas_width);
        let x_step = width / f64::from(x_lines);
        let height = f64::from(board.canvas_height);
        let y_step = height / f64::from(y_lines);

        Geometry {
            x_lines,
            y_lines,
            width,
            height,
            x_step,
            y_step,
        }
    }
}

struct Board {
    canvas_width: u32,
    canvas_height: u32,
    canvas: HtmlCanvasElement,
}

impl Board {
    fn new(canvas: HtmlCanvasElement) -> Self {
        Board {
            canvas_width: canvas.width(),
            canvas_height: canvas.height(),
            canvas,
        }
    }

    fn get_context(&self) -> CanvasRenderingContext2d {
        self.canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap()
    }

    fn draw_grid(&self) {
        let geo = Geometry::from_board(self);
        let ctx = self.get_context();

        ctx.begin_path();
        for x in 1..geo.x_lines {
            let x = f64::from(x) * geo.x_step;
            ctx.move_to(x, 0.0);
            ctx.line_to(x, geo.height);
        }
        for y in 1..geo.y_lines {
            let y = f64::from(y) * geo.y_step;
            ctx.move_to(0.0, y);
            ctx.line_to(geo.width, y);
        }
        ctx.stroke();
    }

    fn draw_square(&self, x: u32, y: u32, color: &str) {
        let geo = Geometry::from_board(self);
        let ctx = self.get_context();

        let x = f64::from(x) * geo.x_step;
        let y = f64::from(y) * geo.x_step;

        let color = JsString::from(color);
        ctx.set_fill_style(&color);
        ctx.fill_rect(x, y, geo.x_step, geo.y_step);
    }
}

#[wasm_bindgen]
pub struct State {
    #[allow(dead_code)]
    month: usize,
    #[allow(dead_code)]
    day: usize,
    solver: Solver,
    canvas: HtmlCanvasElement,
}

#[wasm_bindgen]
impl State {
    pub fn new(month: usize, day: usize, canvas: HtmlCanvasElement) -> Self {
        let pieces = FlipMode::Both.create_pieces();
        let pboard = board_for_date(month, day);
        let solver = Solver::new(pboard, pieces);
        State {
            month,
            day,
            solver,
            canvas,
        }
    }

    pub fn next_solution(&mut self) {
        let board = Board::new(self.canvas.clone());
        board.draw_grid();

        if let Some(solution) = self.solver.solve() {
            for (x, y, sq) in solution.iter_squares() {
                board.draw_square(x, y, square_color(sq));
            }
        }
    }
}

fn square_color(sq: Square) -> &'static str {
    match sq {
        Square::Date => "#f0f0f0",
        Square::Full(PieceKind(b'r')) => "#DDBEA9",
        Square::Full(PieceKind(b'R')) => "#FFD1AD",
        Square::Full(PieceKind(b'l')) => "#B7B7A4",
        Square::Full(PieceKind(b'L')) => "#A5A58D",
        Square::Full(PieceKind(b'C')) => "#6B705C",
        Square::Full(PieceKind(b'z')) => "#3F4238",
        Square::Full(PieceKind(b'Z')) => "#34372F",
        Square::Full(PieceKind(b'T')) => "#CB997E",
        _ => "#747070",
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    // let document = web_sys::window().unwrap().document().unwrap();
    // let canvas = document.get_element_by_id("canvas").unwrap();
    // let canvas: HtmlCanvasElement = canvas
    //     .dyn_into::<HtmlCanvasElement>()
    //     .map_err(|_| ())
    //     .unwrap();
}
