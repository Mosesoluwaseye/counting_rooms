use std::collections::VecDeque;

const DIRECTIONS: [(isize, isize); 4] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
];

pub fn count_rooms_dfs(grid: &[Vec<char>]) -> usize {
    let n = grid.len();
    let m = grid[0].len();

    let mut visited = vec![vec![false; m]; n];
    let mut rooms = 0;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == '.' && !visited[i][j] {
                rooms += 1;

                let mut stack = vec![(i, j)];
                visited[i][j] = true;

                while let Some((x, y)) = stack.pop() {
                    for (dx, dy) in DIRECTIONS {
                        let nx = x as isize + dx;
                        let ny = y as isize + dy;

                        if nx >= 0
                            && nx < n as isize
                            && ny >= 0
                            && ny < m as isize
                        {
                            let nx = nx as usize;
                            let ny = ny as usize;

                            if grid[nx][ny] == '.' && !visited[nx][ny] {
                                visited[nx][ny] = true;
                                stack.push((nx, ny));
                            }
                        }
                    }
                }
            }
        }
    }

    rooms
}

pub fn count_rooms_bfs(grid: &[Vec<char>]) -> usize {
    let n = grid.len();
    let m = grid[0].len();

    let mut visited = vec![vec![false; m]; n];
    let mut rooms = 0;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == '.' && !visited[i][j] {
                rooms += 1;

                let mut queue = VecDeque::new();
                queue.push_back((i, j));
                visited[i][j] = true;

                while let Some((x, y)) = queue.pop_front() {
                    for (dx, dy) in DIRECTIONS {
                        let nx = x as isize + dx;
                        let ny = y as isize + dy;

                        if nx >= 0
                            && nx < n as isize
                            && ny >= 0
                            && ny < m as isize
                        {
                            let nx = nx as usize;
                            let ny = ny as usize;

                            if grid[nx][ny] == '.' && !visited[nx][ny] {
                                visited[nx][ny] = true;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                }
            }
        }
    }

    rooms
}