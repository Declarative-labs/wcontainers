//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Everything a check of the suites says of what it finds wrong, each said at one place of one check.
//!
//! A check taken out leaves what it said a variant never made, which does not compile; one that says it no longer where it must fails
//! the stand-in made for it (stand_ins.rs), an implementation, a suite or a list wrong in that alone.

use std::fmt::{Display, Formatter};

macro_rules! said {
    ($($name:ident: $text:literal,)*) => {
        /// What a check says of one thing it finds wrong.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(crate) enum Said {
            $($name,)*
        }

        impl Said {
            /// All of them, by name.
            #[cfg(test)]
            pub(crate) const EVERY: &[(&str, Said)] = &[$((stringify!($name), Said::$name),)*];

            fn text(self) -> &'static str {
                match self {
                    $(Said::$name => $text,)*
                }
            }
        }
    };
}

said! {
    // A value, as a line shows it.
    IsZero: "is zero",
    IsFalse: "is false",
    IsNone: "is none",
    IsAnEmptyText: "is an empty text",
    IsAnEmptyList: "is an empty list",
    IsAFailure: "is a failure",
    IsOfAnotherKind: "is an object of another kind",
    FieldNotShown: "is a field not shown",
    NothingNotShown: "is nothing, and not shown so",
    AnswerNotShown: "is not shown whole",
    ArgumentNotShown: "is not logged whole",
    ArgumentsNotEnded: "are not all that is logged",
    ReceiverNotShown: "is not logged after the arguments",
    // A call, in all its rounds.
    AnswerNotCompared: "is not compared in each round",
    NotLogged: "is not logged",
    BytesNotWritten: "is not written with known bytes",
    BytesOfAnotherLength: "is not logged by the number of bytes lent",
    NotAsked: "holds an object not asked which it is",
    OneObjectAnswered: "holds one object twice",
    OneObjectPassed: "is the object of another part",
    NotHeld: "is an object the drive does not hold",
    OneValue: "hold one value in every round",
    NeverFalse: "is never false",
    OneElement: "holds fewer than two elements",
    OneLength: "are lists of one length",
    NeverNone: "is never none",
    NeverNoneBefore: "is never none before an object",
    // A drive of every method.
    CallsNoMethod: "is called, and is no method",
    NotCompared: "is not compared",
    NotNulled: "is not called with each list none",
    NeverLong: "is never as long as a limit",
    OneObjectAtALimit: "holds one object twice at a limit",
    NeverMade: "is never made",
    MadeOnce: "is made once",
    MadeById: "is made again only by its interface id, though a method creates one",
    // An answer otherwise than known values.
    LeftOutOfADrive: "is not compared in a drive",
    DoesNotFail: "does not fail",
    FailsAsAnother: "fails with another method's code",
    IsSomething: "is not nothing",
    DoesNotEndInNone: "does not end in none",
    // What a list names with its reason.
    Unexplained: ", and nothing says why",
    NotSo: ", as is said with a reason, and it is not so",
    // The methods and choices a hostile implementation lists.
    NotListed: "is not listed",
    ListedAndLeftOut: "is listed, and left out",
    OfNoForm: "is of no form known here",
    ChoiceNotListed: "is a choice not listed",
    ChoiceNotAllowed: "is listed, and may not be",
    ListedAsNoMethod: "is listed, and is no method",
    NeverCrossesInOneList: "is said never to cross in one list alone",
    NotedAsAnother: "are what an arm notes and what it matches",
    NotesNoArm: "hold no arm",
    // The limits a suite drives.
    CountsAtALimit: "are the counts at a limit, and not as many as its lists have on each kind",
    FieldsAtALimit: "are the fields at a limit, and not those that point at a list",
    RefusedOtherwise: "is not how a refusal of its type is shown",
    AskedOtherwise: "is not whether it is asked how many first",
    LimitOfNoMethod: "is at a limit, and is no method a call reaches",
    // What an implementation writes down of its arguments.
    NotWritten: "is not written",
    ReceiverNotLogged: "is not logged with the object it is called on",
    LoggedOtherwise: "is what is logged for it",
    LoggedByAnotherField: "is what a field of it is logged by",
    LoggedAtAnotherPlace: "is what an address or a descriptor of it is logged by",
    NotInTheLogOfCalls: "is not in the log of calls",
    NotUsed: "is not used",
    // How a suite shows an answer.
    ShownOfNoMethod: "is shown, and is no method's",
    ShownOtherwise: "is how its answer is shown",
    ShowsNoAnswer: "shows no answer",
    // What a hostile caller in C sweeps.
    LimitsDrawnOtherwise: "are the limits drawn, not those its types have",
    IdOtherwise: "is passed an interface's id, or none, and its answer says otherwise",
    OutsOtherwise: "has its outs compared, or not, and its answer says otherwise",
    // Two drives, line by line.
    NotAsManyLines: "are the numbers of lines through both glues and directly",
    Differs: "is not what the call made directly gives",
    DoesNotDiffer: "is said to differ by design, and does not",
    ReceivedWithout: "is received without the call said to be the calling glue's own",
    DiffersAtALimit: "is not what the call made directly gives at a limit",
    UnreachedAtALimit: "does not reach the implementation at a limit",
    NotDrivenPast: "is not driven one past a limit",
    ReceivedPast: "reaches the implementation one past a limit",
    AnsweredPast: "is not how a glue refuses it one past a limit",
    LoggedAsAnother: "is not its one call in both of the implementation's logs",
    // What C reads between the two glues.
    NotReadByC: "is no call C is asked for by its documented name",
    NotWhatCReads: "is not what C reads by its documented name",
    ReadByCAlone: "is read by C, and is no part of what is received",
    NotHandedOut: "is no value C reads of those handed out, in their order",
    OneAddressForTwo: "are two objects at one address",
    LiesElsewhere: "is not where the header puts it in the table",
    InNoTable: "is an entry of the header's, and of no table here",
    // A drive as a whole.
    Panicked: "calls panicked",
    CalledNothing: "called no method",
    // A recorder's own answers.
    HoldsAZero: "holds a zero",
    NotTheFirstValue: "is one number, and not the first known value",
    NotTheKnownBytes: "is not the known bytes of the number drawn",
    AnswersNothing: "answers no call",
    Unreached: "is answered by no call",
    AnsweredOtherwise: "is not the text of the recorder's answer",
    LoggedAsNoCall: "is a call not logged as its own",
    ReachedOfNoKind: "is of a kind the suite makes none of, and is reached",
    NotHeldHere: "is compared by no drive, and its answer is held by none",
    HeldThoughCompared: "is compared by a drive, and held as if by none",
}

impl Said {
    /// Returns what is said of `part` of `place`; an empty text stands for all of it.
    pub(crate) fn of(self, place: impl Display, part: impl Display) -> Finding {
        Finding {
            place: place.to_string(),
            part: part.to_string(),
            said: self,
        }
    }

    /// Returns whether it is said of a part that holds nothing: a shortage only where it is so in every round of the call.
    pub(crate) fn is_of_nothing(self) -> bool {
        matches!(
            self,
            Said::IsZero | Said::IsFalse | Said::IsNone | Said::IsAnEmptyText | Said::IsAnEmptyList
        )
    }

    /// Returns whether it is said of an optional value that none is.
    pub(crate) fn is_none(self) -> bool {
        matches!(self, Said::IsNone)
    }

    /// Returns whether it is said of an answer that no text shows whole.
    pub(crate) fn is_of_an_unshown_answer(self) -> bool {
        matches!(
            self,
            Said::FieldNotShown | Said::NothingNotShown | Said::AnswerNotShown
        )
    }
}

impl Display for Said {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.text())
    }
}

/// One thing found wrong: what it is of, a method's place first, the part of that, and what is said of it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Finding {
    pub(crate) place: String,
    pub(crate) part: String,
    pub(crate) said: Said,
}

impl Finding {
    /// Returns the same, said of what happens `while` an implementation answers otherwise than known values.
    pub(crate) fn during(self, what: &str) -> Finding {
        Finding {
            place: format!("{what}: {}", self.place),
            ..self
        }
    }
}

impl Display for Finding {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        let named: Vec<&str> = [self.place.as_str(), &self.part]
            .into_iter()
            .filter(|named| !named.is_empty())
            .collect();
        write!(formatter, "{} {}", named.join(" "), self.said)
    }
}

/// Returns each finding as a test shows it.
pub(crate) fn told(found: impl IntoIterator<Item = Finding>) -> Vec<String> {
    found
        .into_iter()
        .map(|finding| finding.to_string())
        .collect()
}
