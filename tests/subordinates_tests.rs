use employee_subordinates::{
    count_subordinates_dfs,
    count_subordinates_naive,
};

#[test]
fn test_example_case() {
    let bosses = vec![1, 1, 2, 3];

    assert_eq!(
        count_subordinates_dfs(5, &bosses),
        vec![4, 1, 1, 0, 0]
    );
}

#[test]
fn compare_algorithms_small_tree() {
    let bosses = vec![1, 1, 2, 2, 3];

    assert_eq!(
        count_subordinates_dfs(6, &bosses),
        count_subordinates_naive(6, &bosses)
    );
}

#[test]
fn single_employee() {
    let bosses = vec![];

    assert_eq!(
        count_subordinates_dfs(1, &bosses),
        vec![0]
    );
}

#[test]
fn chain_structure() {
    let bosses = vec![1, 2, 3, 4];

    assert_eq!(
        count_subordinates_dfs(5, &bosses),
        vec![4, 3, 2, 1, 0]
    );
}