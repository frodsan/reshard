#[derive(Debug, PartialEq)]
pub struct Config {
    pub from: u32,
    pub to: u32,
}

pub fn parse(text: &str) -> Result<Config, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_shard_counts() {
        assert_eq!(parse("from = 4\nto = 6\n"), Ok(Config { from: 4, to: 6 }));
    }

    #[test]
    fn rejects_broken_toml() {
        assert!(parse("from = ").is_err());
    }

    #[test]
    fn rejects_missing_field() {
        assert!(parse("from = 4\n").is_err());
    }

    #[test]
    fn rejects_negative_count() {
        assert!(parse("from = -1\nto = 6\n").is_err());
    }

    #[test]
    fn rejects_zero_from() {
        assert_eq!(
            parse("from = 0\nto = 6\n"),
            Err("shard count must be greater than 0".to_string())
        );
    }

    #[test]
    fn rejects_zero_to() {
        assert_eq!(
            parse("from = 4\nto = 0\n"),
            Err("shard count must be greater than 0".to_string())
        );
    }
}
