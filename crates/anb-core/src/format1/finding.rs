//! Check findings — the named outcomes of verification.
//!
//! A parse either accepts a file (possibly with warnings) or rejects it with
//! findings naming the line and reason; silent loss is not an outcome Check
//! permits. The codes are a closed, documented set; each layer adds the
//! codes it can detect.

/// The weight of a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The record is excluded from mutation and derived queries, listed as
    /// invalid, and its bytes are never rewritten while invalid.
    Error,
    /// The record stays fully usable; `check` reports it.
    Warning,
}

impl Severity {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// The stable kebab-case finding codes: the grammar layer's and the
/// record model's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FindingCode {
    NoEnvelope,
    UnclosedEnvelope,
    BadEnvelopeLine,
    DuplicateField,
    UnknownField,
    MissingField,
    BadValue,
    BadDate,
    BadId,
    IdFilenameMismatch,
    TypeDirMismatch,
    ArchivedLiveRecord,
    UnarchivedSettledRecord,
    OrphanField,
    DanglingRef,
    BlockCycle,
    OriginCycle,
    DuplicateId,
    BrokenSupersession,
    BrokenBinding,
    UnreadableReference,
    NotUtf8,
    Crlf,
    Bom,
    NoFinalNewline,
}

impl FindingCode {
    /// Every code, in the order the grammar and the record model raise
    /// them, for a surface that lists the vocabulary rather than one file's
    /// findings.
    pub const ALL: [FindingCode; 25] = [
        FindingCode::NoEnvelope,
        FindingCode::UnclosedEnvelope,
        FindingCode::BadEnvelopeLine,
        FindingCode::DuplicateField,
        FindingCode::UnknownField,
        FindingCode::MissingField,
        FindingCode::BadValue,
        FindingCode::BadDate,
        FindingCode::BadId,
        FindingCode::IdFilenameMismatch,
        FindingCode::TypeDirMismatch,
        FindingCode::ArchivedLiveRecord,
        FindingCode::UnarchivedSettledRecord,
        FindingCode::OrphanField,
        FindingCode::DanglingRef,
        FindingCode::BlockCycle,
        FindingCode::OriginCycle,
        FindingCode::DuplicateId,
        FindingCode::BrokenSupersession,
        FindingCode::BrokenBinding,
        FindingCode::UnreadableReference,
        FindingCode::NotUtf8,
        FindingCode::Crlf,
        FindingCode::Bom,
        FindingCode::NoFinalNewline,
    ];

    /// Where the line falls: a record whose finding closes it to the verbs
    /// that act on it is in error, while a record that stays usable as it
    /// is carries a warning, however untidy. An unfiled settled record
    /// loses nothing; a live one sitting in the archive is invisible to
    /// the queue and closed to every verb that would move it on until the
    /// one move that brings it back.
    #[must_use]
    pub fn severity(self) -> Severity {
        match self {
            FindingCode::NoEnvelope
            | FindingCode::UnclosedEnvelope
            | FindingCode::BadEnvelopeLine
            | FindingCode::DuplicateField
            | FindingCode::MissingField
            | FindingCode::BadValue
            | FindingCode::BadDate
            | FindingCode::BadId
            | FindingCode::IdFilenameMismatch
            | FindingCode::TypeDirMismatch
            | FindingCode::ArchivedLiveRecord
            | FindingCode::DanglingRef
            | FindingCode::BlockCycle
            | FindingCode::OriginCycle
            | FindingCode::DuplicateId
            | FindingCode::BrokenSupersession
            | FindingCode::BrokenBinding
            | FindingCode::NotUtf8 => Severity::Error,
            FindingCode::UnknownField
            | FindingCode::UnarchivedSettledRecord
            | FindingCode::OrphanField
            | FindingCode::UnreadableReference
            | FindingCode::Crlf
            | FindingCode::Bom
            | FindingCode::NoFinalNewline => Severity::Warning,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            FindingCode::NoEnvelope => "no-envelope",
            FindingCode::UnclosedEnvelope => "unclosed-envelope",
            FindingCode::BadEnvelopeLine => "bad-envelope-line",
            FindingCode::DuplicateField => "duplicate-field",
            FindingCode::UnknownField => "unknown-field",
            FindingCode::MissingField => "missing-field",
            FindingCode::BadValue => "bad-value",
            FindingCode::BadDate => "bad-date",
            FindingCode::BadId => "bad-id",
            FindingCode::IdFilenameMismatch => "id-filename-mismatch",
            FindingCode::TypeDirMismatch => "type-dir-mismatch",
            FindingCode::ArchivedLiveRecord => "archived-live-record",
            FindingCode::UnarchivedSettledRecord => "unarchived-settled-record",
            FindingCode::OrphanField => "orphan-field",
            FindingCode::DanglingRef => "dangling-ref",
            FindingCode::BlockCycle => "block-cycle",
            FindingCode::OriginCycle => "origin-cycle",
            FindingCode::DuplicateId => "duplicate-id",
            FindingCode::BrokenSupersession => "broken-supersession",
            FindingCode::BrokenBinding => "broken-binding",
            FindingCode::UnreadableReference => "unreadable-reference",
            FindingCode::NotUtf8 => "not-utf8",
            FindingCode::Crlf => "crlf",
            FindingCode::Bom => "bom",
            FindingCode::NoFinalNewline => "no-final-newline",
        }
    }
}

impl std::fmt::Display for FindingCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One verification outcome: the code, where it fired, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: FindingCode,
    /// 1-based line in the file; `None` for findings about the whole file.
    pub line: Option<usize>,
    pub message: String,
}

impl Finding {
    #[must_use]
    pub fn is_error(&self) -> bool {
        self.code.severity() == Severity::Error
    }

    #[must_use]
    pub fn at(line: usize, code: FindingCode, message: String) -> Self {
        Self::located(Some(line), code, message)
    }

    /// A finding about the file as a whole, with no line to point at.
    #[must_use]
    pub fn for_file(code: FindingCode, message: String) -> Self {
        Self::located(None, code, message)
    }

    /// A finding wherever its field sits — a known line, or none on a field
    /// spliced in by a mutation.
    ///
    /// The message quotes the value it condemns and a hand can write a
    /// field as long as it likes, so it is bounded here.
    #[must_use]
    pub fn located(line: Option<usize>, code: FindingCode, message: String) -> Self {
        Self {
            code,
            line,
            message: crate::format1::encode::bounded_text(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_listed_once() {
        // The match is exhaustive over the enum: a variant added without
        // its entry in ALL fails to compile here, beside the list it joins.
        for code in FindingCode::ALL {
            match code {
                FindingCode::NoEnvelope
                | FindingCode::UnclosedEnvelope
                | FindingCode::BadEnvelopeLine
                | FindingCode::DuplicateField
                | FindingCode::UnknownField
                | FindingCode::MissingField
                | FindingCode::BadValue
                | FindingCode::BadDate
                | FindingCode::BadId
                | FindingCode::IdFilenameMismatch
                | FindingCode::TypeDirMismatch
                | FindingCode::ArchivedLiveRecord
                | FindingCode::UnarchivedSettledRecord
                | FindingCode::OrphanField
                | FindingCode::DanglingRef
                | FindingCode::BlockCycle
                | FindingCode::OriginCycle
                | FindingCode::DuplicateId
                | FindingCode::BrokenSupersession
                | FindingCode::BrokenBinding
                | FindingCode::UnreadableReference
                | FindingCode::NotUtf8
                | FindingCode::Crlf
                | FindingCode::Bom
                | FindingCode::NoFinalNewline => {}
            }
        }
        let distinct: std::collections::HashSet<FindingCode> =
            FindingCode::ALL.into_iter().collect();
        assert_eq!(
            distinct.len(),
            FindingCode::ALL.len(),
            "a code is listed twice"
        );
    }
}
