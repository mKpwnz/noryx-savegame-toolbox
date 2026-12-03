//! Bounded progress events with an explicit plan available before work begins.
pub type Reporter<'a> = &'a dyn Fn(&str);

pub fn phase(reporter: Reporter<'_>, key: &str, detail: &str) {
    reporter(&format!("@step:{key}|{detail}"));
}

#[derive(Default)]
pub struct Checklist {
    pub steps: Vec<(&'static str, &'static str)>,
    pub current: usize,
    pub detail: String,
}

impl Checklist {
    pub fn new(steps: &[(&'static str, &'static str)]) -> Self {
        Self {
            steps: steps.iter().copied().take(12).collect(),
            current: 0,
            detail: String::new(),
        }
    }

    pub fn accept(&mut self, message: &str) {
        let detail = if let Some((key, detail)) = message
            .strip_prefix("@step:")
            .and_then(|value| value.split_once('|'))
        {
            if let Some(index) = self.steps.iter().position(|(id, _)| *id == key) {
                // Nested validations can repeat earlier phases; the outer plan must not go backwards.
                self.current = self.current.max(index);
            }
            detail
        } else {
            message
        };
        self.detail = detail.chars().take(280).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_plan_exists_before_events_and_nested_steps_cannot_rewind_it() {
        let mut plan = Checklist::new(&[
            ("read", "Read"),
            ("validate", "Validate"),
            ("write", "Write"),
        ]);
        assert_eq!(plan.steps.len(), 3);
        assert_eq!(plan.current, 0);
        plan.accept("@step:validate|Validating package 1 of 40");
        assert_eq!(plan.current, 1);
        plan.accept("@step:read|Nested source read");
        assert_eq!(plan.current, 1);
        plan.accept("@step:write|Writing variant");
        assert_eq!(plan.current, 2);
        assert_eq!(plan.detail, "Writing variant");
    }

    #[test]
    fn detail_is_bounded_and_unknown_events_do_not_finish_steps() {
        let mut plan = Checklist::new(&[("read", "Read"), ("save", "Save")]);
        plan.accept(&"x".repeat(4096));
        assert_eq!(plan.detail.len(), 280);
        plan.accept("@step:unknown|Extra native detail");
        assert_eq!(plan.current, 0);
    }
}
