#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum WeekDay {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl WeekDay {
    pub fn from_two_letter_code_opt(code: &str) -> Option<WeekDay> {
        match code {
            "MO" => Some(WeekDay::Monday),
            "TU" => Some(WeekDay::Tuesday),
            "WE" => Some(WeekDay::Wednesday),
            "TH" => Some(WeekDay::Thursday),
            "FR" => Some(WeekDay::Friday),
            "SA" => Some(WeekDay::Saturday),
            "SU" => Some(WeekDay::Sunday),
            _ => None
        }
    }
}