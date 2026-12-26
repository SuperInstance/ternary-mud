use crate::dungeon::Dungeon;
use crate::error::MudError;

/// Most rooms [`solve_dirichlet`] will take: the solver is dense.
const MAX_SOLVE_ROOMS: usize = 2048;

/// Solve the Dirichlet problem on the dungeon graph.
///
/// Given boundary rooms with fixed atmosphere values, compute the interior
/// atmosphere by solving the discrete Laplacian equation:
///   Δf(v) = 0 for interior vertices
///   f(v) = boundary_value for boundary vertices
///
/// The atmosphere at each interior room is the average of its neighbors.
/// This uses Gaussian elimination (no external deps).
///
/// Every connected group of rooms needs at least one boundary value.
pub fn solve_dirichlet(dungeon: &Dungeon, boundary: &[(usize, f64)]) -> Result<Vec<f64>, MudError> {
    let n = dungeon.rooms.len();
    if n > MAX_SOLVE_ROOMS {
        return Err(MudError::TooManyRooms(n));
    }
    let mut fixed: Vec<Option<f64>> = vec![None; n];
    for &(idx, val) in boundary {
        let slot = fixed.get_mut(idx).ok_or(MudError::NoSuchRoom(idx))?;
        if !val.is_finite() || slot.is_some_and(|old| old != val) {
            return Err(MudError::InvalidValue);
        }
        *slot = Some(val);
    }
    // A group of rooms with no fixed value has no unique answer.
    let components = dungeon.connected_components();
    for (room, component) in components.iter().enumerate() {
        if !(0..n).any(|i| components[i] == *component && fixed[i].is_some()) {
            return Err(MudError::NoBoundary(room));
        }
    }

    let mut values: Vec<f64> = fixed.iter().map(|v| v.unwrap_or(0.0)).collect();
    let interior: Vec<usize> = (0..n).filter(|&i| fixed[i].is_none()).collect();
    let m = interior.len();
    let mut var_index = vec![usize::MAX; n];
    for (vi, &room_idx) in interior.iter().enumerate() {
        var_index[room_idx] = vi;
    }

    let mut a = vec![vec![0.0; m]; m];
    let mut b = vec![0.0; m];
    for (vi, &room_idx) in interior.iter().enumerate() {
        let mut degree = 0.0;
        for j in 0..n {
            if dungeon.linked(room_idx, j) {
                degree += 1.0;
                match fixed[j] {
                    Some(v) => b[vi] += v,
                    None => a[vi][var_index[j]] = -1.0,
                }
            }
        }
        a[vi][vi] = degree;
    }

    let x = gaussian_elimination(&a, &b);
    for (vi, &room_idx) in interior.iter().enumerate() {
        values[room_idx] = x[vi];
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err(MudError::InvalidValue);
    }
    Ok(values)
}

/// Gaussian elimination with partial pivoting, from scratch.
/// Solves Ax = b where A is m x m.
pub(crate) fn gaussian_elimination(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let m = b.len();
    if m == 0 {
        return vec![];
    }

    // Augmented matrix
    let mut aug = vec![vec![0.0; m + 1]; m];
    for ((row, coefficients), &value) in aug.iter_mut().zip(a).zip(b) {
        row[..m].copy_from_slice(coefficients);
        row[m] = value;
    }

    // Forward elimination with partial pivoting
    for col in 0..m {
        // Find pivot
        let mut max_row = col;
        let mut max_val = aug[col][col].abs();
        for (row, cells) in aug.iter().enumerate().skip(col + 1) {
            if cells[col].abs() > max_val {
                max_val = cells[col].abs();
                max_row = row;
            }
        }

        // Swap rows
        if max_row != col {
            aug.swap(col, max_row);
        }

        let pivot = aug[col][col];
        if pivot.abs() < 1e-12 {
            continue;
        }

        // Eliminate below
        let (upper, lower) = aug.split_at_mut(col + 1);
        for row in lower {
            let factor = row[col] / pivot;
            for (cell, &above) in row.iter_mut().zip(&upper[col]).skip(col) {
                *cell -= factor * above;
            }
        }
    }

    // Back substitution
    let mut x = vec![0.0; m];
    for i in (0..m).rev() {
        let mut sum = aug[i][m];
        for j in (i + 1)..m {
            sum -= aug[i][j] * x[j];
        }
        if aug[i][i].abs() > 1e-12 {
            x[i] = sum / aug[i][i];
        }
    }

    x
}

/// Verify that the discrete Laplacian is zero at all interior points.
pub fn verify_laplacian(
    dungeon: &Dungeon,
    values: &[f64],
    boundary: &[(usize, bool)],
) -> Result<Vec<f64>, MudError> {
    let mut residuals = discrete_laplacian(dungeon, values)?;
    for &(idx, _) in boundary {
        *residuals.get_mut(idx).ok_or(MudError::NoSuchRoom(idx))? = 0.0;
    }
    Ok(residuals)
}

/// Compute the discrete Laplacian at each room.
pub fn discrete_laplacian(dungeon: &Dungeon, values: &[f64]) -> Result<Vec<f64>, MudError> {
    let n = dungeon.rooms.len();
    if values.len() != n {
        return Err(MudError::LengthMismatch {
            expected: n,
            got: values.len(),
        });
    }
    Ok((0..n)
        .map(|i| {
            (0..n)
                .filter(|&j| dungeon.linked(i, j))
                .map(|j| values[i] - values[j])
                .sum()
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::room::Room;
    use crate::ternary_lattice::Ternary;

    #[test]
    fn atmosphere_linear_interpolation() {
        // Linear dungeon: 0 - 1 - 2 - 3 - 4
        // Boundary: room 0 = 0.0, room 4 = 4.0
        // Interior should be 1.0, 2.0, 3.0
        let d = Dungeon::linear(5).unwrap();
        let values = solve_dirichlet(&d, &[(0, 0.0), (4, 4.0)]).unwrap();
        assert!((values[1] - 1.0).abs() < 1e-6);
        assert!((values[2] - 2.0).abs() < 1e-6);
        assert!((values[3] - 3.0).abs() < 1e-6);
    }

    #[test]
    fn atmosphere_satisfies_laplacian() {
        let d = Dungeon::linear(5).unwrap();
        let values = solve_dirichlet(&d, &[(0, 0.0), (4, 4.0)]).unwrap();
        let lap = discrete_laplacian(&d, &values).unwrap();
        // Laplacian should be ~0 at interior rooms (1, 2, 3)
        for (i, value) in lap.iter().enumerate().take(4).skip(1) {
            assert!(value.abs() < 1e-6, "Room {} laplacian = {}", i, value);
        }
    }

    #[test]
    fn atmosphere_single_boundary() {
        let mut d = Dungeon::new();
        d.add_room(Room::new("a"));
        d.add_room(Room::new("b"));
        d.connect_bidir(0, 1, Ternary::Threshold).unwrap();
        let values = solve_dirichlet(&d, &[(0, 5.0)]).unwrap();
        assert!((values[0] - 5.0).abs() < 1e-6);
        // Room 1 has no boundary, is average of neighbors = just room 0
        assert!((values[1] - 5.0).abs() < 1e-6);
    }

    #[test]
    fn atmosphere_ring_symmetric() {
        // Ring of 4 rooms, boundary at 0 and 2
        let d = Dungeon::ring(4).unwrap();
        let values = solve_dirichlet(&d, &[(0, 1.0), (2, -1.0)]).unwrap();
        // By symmetry: room 1 = 0.0, room 3 = 0.0
        assert!((values[1] - 0.0).abs() < 1e-6);
        assert!((values[3] - 0.0).abs() < 1e-6);
    }
}
