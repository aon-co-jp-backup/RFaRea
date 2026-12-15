/// Typed input and injected service for an explicitly registered operation.
pub trait Input {
    fn validate(&self) -> Result<(), &'static str>;
}
pub struct Operation<S, I, O> {
    pub id: &'static str,
    pub service: S,
    pub resolve: fn(&S, I) -> O,
}
impl<S, I: Input, O> Operation<S, I, O> {
    pub fn execute(&self, id: &str, input: I) -> Result<O, &'static str> {
        if self.id.is_empty() || self.id != id {
            return Err("unknown operation");
        }
        input.validate()?;
        Ok((self.resolve)(&self.service, input))
    }
}
#[test]
fn validates_before_dispatch() {
    struct Month(u8);
    impl Input for Month {
        fn validate(&self) -> Result<(), &'static str> {
            (1..=12)
                .contains(&self.0)
                .then_some(())
                .ok_or("invalid month")
        }
    }
    let op = Operation {
        id: "month",
        service: 2027,
        resolve: |year, m: Month| (*year, m.0),
    };
    assert_eq!(op.execute("month", Month(12)), Ok((2027, 12)));
    assert_eq!(op.execute("month", Month(13)), Err("invalid month"));
    assert_eq!(op.execute("other", Month(12)), Err("unknown operation"));
}
