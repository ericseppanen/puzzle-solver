extern crate alloc;

use js_sys::JsString;
//use log::{debug, info, Level};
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
        // This number includes the outside border lines, which we don't draw.
        let x_lines = 8;
        let y_lines = 8;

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

    fn draw_square(&self, x: u32, y: u32) {
        let geo = Geometry::from_board(self);
        let ctx = self.get_context();

        let x = f64::from(x) * geo.x_step;
        let y = f64::from(y) * geo.x_step;

        let color = JsString::from("blue");
        ctx.set_fill_style(&color);
        ctx.fill_rect(x, y, geo.x_step, geo.y_step);
    }
}

#[wasm_bindgen]
pub fn draw(canvas: HtmlCanvasElement) {
    let board = Board::new(canvas);
    board.draw_grid();
    board.draw_square(1, 2);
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
