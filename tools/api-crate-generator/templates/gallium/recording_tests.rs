#[cfg(test)]
mod tests {
    use super::Log;

    #[test]
    fn each_answer_is_unlike_the_ones_before_it() {
        let log = Log::default();
        assert_eq!([log.number(), log.number(), log.number()], [1, 2, 3]);
        assert_eq!(log.bytes(), (1..=64).collect::<Vec<u8>>());
    }
}
