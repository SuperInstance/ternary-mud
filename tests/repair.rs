use ternary_mud::*;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 33) % n
    }
}

#[test]
fn laplacian_and_solver_agree_on_random_dungeons() {
    let mut r = Rng(4);
    for _ in 0..300 {
        let n = 2 + r.below(7) as usize;
        let mut d = Dungeon::linear(n).unwrap();
        for _ in 0..r.below(6) {
            let (a, b) = (r.below(n as u64) as usize, r.below(n as u64) as usize);
            if a != b {
                d.connect(a, b, Ternary::Portal).unwrap();
            }
        }
        let x: Vec<f64> = (0..n).map(|_| r.below(100) as f64).collect();
        let l = d.laplacian();
        let by_matrix: Vec<f64> = l
            .iter()
            .map(|row| row.iter().zip(&x).map(|(a, b)| a * b).sum())
            .collect();
        assert_eq!(discrete_laplacian(&d, &x).unwrap(), by_matrix);
        assert!(l.iter().all(|row| row.iter().sum::<f64>() == 0.0));

        // Plain relaxation gives the same atmosphere.
        let fixed = [(0, 1.0), (n - 1, 9.0)];
        let solved = solve_dirichlet(&d, &fixed).unwrap();
        let mut v = vec![0.0; n];
        (v[0], v[n - 1]) = (1.0, 9.0);
        for _ in 0..5000 {
            for i in 1..n - 1 {
                let near: Vec<f64> = (0..n).filter(|&j| l[i][j] < 0.0).map(|j| v[j]).collect();
                v[i] = near.iter().sum::<f64>() / near.len() as f64;
            }
        }
        for i in 0..n {
            assert!((v[i] - solved[i]).abs() < 1e-8, "{v:?} {solved:?}");
        }
    }
}

#[test]
fn walking_a_corridor_once_is_not_lost() {
    for n in 2..8 {
        let d = Dungeon::linear(n).unwrap();
        let r = LostnessReport::analyze(&d, &vec![1.0; n], n - 1, n - 1).unwrap();
        assert_eq!((r.component, r.score), (LostnessComponent::OnPath, 0.0));
    }
}

#[test]
fn bad_input_is_an_error() {
    let mut d = Dungeon::linear(3).unwrap();
    assert!(LostnessReport::analyze(&d, &[1.0], 0, 1).is_err());
    assert!(LostnessReport::analyze(&d, &[0.0; 3], 0, 1).is_err());
    assert!(LostnessReport::analyze(&d, &[-1.0, 1.0, 1.0], 0, 1).is_err());
    assert!(LostnessReport::analyze(&d, &[1.0; 3], 0, 9).is_err());
    assert!(hodge_decompose(&d, &[f64::NAN, 0.0, 0.0]).is_err());
    assert!(d.connect(0, 3, Ternary::Portal).is_err());
    assert!(d.shortest_path(0, 9).is_none());
    assert_eq!(solve_dirichlet(&d, &[]), Err(MudError::NoBoundary(0)));
    assert!(solve_dirichlet(&d, &[(7, 1.0)]).is_err());
    assert!(solve_dirichlet(&d, &[(0, 1.0), (0, 2.0)]).is_err());
    assert!(Dungeon::linear(usize::MAX).is_err());
    assert!(Dungeon::tree(usize::MAX).is_err());
    d.add_room(Room::new("island"));
    assert_eq!(
        solve_dirichlet(&d, &[(0, 1.0)]),
        Err(MudError::NoBoundary(3))
    );
    d.adjacency.truncate(1);
    assert!(d.genus() < 3);
}
