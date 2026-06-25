use counting_rooms::{count_rooms_bfs, count_rooms_dfs};

#[test]
fn test_example_case() {
    let grid = vec![
        "########".chars().collect(),
        "#..#...#".chars().collect(),
        "####.#.#".chars().collect(),
        "#..#...#".chars().collect(),
        "########".chars().collect(),
    ];

    assert_eq!(count_rooms_dfs(&grid), 3);
    assert_eq!(count_rooms_bfs(&grid), 3);
}

#[test]
fn test_single_room() {
    let grid = vec![
        "...".chars().collect(),
        "...".chars().collect(),
        "...".chars().collect(),
    ];

    assert_eq!(count_rooms_dfs(&grid), 1);
    assert_eq!(count_rooms_bfs(&grid), 1);
}

#[test]
fn test_all_walls() {
    let grid = vec![
        "###".chars().collect(),
        "###".chars().collect(),
        "###".chars().collect(),
    ];

    assert_eq!(count_rooms_dfs(&grid), 0);
    assert_eq!(count_rooms_bfs(&grid), 0);
}

#[test]
fn compare_algorithms() {
    let grid = vec![
        ".#..".chars().collect(),
        "..##".chars().collect(),
        "#...".chars().collect(),
        "..#.".chars().collect(),
    ];

    assert_eq!(
        count_rooms_dfs(&grid),
        count_rooms_bfs(&grid)
    );
}