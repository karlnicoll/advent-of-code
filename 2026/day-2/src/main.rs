use std::fs;
use std::fmt;

fn read_travel_plan(file_name: &str) -> Vec<u8> {
    let mut result = fs::read(file_name).unwrap();
    // Strip trailing newline.
    let _ = result.pop().unwrap();
    result
}

/// The Guide book can be used to look up the distance between two points.
struct GuideBook {

    /// The two-dimensional grid containing the distances between any two points
    /// on the track.
    grid: Vec<usize>,

    /// The string of waypoints.
    waypoints: Vec<u8>
}

impl GuideBook {
    /// Create a new guide book.
    pub fn new(waypoints: &Vec<u8>) -> Self {
        // Its always a square grid, but nice to be explicit.
        let width = waypoints.len();
        let height = waypoints.len();

        let grid_area = width * height;

        // Create the empty grid of distances.
        let mut grid = Vec::<usize>::new();
        grid.resize(grid_area, 0);

        let mut start_col_index = 1;
        let mut col_index = start_col_index;

        for row_index in 0..width {
            for i in 0..width {
                // Assuming that we start in the column 1 of the first row, and
                // start in the next column on every row iteration the distance
                // is always the current value of i + 1.
                //
                // Example
                // =======
                //
                // Waypoints: royg
                // Grid:
                //
                //     r o y g
                //    --------
                // r | 4 1 2 3
                // o | 3 4 1 2
                // y | 2 3 4 1
                // g | 1 2 3 4

                let dist = i + 1;
                let cell_index = (width * row_index) + (col_index % width);
                let cell = grid.get_mut(cell_index).unwrap();
                *cell = dist;
                col_index = (col_index + 1) % width;
            }

            // Moving onto the next row, move diagonally through the columns.
            start_col_index = (start_col_index + 1) % width;
            col_index = start_col_index;
        }

        GuideBook { grid, waypoints: waypoints.clone() }
    }

    /// Calculate the distance between the current waypoint (from) and the next
    /// one (to).
    fn distance(&self, from: &u8, to: &u8) -> usize {
        let stride = self.waypoints.len();

        let mut row_index = Option::<usize>::None;
        let mut col_index = Option::<usize>::None;

        for (index, ch) in self.waypoints.iter().enumerate() {
            if row_index.is_none() && ch == from {
                row_index = Some(index);
            }
            if col_index.is_none() && ch == to {
                col_index = Some(index);
            }
            if row_index.is_some() && col_index.is_some() {
                break;
            }
        }

        self.grid.get((row_index.unwrap() * stride) + col_index.unwrap()).unwrap().clone()
    }

    /// In the remaining route, travel to the station that is furthest from the
    /// current one.
    fn get_furthest_point(&self, from: &u8, remaining_route: &[u8]) -> (usize, usize) {
        // Search the remaining route, for the index of the highest cost waypoint.
        let mut current_highest_cost = (0, 0);
        for (index, ch) in remaining_route.iter().enumerate() {
            let cost = self.distance(from, ch);
            // If this is the highest possible cost (looping all the way back to
            // from), the search is over.
            if cost > current_highest_cost.1 {
                current_highest_cost = (index, cost);
                if cost == self.waypoints.len() {
                    break;
                }
            }
        }

        current_highest_cost
    }
}

impl fmt::Display for GuideBook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WAYPOINTS: ")?;
        for ch in &self.waypoints {
            write!(f, "{}, ", char::from(*ch))?;
        }
        write!(f, "\n\nGRID:    ")?;

        let stride = self.waypoints.len();

        for ch in &self.waypoints {
            write!(f, " {}", char::from(*ch))?;
        }
        write!(f, "\n          {}\n", "-".repeat((self.waypoints.len() * 2) - 1))?;
        for (row_index, ch) in self.waypoints.iter().enumerate() {
            write!(f, "      {} |", char::from(*ch))?;
            for col_index in 0..self.waypoints.len() {
                write!(f, " {}", self.grid.get((stride * row_index) + col_index).unwrap())?;
            }
            write!(f, "\n")?;
        }

        std::fmt::Result::Ok(())
    }
}

fn main() {
    // Defined in the task. Change if the pattern changes.
    let waypoints : Vec<u8> = "roygbv".as_bytes().to_vec();
    let starting_point = 'r' as u8;

    let travel_plan = read_travel_plan("input.txt");
    let guide_book = GuideBook::new(&waypoints);
    let mut current_stop = starting_point.clone();

    println!("{}", guide_book);

    // Part 1: Calculate the distance travelled.

    let mut total_distance_travelled = 0;
    for next_stop in &travel_plan {
        total_distance_travelled += guide_book.distance(&current_stop, next_stop);
        current_stop = *next_stop;
    }

    println!("Total distance travelled: {}", total_distance_travelled);

    // Part 2: Find the longest possible route.

    // The pessimized route starts as the original route, but every stop, we
    // will look ahead to find the furthest possible stop on the route, and swap
    // that waypoint with the current next waypoint, so that by the end of the
    // iteration over the travel plan, the route has been completely pessimized.
    total_distance_travelled = 0;
    current_stop = starting_point.clone();
    let mut pessimized_route = travel_plan.clone();
    for i in 0..pessimized_route.len() {
        let (swap_index, next_stop_cost) = guide_book.get_furthest_point(&current_stop, &pessimized_route[i..]);
        // Add the cost, swap the items in the vec, and move on.
        total_distance_travelled += next_stop_cost;
        pessimized_route.swap(i, swap_index + i);
        current_stop = pessimized_route[i];
    }

    if pessimized_route.len() < 20 {
        print!("Final pessimized route: ");
        for ch in &pessimized_route {
            print!("{}, ", char::from(*ch));
        }
        println!();
    }

    println!("Longest distance travelled: {}", total_distance_travelled);

}
