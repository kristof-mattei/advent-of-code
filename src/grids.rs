pub mod grid;
pub mod infinite_grid;

use std::cmp::PartialEq;
use std::ops::Index;
use std::slice::Iter;

use hashbrown::HashSet;

#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum HorizontalVerticalDirection {
    Up,
    Right,
    Down,
    Left,
}

impl std::ops::Not for HorizontalVerticalDirection {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum HorizontalVerticalDiagonalDirection {
    Up,
    UpRight,
    Right,
    DownRight,
    Down,
    DownLeft,
    Left,
    UpLeft,
}

impl std::ops::Not for HorizontalVerticalDiagonalDirection {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Up => Self::Down,
            Self::UpRight => Self::DownLeft,
            Self::Right => Self::Left,
            Self::DownRight => Self::UpLeft,
            Self::Down => Self::Up,
            Self::DownLeft => Self::UpRight,
            Self::Left => Self::Right,
            Self::UpLeft => Self::DownRight,
        }
    }
}

type HorizontalVerticalNeighbors<T> = HashSet<((T, T), HorizontalVerticalDirection)>;
type HorizontalVerticalDiagonalNeighbors<T> =
    HashSet<((T, T), HorizontalVerticalDiagonalDirection)>;

pub trait Neighbors {
    type Index: GridIndex;

    /// Gets the horizontal and vertical neighbors.
    fn hv_neighbors(
        &self,
        row_index: Self::Index,
        column_index: Self::Index,
    ) -> HorizontalVerticalNeighbors<Self::Index>;

    /// Gets the horizontal, vertical, and diagonal neighbors.
    fn hvd_neighbors(
        &self,
        row_index: Self::Index,
        column_index: Self::Index,
    ) -> HorizontalVerticalDiagonalNeighbors<Self::Index>;
}

pub trait GridIter {
    type GridRow;

    fn get_grid(&self) -> &Vec<Self::GridRow>;
    fn get_row_length(&self) -> usize;
    fn get_column_length(&self) -> usize;

    /// Iterates over the rows, from row 0 to the last row.
    fn row_iter(&'_ self) -> Iter<'_, Self::GridRow> {
        self.get_grid().iter()
    }

    /// Same as [`GridIter::row_iter`].
    fn y_iter(&'_ self) -> Iter<'_, Self::GridRow> {
        self.get_grid().iter()
    }

    /// Iterates over the columns, from column 0 to the last column.
    /// Each item is a `Vec` of the cells in one column, from row 0 to the last row.
    fn x_iter(&'_ self) -> XIter<'_, Self>
    where
        Self: Sized,
    {
        XIter::new(self)
    }

    /// Same as [`GridIter::x_iter`].
    fn column_iter(&'_ self) -> XIter<'_, Self>
    where
        Self: Sized,
    {
        XIter::new(self)
    }

    /// Iterates in row-major order: every column of row 0, then every column of row 1, and so on.
    fn row_column_index_value_iter(&'_ self) -> RowColumnIndexValueIter<'_, Self>
    where
        Self: Sized,
    {
        RowColumnIndexValueIter::new(self)
    }

    /// Iterates in column-major order: every row of column 0, then every row of column 1, and so on.
    /// Yields `((x, y), value)`, where `x` is the column index and `y` is the row index.
    fn x_y_value_iter(&'_ self) -> XYValueIter<'_, Self>
    where
        Self: Sized,
    {
        XYValueIter::new(self)
    }
}

pub trait GridIndex {}

impl GridIndex for usize {}
impl GridIndex for isize {}

/// An iterator over the columns of a grid.
///
/// This struct is created by [`GridIter::x_iter`] and [`GridIter::column_iter`]. See their documentation for more.
#[must_use]
pub struct XIter<'g, G> {
    grid: &'g G,
    column_index: usize,
    column_length: usize,
}

impl<'g, G> Iterator for XIter<'g, G>
where
    G: GridIter,
    G::GridRow: Index<usize>,
{
    type Item = Vec<&'g <G::GridRow as Index<usize>>::Output>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.column_index < self.column_length {
            let column = self
                .grid
                .get_grid()
                .iter()
                .map(|row| &row[self.column_index])
                .collect();

            self.column_index += 1;

            Some(column)
        } else {
            None
        }
    }
}

impl<'g, G: GridIter> XIter<'g, G> {
    fn new(grid: &'g G) -> XIter<'g, G> {
        Self {
            grid,
            column_index: 0,
            column_length: grid.get_column_length(),
        }
    }
}

/// An iterator over the cells of a grid and their `(x, y)` coordinates.
///
/// This struct is created by [`GridIter::x_y_value_iter`]. See its documentation for more.
#[must_use]
pub struct XYValueIter<'g, G> {
    grid: &'g G,
    row_index: usize,
    row_length: usize,
    column_index: usize,
    column_length: usize,
}

impl<G: GridIter> XYValueIter<'_, G>
where
    G: GridIter + Index<usize, Output = G::GridRow>,
    G::GridRow: Index<usize>,
{
    pub fn find<P: Fn(&<G::GridRow as Index<usize>>::Output) -> bool>(
        &self,
        predicate: P,
    ) -> Option<(usize, usize)> {
        for (xy, v) in XYValueIter::new(self.grid) {
            if predicate(v) {
                return Some(xy);
            }
        }

        None
    }
}

impl<'g, G: GridIter> XYValueIter<'g, G> {
    fn new(grid: &'g G) -> XYValueIter<'g, G> {
        Self {
            grid,
            row_index: 0,
            row_length: grid.get_row_length(),
            column_index: 0,
            column_length: grid.get_column_length(),
        }
    }
}

impl<'g, G> Iterator for XYValueIter<'g, G>
where
    G: GridIter + Index<usize, Output = G::GridRow>,
    G::GridRow: Index<usize>,
{
    type Item = ((usize, usize), &'g <G::GridRow as Index<usize>>::Output);

    fn next(&mut self) -> Option<Self::Item> {
        if self.column_index < self.column_length {
            let old = (
                (self.column_index, self.row_index),
                &self.grid[self.row_index][self.column_index],
            );

            // and go next
            if self.row_index + 1 == self.row_length {
                self.row_index = 0;

                self.column_index += 1;
            } else {
                self.row_index += 1;
            }

            Some(old)
        } else {
            None
        }
    }
}

/// An iterator over the cells of a grid and their `(row, column)` indices.
///
/// This struct is created by [`GridIter::row_column_index_value_iter`]. See its documentation for more.
#[must_use]
pub struct RowColumnIndexValueIter<'g, G> {
    grid: &'g G,
    row_index: usize,
    row_length: usize,
    column_index: usize,
    column_length: usize,
}

impl<G: GridIter> RowColumnIndexValueIter<'_, G>
where
    G: GridIter + Index<usize, Output = G::GridRow>,
    G::GridRow: Index<usize>,
{
    pub fn find<P: Fn(&<G::GridRow as Index<usize>>::Output) -> bool>(
        &self,
        predicate: P,
    ) -> Option<(usize, usize)> {
        for ((row_index, column_index), v) in self.grid.row_column_index_value_iter() {
            if predicate(v) {
                return Some((row_index, column_index));
            }
        }

        None
    }
}

impl<'g, G: GridIter> RowColumnIndexValueIter<'g, G> {
    fn new(grid: &'g G) -> RowColumnIndexValueIter<'g, G> {
        Self {
            grid,
            row_index: 0,
            row_length: grid.get_row_length(),
            column_index: 0,
            column_length: grid.get_column_length(),
        }
    }
}

impl<'g, G> Iterator for RowColumnIndexValueIter<'g, G>
where
    G: GridIter + Index<usize, Output = G::GridRow>,
    G::GridRow: Index<usize>,
{
    type Item = ((usize, usize), &'g <G::GridRow as Index<usize>>::Output);

    fn next(&mut self) -> Option<Self::Item> {
        if self.row_index < self.row_length && self.column_index < self.column_length {
            let old = (
                (self.row_index, self.column_index),
                &self.grid[self.row_index][self.column_index],
            );

            // and go next
            if self.column_index + 1 == self.column_length {
                self.column_index = 0;

                self.row_index += 1;
            } else {
                self.column_index += 1;
            }

            Some(old)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    #[test]
    fn test() {
        let first: Vec<char> = vec!['a', 'b', 'c'];

        let iter = first.iter();

        assert_eq!(vec![&'a', &'b', &'c'], iter.collect::<Vec<_>>());
    }
}
