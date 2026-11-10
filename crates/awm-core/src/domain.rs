//! Closed sets of values stored as text. The database has matching CHECK constraints.

macro_rules! text_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn parse(s: &str) -> Option<Self> {
                match s { $($text => Some($name::$variant),)+ _ => None }
            }
        }
    };
}

text_enum!(ProjectStatus { Active => "active", Paused => "paused", Completed => "completed", Archived => "archived" });
text_enum!(Priority { Low => "low", Medium => "medium", High => "high", Urgent => "urgent" });
text_enum!(Phase {
    Planning => "planning", Research => "research", Architecture => "architecture", Development => "development",
    Testing => "testing", BugFixing => "bug_fixing", CodeReview => "code_review", Deployment => "deployment",
    Maintenance => "maintenance", Completed => "completed",
});
text_enum!(NoteKind { Note => "note", Decision => "decision", Blocker => "blocker", Handoff => "handoff", Quick => "quick" });

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_round_trips() {
        for p in Phase::ALL {
            assert_eq!(Phase::parse(p.as_str()), Some(*p));
        }
        assert_eq!(Phase::ALL.len(), 10);
        assert_eq!(
            ProjectStatus::parse("archived"),
            Some(ProjectStatus::Archived)
        );
        assert_eq!(Priority::parse("URGENT"), None, "case matters");
        assert_eq!(NoteKind::parse("memo"), None);
    }
}
