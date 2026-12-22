/// Sequential ids for the objects of one backup. Moodle remaps them on restore.
#[derive(Debug, Default)]
pub struct Ids(u32);

impl Ids {
    /// 1, 2, 3, ...
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_count_from_one_when_asked_repeatedly() {
        let mut ids = Ids::default();
        assert_eq!((ids.next(), ids.next(), ids.next()), (1, 2, 3));
    }
}
