//! Which rules the list has something to fix under.

use crate::common::Run;

pub trait Refused {
    /// The report lists something to fix under these rules and no other, in this order.
    fn refuses(&self, code: i32, rules: &[&str]);
}

impl Refused for Run {
    fn refuses(&self, code: i32, rules: &[&str]) {
        self.ended(code);
        let heads = self.out.lines().filter_map(|line| line.strip_prefix("✗ "));
        let heads: Vec<&str> = heads.map(|head| head.split("  ").next().unwrap()).collect();
        assert_eq!(heads, rules, "{}", self.out);
    }
}
