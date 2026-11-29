#[derive(Debug, PartialEq)]
pub struct Move {
    pub key: u64,
    pub from: u32,
    pub to: u32,
}

pub fn shard_for(mut key: u64, shard_count: u32) -> u32 {
    let mut b: i64 = -1;
    let mut j: i64 = 0;

    while j < i64::from(shard_count) {
        b = j;
        key = next_random(key);
        j = ((b + 1) as f64 / to_random_fraction(key)) as i64;
    }

    b as u32
}

const RANDOM_MULTIPLIER: u64 = 2_862_933_555_777_941_757;

fn next_random(seed: u64) -> u64 {
    seed.wrapping_mul(RANDOM_MULTIPLIER).wrapping_add(1)
}

const RANDOM_FRACTION_SCALE: f64 = (1u64 << 31) as f64;

fn to_random_fraction(seed: u64) -> f64 {
    ((seed >> 33) + 1) as f64 / RANDOM_FRACTION_SCALE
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

    fn keys(count: u64) -> Vec<u64> {
        (0..count).collect()
    }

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
        assert!(build_plan(&keys(50), 4, 4).is_empty());
    }

    #[test]
    fn one_shard_holds_every_key() {
        for key in 0..100 {
            assert_eq!(shard_for(key, 1), 0);
        }
    }

    #[test]
    fn keys_spread_evenly() {
        let mut counts = vec![0; 10];
        for key in keys(10_000) {
            counts[shard_for(key, 10) as usize] += 1;
        }
        for count in counts {
            assert!((900..=1100).contains(&count), "uneven shard: {count} keys");
        }
    }

    #[test]
    fn adding_a_shard_moves_few_keys() {
        let moved = build_plan(&keys(10_000), 10, 11).len();
        assert!(moved < 1_500, "{moved} of 10000 keys moved");
    }

    #[test]
    fn keys_only_move_to_new_shards() {
        for m in build_plan(&keys(10_000), 4, 6) {
            assert!(m.to >= 4, "key {} moved from {} to {}", m.key, m.from, m.to);
        }
    }

    #[test]
    fn known_values() {
        assert_eq!(shard_for(0, 10), 0);
        assert_eq!(shard_for(1, 10), 6);
        assert_eq!(shard_for(42, 10), 2);
        assert_eq!(shard_for(u64::MAX, 100), 92);
    }
}
