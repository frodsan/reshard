#[derive(Debug, PartialEq)]
pub struct Move {
    pub key: u64,
    pub from: u32,
    pub to: u32,
}

pub fn shard_for(key: u64, shard_count: u32) -> u32 {
    (key % shard_count as u64) as u32
}

pub fn build_plan(keys: &[u64], from: u32, to: u32) -> Vec<Move> {
    let mut moves = Vec::new();

    for &key in keys {
        let current_shard = shard_for(key, from);
        let next_shard = shard_for(key, to);

        if current_shard != next_shard {
            let new_move = Move {
                key,
                from: current_shard,
                to: next_shard,
            };

            moves.push(new_move);
        }
    }

    moves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shard_is_in_range() {
        for key in 0..100 {
            assert!(shard_for(key, 7) < 7);
        }
    }

    #[test]
    fn shard_is_stable() {
        assert_eq!(shard_for(42, 4), shard_for(42, 4));
    }

    #[test]
    fn same_count_moves_nothing() {
        let keys: Vec<u64> = (0..50).collect();
        assert!(build_plan(&keys, 4, 4).is_empty());
    }

    #[test]
    fn doubling_moves_the_expected_keys() {
        let keys = [1, 2, 3, 4, 5, 6];
        let plan = build_plan(&keys, 2, 4);
        assert_eq!(
            plan,
            vec![
                Move {
                    key: 2,
                    from: 0,
                    to: 2
                },
                Move {
                    key: 3,
                    from: 1,
                    to: 3
                },
                Move {
                    key: 6,
                    from: 0,
                    to: 2
                },
            ]
        );
    }
}
