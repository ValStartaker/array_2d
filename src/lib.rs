use std::ops::Index;

fn coordinates_to_index(coordinates: (usize, usize), rows: usize) -> usize {
    coordinates.1 * rows + coordinates.0
}

#[derive(Debug, Default)]
pub struct Array2D<T> {
    dimensions: (usize, usize),
    content: Vec<T>,
}

impl<T> Index<(usize, usize)> for Array2D<T> {
    type Output = T;
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        &self.content[index.1 * self.dimensions.0 + index.0]
    }
}

impl<T> Array2D<T> {
    pub fn try_new(content: Vec<T>, dimensions: (usize, usize)) -> Option<Self> {
        if content.len() != dimensions.0 * dimensions.1 {
            return None;
        }
        Some(Self {
            dimensions,
            content,
        })
    }
    pub fn new_with(content: T, dimensions: (usize, usize)) -> Self
    where
        T: Clone,
    {
        let content = vec![content; dimensions.0 * dimensions.1];
        Self {
            dimensions,
            content,
        }
    }
    pub fn dimensions(&self) -> (usize, usize) {
        (self.dimensions.0, self.dimensions.1)
    }
    pub fn get(&self, coordinates: (usize, usize)) -> Option<&T> {
        self.content
            .get(coordinates_to_index(coordinates, self.dimensions.0))
    }
    pub fn transpose(&self) -> Self
    where
        T: Clone,
    {
        let (rows, cols) = self.dimensions;
        let mut content = Vec::with_capacity(rows * cols);

        for j in 0..rows {
            for i in 0..cols {
                content.push(self[(j, i)].clone());
            }
        }

        Self {
            dimensions: (cols, rows),
            content,
        }
    }
    pub fn transpose_in_place(&mut self) {
        let (rows, cols) = self.dimensions;

        if rows == cols {
            // square
            for y in 0..rows {
                for x in (y + 1)..cols {
                    self.content.swap(
                        coordinates_to_index((x, y), rows),
                        coordinates_to_index((y, x), rows),
                    );
                }
            }
        } else {
            // non square
            let total = rows * cols;
            let mut visited = vec![false; total];

            for start in 1..(total - 1) {
                if visited[start] {
                    continue;
                }
                let mut current = start;
                loop {
                    let next = (current % cols) * rows + (current / cols);
                    if next == start {
                        break;
                    }
                    self.content.swap(current, next);
                    visited[next] = true;
                    current = next;
                }
            }
        }

        self.dimensions = (cols, rows);
    }
    pub fn row_iter(&self, row_index: usize) -> impl Iterator<Item = &T> {
        self.content
            .iter()
            .skip(self.dimensions.0 * row_index)
            .take(self.dimensions.0)
    }
    pub fn col_iter(&self, col_index: usize) -> impl Iterator<Item = &T> {
        self.content
            .iter()
            .skip(col_index)
            .step_by(self.dimensions.0)
    }
    pub fn rowwise_iter(&self) -> impl Iterator<Item = &T> {
        self.content.iter()
    }
    pub fn colwise_iter(&self) -> impl Iterator<Item = &T> {
        (0..self.dimensions.0).flat_map(move |col_index| {
            self.content
                .iter()
                .skip(col_index)
                .step_by(self.dimensions.0)
        })
    }
    pub fn diag_iter(&self) -> Option<impl Iterator<Item = &T>> {
        if self.dimensions.0 != self.dimensions.1 {
            return None;
        }
        Some(
            self.content
                .iter()
                .step_by(self.dimensions.0 + 1)
                .take(self.dimensions.0),
        )
    }
    pub fn anti_diag_iter(&self) -> Option<impl Iterator<Item = &T>> {
        if self.dimensions.0 != self.dimensions.1 {
            return None;
        }
        let n = self.dimensions.0;
        Some(self.content.iter().skip(n - 1).step_by(n - 1).take(n))
    }
}

#[macro_export]
macro_rules! array2d {
    ($content:expr; $dimensions:expr) => {
        Array2D::new_with($content, $dimensions)
    };
}
