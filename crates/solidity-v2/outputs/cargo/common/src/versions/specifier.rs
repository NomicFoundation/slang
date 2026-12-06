use serde::{Deserialize, Serialize};

use crate::versions::LanguageVersion;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
#[serde(tag = "type")]
pub enum LanguageVersionSpecifier {
    From {
        from: LanguageVersion,
    },
    Till {
        till: LanguageVersion,
    },
    Range {
        from: LanguageVersion,
        till: LanguageVersion,
    },
    Never,
}

impl LanguageVersionSpecifier {
    #[inline]
    pub const fn from(from: LanguageVersion) -> Self {
        Self::From { from }
    }

    #[inline]
    pub const fn till(till: LanguageVersion) -> Self {
        Self::Till { till }
    }

    #[inline]
    pub const fn range(from: LanguageVersion, till: LanguageVersion) -> Self {
        Self::Range { from, till }
    }
}

impl LanguageVersionSpecifier {
    pub fn contains(&self, other: LanguageVersion) -> bool {
        match self {
            Self::From { from } => *from <= other,
            Self::Till { till } => other < *till,
            Self::Range { from, till } => *from <= other && other < *till,
            Self::Never => false,
        }
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let (Some((self_from, self_till)), Some((other_from, other_till))) =
            (self.bounds(), other.bounds())
        else {
            return None;
        };

        let from = self_from.max(other_from);
        let till = match (self_till, other_till) {
            (Some(self_till), Some(other_till)) => self_till.min(other_till),
            (Some(till), None) | (None, Some(till)) => till,
            (None, None) => {
                return Some(Self::From { from });
            }
        };

        if from < till {
            Some(Self::Range { from, till })
        } else {
            None
        }
    }

    fn bounds(&self) -> Option<(LanguageVersion, Option<LanguageVersion>)> {
        match self {
            Self::From { from } => Some((*from, None)),
            Self::Till { till } => Some((LanguageVersion::EARLIEST, Some(*till))),
            Self::Range { from, till } => Some((*from, Some(*till))),
            Self::Never => None,
        }
    }
}
