//! A library for solving calendar puzzles.
//!
//! Each piece is fit into place by its top-row pixel that is furthest left.
//!
//! For example, a 2x3 rectangle has only two possible orientations:
//! ```plaintext
//! *..    *.
//! ... -> ..
//!        ..
//! ```
//!
//! A 2x3 L-shaped piece would have eight possible orientations (assuming we
//! allow either the top or bottom of the piece).
//! ```plaintext
//! *   *   *   * *. *. *.. *..
//! ... .   . ... .   . .     .
//!     .. ..     .   .
//! ```
//!
//! A T-shaped piece would have 4 possible orientations (again, allowing top
//! or bottom):
//! ```plaintext
//! *   * *..  *
//! .. ..  .  ...
//! .   .
//! ```
//!
//! With this representation, we can recursively find all solutions, by picking
//! the top row with empty pixels, and trying each piece such that its top-left
//! pixel fills that hole.
//!
//! A board would be an NxM array, with some holes already filled.
//! ```plaintext
//! ......
//! ......
//! ......
//! ...x..
//! ```
//!
//! An attempted fit would either return a new board, e.g.
//! ```plaintext
//! aaaa..
//! .a....
//! ...x..
//! ```
//!
//! or a failure (a piece tried to extend outside the board, or collided with another piece.)
//!
//! Each permutation of pieces + orientations leads to a deterministic solution attempt.

#![cfg_attr(not(test), no_std)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt::{Debug, Display, Write as _};
use log::{debug, trace};
use tinyvec::ArrayVec;

#[rustfmt::skip]
const PIECES: [(char, [&str; 3]); 8] = [
    ('R', [ // 2x3 rectangle
        "...",
        "...",
        "",
    ]),
    ('r', [ // 2x3 rectangle with corner missing
        "..",
        "...",
        "",
    ]),
    ('L', [ // Square L
    "...",
        ".",
        "."
    ]),
    ('l', [ // Long L
        "....",
        ".",
        "",
    ]),
    ('C', [ // C shape
        "...",
        ". .",
        "",
    ]),
    ('Z', [ // Long zigzag
        "  ..",
        "...",
        "",
    ]),
    ('z', [ // Square zigzag
        "..",
        " .",
        " ..",
    ]),
    ('T', [ // Asymmetric T
        "....",
        "  .",
        "",
    ]),
];

/// A 2d coordinate.
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pixel {
    pub x: u8,
    pub y: u8,
}

// Implement ordering by row then column (y then x)
impl PartialOrd for Pixel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Pixel {
    fn cmp(&self, other: &Self) -> Ordering {
        let tup = (self.y, self.x);
        let other = (other.y, other.x);
        tup.cmp(&other)
    }
}

impl From<(u8, u8)> for Pixel {
    fn from((x, y): (u8, u8)) -> Self {
        Pixel { x, y }
    }
}

impl From<&(u8, u8)> for Pixel {
    fn from((x, y): &(u8, u8)) -> Self {
        Pixel { x: *x, y: *y }
    }
}

/// A description of the piece and its geomotry.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece {
    /// A character identifying the piece.
    pub id: char,
    /// Coordinates of its pixels.
    pub pixels: ArrayVec<[Pixel; 8]>,
}

// Required to be able to create an `ArrayVec<Piece>`
impl Default for Piece {
    fn default() -> Self {
        Self {
            id: ' ', // equivalent to Square::Empty
            pixels: Default::default(),
        }
    }
}

impl Display for Piece {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use core::fmt::Write;

        let mut row = 0;
        let mut col = 0;
        for pixel in &self.pixels {
            if pixel.y > row {
                assert!(pixel.y - row == 1);
                f.write_char('\n')?;
                row = pixel.y;
                col = 0;
            }
            let spaces = pixel.x - col;
            for _ in 0..spaces {
                f.write_char(' ')?;
            }
            f.write_char(self.id)?;
            col += spaces + 1;
        }

        // End with a newline.
        if col != 0 {
            f.write_char('\n')?;
        }
        Ok(())
    }
}

impl Piece {
    /// Build a Piece from an array-of-strings representation.
    pub fn from_str(id: char, s: &[&str]) -> Self {
        let mut pixels = ArrayVec::new();
        for (y, row) in s.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c != ' ' {
                    let x: u8 = x.try_into().unwrap();
                    let y: u8 = y.try_into().unwrap();
                    pixels.push((x, y).into())
                }
            }
        }
        Piece { id, pixels }.canonical()
    }

    fn kind(&self) -> PieceKind {
        let id_byte = u8::try_from(self.id).expect("piece id doesn't fit in u8");
        PieceKind(id_byte)
    }

    // Build a Piece from a set of coordinates.
    #[allow(dead_code)]
    fn from_coords<T, const N: usize>(id: char, coords: [T; N]) -> Piece
    where
        T: Into<Pixel>,
    {
        Piece {
            id,
            pixels: coords.into_iter().map(|t| t.into()).collect(),
        }
        .canonical()
    }

    /// Convert to canonical form.
    ///
    /// The leftmost pixel must be at X=0.
    /// The topmost pixel must be at Y=0.
    /// The pixels must be sorted by Y value (row), then by X value.
    fn canonical(mut self) -> Self {
        self.pixels.sort();
        let min_y = self.pixels.first().unwrap().y;
        let mut min_x = u8::MAX;
        for pixel in &mut self.pixels {
            if pixel.x < min_x {
                min_x = pixel.x;
            }
        }
        for pixel in &mut self.pixels {
            pixel.y -= min_y;
            pixel.x -= min_x;
        }
        self
    }

    /// Rotate the piece clockwise.
    pub fn rotate(&self) -> Self {
        // A clockwise rotation means:
        // X = -Y (or N-Y for any integer N)
        // Y = X
        let mut piece = self.clone();
        for pixel in &mut piece.pixels {
            let x = pixel.x;
            // To ensure we don't underflow, push everything way out to the right.
            // This will be corrected by the call to canonical().
            pixel.x = u8::MAX - pixel.y;
            pixel.y = x;
        }

        piece.canonical()
    }

    /// Mirror the piece around the Y axis.
    pub fn flip(&self) -> Self {
        // A flip means:
        // X = -X (or N-X for any integer N)
        let mut piece = self.clone();
        for pixel in &mut piece.pixels {
            // To ensure we don't underflow, push everything way out to the right.
            // This will be corrected by the call to canonical().
            pixel.x = u8::MAX - pixel.x;
        }

        piece.canonical()
    }

    /// The offset of the first top-row pixel, from the piece left side.
    pub fn top_offset(&self) -> u8 {
        self.pixels[0].x
    }
}

const BOARD_WIDTH: usize = 7;
const BOARD_HEIGHT: usize = 7;

/// The contents of a square on the board.
#[derive(Debug, Clone, Copy)]
pub enum Square {
    /// An empty square.
    Empty,
    /// The border of the puzzle board.
    Border,
    /// The month and day we must leave empty.
    Date,
    /// A square occupied by a piece.
    Full(PieceKind),
}

impl Display for Square {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let c = match self {
            Square::Empty => ' ',
            Square::Border => '░',
            Square::Date => '*',
            Square::Full(kind) => kind.into(),
        };
        f.write_char(c)
    }
}

impl Square {
    fn is_empty(&self) -> bool {
        matches!(self, Square::Empty)
    }

    fn is_occupied(&self) -> bool {
        !self.is_empty()
    }
}

/// A square that's part of a particular piece.
///
/// This is used to format the piece display.

#[derive(Debug, Clone, Copy)]
pub struct PieceKind(pub u8);

impl From<&PieceKind> for char {
    fn from(kind: &PieceKind) -> Self {
        kind.0.into()
    }
}

/// A month number, between 1 and 12.
#[derive(Clone, Copy, Debug)]
pub struct Month(u8);

impl Display for Month {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl Month {
    /// Construct a `Month`.
    ///
    /// Will panic if the day is not in the range [1, 31].
    pub fn new(month: impl TryInto<u8>) -> Self {
        match month.try_into() {
            Ok(month @ 1..=12) => Self(month),
            _ => panic!("month out of range"),
        }
    }
}

/// A day of the month, between 1 and 31.
#[derive(Clone, Copy, Debug)]
pub struct Day(u8);

impl Display for Day {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl Day {
    /// Construct a `Day`.
    ///
    /// Will panic if the day is not in the range [1, 31].
    pub fn new(day: impl TryInto<u8>) -> Self {
        match day.try_into() {
            Ok(day @ 1..=31) => Self(day),
            _ => panic!("day out of range"),
        }
    }
}

/// A game board.
#[derive(Clone)]
pub struct Board {
    /// The squares of the board.
    pub squares: [Square; BOARD_WIDTH * BOARD_HEIGHT],
}

impl Default for Board {
    fn default() -> Self {
        Self {
            squares: [Square::Empty; BOARD_WIDTH * BOARD_HEIGHT],
        }
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use core::fmt::Write;

        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                let raw_offset = y * BOARD_WIDTH + x;
                let c = self.squares[raw_offset];
                Display::fmt(&c, f)?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}

impl Board {
    /// Create the board for a specific date.
    ///
    /// Note that this allows invalid dates such as February 31, as they are
    /// possible on the board.
    pub fn for_date(month: Month, day: Day) -> Board {
        let month = month.0 - 1;
        let day = day.0 - 1;

        let mut board = Board::default();

        // Weird board boundary.
        board.set_border(6, 0).unwrap();
        board.set_border(6, 1).unwrap();
        board.set_border(3, 6).unwrap();
        board.set_border(4, 6).unwrap();
        board.set_border(5, 6).unwrap();
        board.set_border(6, 6).unwrap();

        // Months occupy the first two rows.
        // Dirty hack: don't use offset_to_pixel because it doesn't
        // account for the board obstruction in the upper right.
        let my = month / 6;
        let mx = month % 6;
        board.set_date(mx, my).unwrap();

        // Days start at x=0, y=2.
        let day1_offset = BOARD_WIDTH * 2;
        let day_offset = day1_offset + usize::from(day);
        let day_pixel = Board::offset_to_pixel(day_offset);
        board.set_date(day_pixel.x, day_pixel.y).unwrap();

        board
    }

    /// An iterator over the squares.
    ///
    /// Each item is (x-coordinate, y-coordinate, contents).
    pub fn iter_squares(&self) -> impl Iterator<Item = (u32, u32, Square)> + '_ {
        // range.zip is equivalent to Iterator::enumerate but with a different integer type
        (0u32..).zip(self.squares.iter()).map(|(idx, c)| {
            let x = idx % 7;
            let y = idx / 7;
            (x, y, *c)
        })
    }
}

#[derive(Debug)]
struct Collision;

impl Board {
    fn fill_square(&mut self, kind: PieceKind, x: usize, y: usize) -> Result<(), Collision> {
        self.set_square(Square::Full(kind), x, y)
    }

    /// Mark a board square as being the border.
    fn set_border(&mut self, x: usize, y: usize) -> Result<(), Collision> {
        self.set_square(Square::Border, x, y)
    }

    /// Mark a board square as containing part of the date.
    fn set_date(&mut self, x: impl Into<usize>, y: impl Into<usize>) -> Result<(), Collision> {
        self.set_square(Square::Date, x.into(), y.into())
    }

    fn set_square(&mut self, square: Square, x: usize, y: usize) -> Result<(), Collision> {
        if x >= BOARD_WIDTH {
            debug!("off x edge");
            return Err(Collision);
        }
        if y >= BOARD_HEIGHT {
            debug!("off y edge");
            return Err(Collision);
        }

        let raw_offset = y * BOARD_WIDTH + x;

        trace!("fill_square({},{}) -> {}", x, y, raw_offset);

        let location = &mut self.squares[raw_offset];
        if location.is_occupied() {
            debug!("hit filled square at offset {}", raw_offset);
            return Err(Collision);
        }

        *location = square;
        Ok(())
    }

    fn first_empty(&self) -> usize {
        // count the number of filled squares.
        self.squares.iter().take_while(|s| s.is_occupied()).count()
    }

    fn offset_to_pixel(offset: usize) -> Pixel {
        let x = offset % BOARD_WIDTH;
        let y = offset / BOARD_WIDTH;
        assert!(y < BOARD_HEIGHT);
        let x: u8 = x.try_into().unwrap();
        let y: u8 = y.try_into().unwrap();
        Pixel { x, y }
    }

    fn try_place(&mut self, piece: &Piece) -> Result<(), Collision> {
        let board_raw_offset = self.first_empty();
        let offset = Board::offset_to_pixel(board_raw_offset);
        let piece_offset = piece.top_offset();
        let x = offset.x.checked_sub(piece_offset).ok_or(Collision)?;
        let y = offset.y;

        trace!("try_place {} {}", board_raw_offset, piece_offset);

        for pixel in &piece.pixels {
            let x = (x + pixel.x) as usize;
            let y = (y + pixel.y) as usize;

            self.fill_square(piece.kind(), x, y).inspect_err(|_| {
                debug!(
                    "failed to fill at {:?} with offset {:?}: ({}, {})",
                    pixel, offset, x, y
                );
            })?;
        }
        Ok(())
    }
}

/// Which sides of the pieces are allowed.
pub enum FlipMode {
    /// Allow both top and bottom sides.
    Both,
    /// Allow only the top sides.
    Top,
    /// Allow only the bottom sides.
    Bottom,
}

impl FlipMode {
    /// Create all the pieces and their allowed orientations.
    pub fn create_pieces(&self) -> Vec<Choice<Piece>> {
        PIECES
            .iter()
            .map(|(id, s)| {
                let piece = Piece::from_str(*id, s);
                self.create_choices(piece)
            })
            .collect()
    }

    fn create_choices(&self, piece: Piece) -> Choice<Piece> {
        let mut choices = ArrayVec::new();
        let (upside, downside) = match self {
            FlipMode::Both => (true, true),
            FlipMode::Top => (true, false),
            FlipMode::Bottom => (false, true),
        };
        if upside {
            let piece1 = piece.clone();
            let piece2 = piece1.rotate();
            let piece3 = piece2.rotate();
            let piece4 = piece3.rotate();
            choices.extend([piece1, piece2, piece3, piece4]);
        }
        if downside {
            let piece5 = piece.flip();
            let piece6 = piece5.rotate();
            let piece7 = piece6.rotate();
            let piece8 = piece7.rotate();
            choices.extend([piece5, piece6, piece7, piece8]);
        }

        Choice::new(choices)
    }
}

/// All the allowed orientations for a piece.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice<T>
where
    T: Default,
{
    choices: ArrayVec<[T; 8]>,
}

impl<T> Display for Choice<T>
where
    T: Default + Display,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use core::fmt::Write;

        let mut newline = false;
        for p in &self.choices {
            if newline {
                f.write_char('\n')?;
            } else {
                newline = true;
            }
            p.fmt(f)?;
        }
        Ok(())
    }
}

impl<T> Choice<T>
where
    T: Default + Clone + PartialEq + Ord,
{
    fn new(mut choices: ArrayVec<[T; 8]>) -> Self {
        choices.sort();

        // Deduplicate the list of choices. The standard library gives us a dedup() method,
        // but ArrayVec doesn't have one.
        let mut previous: Option<T> = None;
        choices.retain(|element| {
            if Some(element) == previous.as_ref() {
                false
            } else {
                previous = Some(element.clone());
                true
            }
        });

        Self { choices }
    }
}

#[derive(Debug, Clone)]
struct PermGen<T>
where
    T: Default,
{
    // Stores a bunch of choices, and provides an iterator
    // that can generate all permutations.
    pub items: Vec<Choice<T>>,
    pub prefix: Vec<T>,
    pub index: usize,
    pub choice: usize,
}

#[derive(Debug)]
enum PermStep<T>
where
    T: Default,
{
    Done,
    Perm(Vec<T>),
    Child(PermGen<T>),
}

impl<T> PermGen<T>
where
    T: Debug + Default + Clone,
{
    fn new(items: &[Choice<T>]) -> Self {
        Self {
            prefix: vec![],
            items: Vec::from(items),
            index: 0,
            choice: 0,
        }
    }

    // Return the next child if we can, otherwise None.
    fn next_child(&mut self) -> Option<Self> {
        // We have exhausted all the available permutations for this prefix.
        if self.index >= self.items.len() {
            return None;
        }

        let mut prefix = self.prefix.clone();
        let item = &self.items[self.index];
        let choice_len = item.choices.len();
        let x = &item.choices[self.choice];
        prefix.push(x.clone());

        let items_left = &self.items[..self.index];
        let items_right = &self.items[self.index + 1..];
        let items = [items_left, items_right]
            .into_iter()
            .flatten()
            .cloned()
            .collect();

        // Mutate self so next time we'll return the next possible child.
        // First walk the choices of the given index;
        // then within that choice walk the remaining items.
        self.choice += 1;
        if self.choice >= choice_len {
            self.index += 1;
            self.choice = 0;
        }

        Some(Self {
            prefix,
            items,
            index: 0,
            choice: 0,
        })
    }

    fn gen(&mut self) -> PermStep<T> {
        match self.items.len() {
            0 => {
                // This is perhaps a little inefficient, because
                // to get here we unnecessarily cloned the prefix,
                // and new we're cloning it again.
                PermStep::Perm(self.prefix.clone())
            }
            _ => match self.next_child() {
                Some(child) => PermStep::Child(child),
                None => PermStep::Done,
            },
        }
    }
}

impl<T> IntoIterator for PermGen<T>
where
    T: Debug + Clone + Default,
{
    type Item = Vec<T>;

    type IntoIter = PermIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        PermIter { stack: vec![self] }
    }
}

struct PermIter<T>
where
    T: Default,
{
    stack: Vec<PermGen<T>>,
}

impl<T> Iterator for PermIter<T>
where
    T: Debug + Clone + Default,
{
    type Item = Vec<T>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let perm_gen = self.stack.last_mut()?;
            match perm_gen.gen() {
                PermStep::Done => {
                    self.stack.pop();
                    continue;
                }
                PermStep::Perm(p) => {
                    self.stack.pop();
                    return Some(p);
                }
                PermStep::Child(c) => {
                    self.stack.push(c);
                    continue;
                }
            }
        }
    }
}

/// A board solver.
pub struct Solver {
    stack: Vec<(Board, PermGen<Piece>)>,
    solutions_count: usize,
}

impl Solver {
    /// Create a new solver for a specific board and set of pieces.
    pub fn new(board: Board, pieces: Vec<Choice<Piece>>) -> Self {
        let tup = (board, PermGen::new(&pieces));
        Solver {
            stack: vec![tup],
            solutions_count: 0,
        }
    }

    /// Return a new solution, if one is possible.
    pub fn solve(&mut self) -> Option<Board> {
        loop {
            let (board, perm_gen) = match self.stack.last_mut() {
                Some(p) => p,
                None => {
                    return None;
                }
            };

            match perm_gen.gen() {
                PermStep::Done => {
                    // No more pieces left in this permutation.
                    // That means we're on a hopeless path.
                    // Pop one board off the stack.
                    debug!("failed path");
                    self.stack.pop();
                }
                PermStep::Perm(_p) => {
                    // We have returned a complete permutation.
                    // That means... we're done?
                    debug!("SOLVED!\n");
                    self.solutions_count += 1;
                    let (solved_board, _) = self.stack.pop().unwrap();
                    return Some(solved_board);
                }
                PermStep::Child(c) => {
                    trace!("new child");
                    // A new child permutation was generated.
                    // Try to place the piece that's at the end
                    // of c.prefix.
                    // FIXME: this is too confusing.

                    let piece = c.prefix.last().unwrap();

                    let mut new_board = board.clone();
                    match new_board.try_place(piece) {
                        Ok(_) => {
                            debug!("successful placement: {}", piece.id);
                            debug!("{}", new_board);
                            self.stack.push((new_board, c));
                        }
                        Err(_) => {
                            debug!("failed placement: {}", piece.id);
                            // Don't push the new child onto the stack.
                            // That will cause us to try other paths.
                            // We also discard the failed board.
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use tinyvec::array_vec;

    use super::*;

    #[test]
    fn test_piece_display() {
        let piece = Piece {
            id: '.',
            pixels: array_vec![Pixel { x: 0, y: 0 }, Pixel { x: 1, y: 1 }],
        };
        let s = format!("{}", piece);
        assert_eq!(s, ".\n .\n");

        let s2 = format!("{}", piece.flip());
        assert_eq!(s2, " .\n.\n");

        let s3 = format!("{}", piece.rotate());
        assert_eq!(s3, " .\n.\n");
    }

    #[test]
    fn test_piece_choices() {
        fn create<T, const N: usize>(coords: [T; N]) -> Choice<Piece>
        where
            T: Into<Pixel>,
        {
            let mode = FlipMode::Both;
            mode.create_choices(Piece::from_coords('.', coords))
        }

        let choices = create([(1, 2)]);
        assert_eq!(choices.choices.len(), 1);

        let choices = create([(1, 2), (2, 1)]);
        assert_eq!(choices.choices.len(), 2);

        let choices = create([(1, 2), (2, 1), (2, 2)]);
        assert_eq!(choices.choices.len(), 4);

        let choices = create([(1, 1), (2, 1), (3, 2)]);
        assert_eq!(choices.choices.len(), 8);
    }

    #[test]
    fn perm_test() {
        let perms = PermGen::new(&[
            Choice {
                choices: array_vec!['a', 'A'],
            },
            Choice {
                choices: array_vec!['b', 'B'],
            },
            Choice {
                choices: array_vec!['c', 'C'],
            },
        ]);

        let mut iter = perms.into_iter();

        assert_eq!(iter.next().unwrap(), vec!['a', 'b', 'c']);
        assert_eq!(iter.next().unwrap(), vec!['a', 'b', 'C']);
        assert_eq!(iter.next().unwrap(), vec!['a', 'B', 'c']);

        // 48 total iterations, minus those examined above.
        assert_eq!(iter.count(), 45);
    }

    #[test]
    fn string_to_piece() {
        #[rustfmt::skip]
        let s1 = [
            "...",
            ". ."
        ];

        let p1 = Piece::from_str('R', &s1);

        let c1 = [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1)];
        let p1a = Piece::from_coords('R', c1);

        assert_eq!(p1, p1a);
    }
}
