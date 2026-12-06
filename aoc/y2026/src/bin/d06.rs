use y2026::multiplex_task;

fn main() {multiplex_task(read_the_fine_manuals, read_the_fine_manuals, "d06_1.txt", "d06_1.txt");}

#[derive(Default, Clone, Debug)]
struct Light {
    n_constraints: u32,
    constraints: [u32; 4],
    used: bool,
}

struct Lights {
    lights: Vec<Light>,
    indices: Vec<u32>,
}

impl Light {
    /// Adds a constraint, if not already contained
    fn add_constraint(&mut self, constraint: u32) {
        debug_assert!(self.n_constraints < 4);
        if self.has_constraint(constraint) { return; }
        self.constraints[self.n_constraints as usize] = constraint;
        self.n_constraints += 1;
    }

    fn has_constraint(&self, constraint: u32) -> bool {
        self.constraints.iter().any(|c| *c == constraint)
    }
}

impl Lights {
    fn new(capacity_guess: usize) -> Self {
        Lights {
            lights: Vec::with_capacity(capacity_guess),
            indices: vec![u32::MAX;capacity_guess],
        }
    }

    fn get(&mut self, id: u32) -> &mut Light {
        if id as usize >= self.indices.len() {
            self.indices.resize(id as usize + 1, u32::MAX);
        }
        let mut idx = self.indices[id as usize];
        if idx == u32::MAX { // Not existing - create new light
            idx = self.lights.len() as u32;
            self.lights.push(Light::default());
            self.indices[id as usize] = idx;
        }
        &mut self.lights[idx as usize]
    }

    fn borders(&self) -> [u32;4] {
        let border_ids: Vec<u32> = self.indices.iter().enumerate()
            .filter(|(_, idx)| **idx != u32::MAX && self.lights[**idx as usize].n_constraints == 2)
            .map(|(id, _)| id as u32).collect();
        *border_ids.as_array::<4>().unwrap()
    }

    fn len(&self) -> usize {
        self.lights.len()
    }
}

impl std::fmt::Debug for Lights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = writeln!(f, "Stored {} lights:", self.len());
        for (id, idx) in self.indices.iter().enumerate().filter(|(_, idx)| **idx != u32::MAX) {
           let light = &self.lights[*idx as usize];
           let _ = writeln!(f, "id {}: {} constraints ({:?})", id, light.n_constraints, light.constraints); 
        }
        Ok(())
    }
}

fn read_the_fine_manuals(input: &str) -> i64 {
    let mut lights = Lights::new(input.lines().count());
    for line in input.lines() {
        let mut split = line.trim().split('-');
        let id = split.next().unwrap().parse::<u32>().unwrap();
        for dep in split.next().unwrap().split(','){
            let constraint = dep.parse::<u32>().unwrap();
            lights.get(id).add_constraint(constraint);
            lights.get(constraint).add_constraint(id);

        }
    }
    let grid_size = f64::sqrt(lights.len() as f64) as usize;
    debug_assert!(grid_size * grid_size == lights.len(), "Error: not a perfect square grid!");
    debug_assert!(grid_size % 2 == 1, "Grid does not have a center!");
    let borders = lights.borders();
    let mut grid = vec![u32::MAX;lights.len()];
    for id in borders {
        if backtrack(id, 0, grid_size, &mut grid, &mut lights) {
            return grid[grid.len() / 2] as i64;
        }
    }

    panic!("Did not find any solution!")
        // Two constraints: corner - three constraints: border
}

fn backtrack(id: u32, idx: usize, size: usize, grid: &mut Vec<u32>, lights: &mut Lights) -> bool {
    // Test if upper & left entries exist and contain constraint
    if idx >= size && !lights.get(grid[idx - size]).has_constraint(id) { return false; } // Up
    if idx % size != 0 && !lights.get(grid[idx - 1]).has_constraint(id) { return false; } // Left
    let before = grid[idx];
    grid[idx] = id;
    lights.get(id).used = true;
    if idx == size * size - 1 { return true; } // termination condition

    let candidates = if idx % size == size - 1 {
        &lights.get(grid[idx + 1 - size]).clone()
    } else {
        &lights.get(id).clone()
    };
    // Try candidates
    for i in 0..candidates.n_constraints as usize {
        let possible_neighbor_id = candidates.constraints[i];
        let possible_neighbor = &lights.get(possible_neighbor_id);
        // Check candidate
        let new_idx = idx + 1;
        let is_border_h = new_idx / size == 0 || new_idx / size >= size;
        let is_border_v = new_idx % size == 0 || new_idx % size == size - 1;
        let is_border = is_border_h || is_border_v;
        let is_corner = is_border_h && is_border_v;
        if is_corner && possible_neighbor.n_constraints != 2 { continue; }
        if is_border && possible_neighbor.n_constraints == 4 { continue; }
        if possible_neighbor.used { continue; }
        if backtrack(possible_neighbor_id, new_idx, size, grid, lights) {
            return true;
        }
    }
    // Restore previous state
    grid[idx] = before;
    lights.get(id).used = false;
    false
}

// ------ Test Cases ------
#[cfg(test)]
mod test {
    use crate::read_the_fine_manuals;

    const SAMPLE_INPUT: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    #[test]
    fn test_grid() {
        assert_eq!(read_the_fine_manuals(SAMPLE_INPUT), 6);
    }
}
