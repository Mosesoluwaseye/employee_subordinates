pub fn count_subordinates_dfs(n: usize, bosses: &[usize]) -> Vec<usize> {
    let mut children = vec![Vec::new(); n + 1];

    for (i, &boss) in bosses.iter().enumerate() {
        let employee = i + 2;
        children[boss].push(employee);
    }

    let mut subordinates = vec![0usize; n + 1];

    fn dfs(
        node: usize,
        children: &[Vec<usize>],
        subordinates: &mut [usize],
    ) -> usize {
        let mut count = 0;

        for &child in &children[node] {
            count += 1 + dfs(child, children, subordinates);
        }

        subordinates[node] = count;
        count
    }

    dfs(1, &children, &mut subordinates);

    subordinates[1..].to_vec()
}

pub fn count_subordinates_naive(n: usize, bosses: &[usize]) -> Vec<usize> {
    let mut result = vec![0usize; n];

    for employee in 1..=n {
        let mut count = 0;

        for other in 1..=n {
            if employee == other {
                continue;
            }

            let mut current = other;

            while current > 1 {
                let boss = bosses[current - 2];

                if boss == employee {
                    count += 1;
                    break;
                }

                current = boss;
            }
        }

        result[employee - 1] = count;
    }

    result
}