//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Everything a check of the suites says of what it finds wrong, each said at one place of one check.
//!
//! A check taken out leaves what it said a variant never made, which does not compile; one that says it no longer where it must fails
//! the stand-in made for it (stand_ins_tests.rs), an implementation, a suite or a list wrong in that alone.

use std::fmt::{Display, Formatter};

macro_rules! said {
    ($(#[error($text:literal)] $name:ident,)*) => {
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
    #[error("is zero")]
    IsZero,
    #[error("is false")]
    IsFalse,
    #[error("is none")]
    IsNone,
    #[error("is an empty text")]
    IsAnEmptyText,
    #[error("is an empty list")]
    IsAnEmptyList,
    #[error("is a failure")]
    IsAFailure,
    #[error("is an object of another kind")]
    IsOfAnotherKind,
    #[error("is a field not shown")]
    FieldNotShown,
    #[error("is nothing, and not shown so")]
    NothingNotShown,
    #[error("is not shown whole")]
    AnswerNotShown,
    #[error("is not logged whole")]
    ArgumentNotShown,
    #[error("are not all that is logged")]
    ArgumentsNotEnded,
    #[error("is not logged after the arguments")]
    ReceiverNotShown,
    // A call, in all its rounds.
    #[error("is not compared in each round")]
    AnswerNotCompared,
    #[error("is not logged")]
    NotLogged,
    #[error("is not written with known bytes")]
    BytesNotWritten,
    #[error("is not logged by the number of bytes lent")]
    BytesOfAnotherLength,
    #[error("holds an object not asked which it is")]
    NotAsked,
    #[error("holds one object twice")]
    OneObjectAnswered,
    #[error("is the object of another part")]
    OneObjectPassed,
    #[error("is an object the drive does not hold")]
    NotHeld,
    #[error("hold one value in every round")]
    OneValue,
    #[error("is never false")]
    NeverFalse,
    #[error("holds fewer than two elements")]
    OneElement,
    #[error("are lists of one length")]
    OneLength,
    #[error("is never none")]
    NeverNone,
    #[error("is never none before an object")]
    NeverNoneBefore,
    // A drive of every method.
    #[error("is called, and is no method")]
    CallsNoMethod,
    #[error("is not compared")]
    NotCompared,
    #[error("is not called with each list none")]
    NotNulled,
    #[error("is never as long as a limit")]
    NeverLong,
    #[error("holds one object twice at a limit")]
    OneObjectAtALimit,
    #[error("is never made")]
    NeverMade,
    #[error("is made once")]
    MadeOnce,
    #[error("is made again only by its interface id, though a method creates one")]
    MadeById,
    // An answer otherwise than known values.
    #[error("is not compared in a drive")]
    LeftOutOfADrive,
    #[error("does not fail")]
    DoesNotFail,
    #[error("fails with another method's code")]
    FailsAsAnother,
    #[error("is not nothing")]
    IsSomething,
    #[error("does not end in none")]
    DoesNotEndInNone,
    // What a list names with its reason.
    #[error(", and nothing says why")]
    Unexplained,
    #[error(", as is said with a reason, and it is not so")]
    NotSo,
    // The methods and choices a hostile implementation lists.
    #[error("is not listed")]
    NotListed,
    #[error("is listed, and left out")]
    ListedAndLeftOut,
    #[error("is of no form known here")]
    OfNoForm,
    #[error("is a choice not listed")]
    ChoiceNotListed,
    #[error("is listed, and may not be")]
    ChoiceNotAllowed,
    #[error("is listed, and is no method")]
    ListedAsNoMethod,
    #[error("is said never to cross in one list alone")]
    NeverCrossesInOneList,
    #[error("are what an arm notes and what it matches")]
    NotedAsAnother,
    #[error("hold no arm")]
    NotesNoArm,
    // The limits a suite drives.
    #[error("are the counts at a limit, and not as many as its lists have on each kind")]
    CountsAtALimit,
    #[error("are the fields at a limit, and not those that point at a list")]
    FieldsAtALimit,
    #[error("is not how a refusal of its type is shown")]
    RefusedOtherwise,
    #[error("is not whether it is asked how many first")]
    AskedOtherwise,
    #[error("is at a limit, and is no method a call reaches")]
    LimitOfNoMethod,
    // What an implementation writes down of its arguments.
    #[error("is not written")]
    NotWritten,
    #[error("is not logged with the object it is called on")]
    ReceiverNotLogged,
    #[error("is what is logged for it")]
    LoggedOtherwise,
    #[error("is what a field of it is logged by")]
    LoggedByAnotherField,
    #[error("is what an address or a descriptor of it is logged by")]
    LoggedAtAnotherPlace,
    #[error("is not in the log of calls")]
    NotInTheLogOfCalls,
    #[error("is not used")]
    NotUsed,
    // How a suite shows an answer.
    #[error("is shown, and is no method's")]
    ShownOfNoMethod,
    #[error("is how its answer is shown")]
    ShownOtherwise,
    #[error("shows no answer")]
    ShowsNoAnswer,
    // What a hostile caller in C sweeps.
    #[error("are the limits drawn, not those its types have")]
    LimitsDrawnOtherwise,
    #[error("is passed an interface's id, or none, and its answer says otherwise")]
    IdOtherwise,
    #[error("has its outs compared, or not, and its answer says otherwise")]
    OutsOtherwise,
    // Two drives, line by line.
    #[error("are the numbers of lines through both glues and directly")]
    NotAsManyLines,
    #[error("is not what the call made directly gives")]
    Differs,
    #[error("is said to differ by design, and does not")]
    DoesNotDiffer,
    #[error("is received without the call said to be the calling glue's own")]
    ReceivedWithout,
    #[error("is not what the call made directly gives at a limit")]
    DiffersAtALimit,
    #[error("does not reach the implementation at a limit")]
    UnreachedAtALimit,
    #[error("is not driven one past a limit")]
    NotDrivenPast,
    #[error("reaches the implementation one past a limit")]
    ReceivedPast,
    #[error("is not how a glue refuses it one past a limit")]
    AnsweredPast,
    #[error("is not its one call in both of the implementation's logs")]
    LoggedAsAnother,
    // What C reads between the two glues.
    #[error("is no call C is asked for by its documented name")]
    NotReadByC,
    #[error("is not what C reads by its documented name")]
    NotWhatCReads,
    #[error("is read by C, and is no part of what is received")]
    ReadByCAlone,
    #[error("is no value C reads of those handed out, in their order")]
    NotHandedOut,
    #[error("is not the status that says what it answered")]
    StatusOtherwise,
    #[error("is not the byte written, as C reads it")]
    ByteOtherwise,
    #[error("is handed out, and is no part of what is answered")]
    HandedOutAlone,
    #[error("is of a call whose answer no line of the drive has")]
    AnswerNotNoted,
    #[error("is read by C of a method none here has")]
    OfNoMethod,
    #[error("is where C reads an object no other call names")]
    NoObjectNamed,
    #[error("is not how many references are held of it")]
    CountedOtherwise,
    #[error("is not the status that says whether an object is answered")]
    AnsweredByAnotherStatus,
    #[error("is called while each object is asked for its interfaces, and is not COM's")]
    NotOfCom,
    #[error("is answered by an object, and is of no kind made")]
    AnsweredOfNoKind,
    #[error("is answered by no object, and is of a kind made")]
    NeverAnswered,
    #[error("is refused by no object")]
    NeverRefused,
    #[error("is an object asked for no interface the headers do not declare")]
    NeverAskedForNone,
    #[error("are two objects at one address")]
    OneAddressForTwo,
    #[error("is a line of C's that is no note of a call")]
    NoNote,
    // What the headers say of the names the glues take.
    #[error("is a line of C's that says nothing of the headers")]
    NoFact,
    #[error("are what it is here and what the header has")]
    OtherThanTheHeader,
    #[error("is what the headers say nothing of")]
    NotInTheHeaders,
    #[error("is what the header says of a name, and nothing here is of it")]
    OfNothingHere,
    #[error("is declared by the headers, and left out here")]
    LeftOut,
    #[error("are the types it has here and in the header")]
    TypeOtherwise,
    #[error("are its fields in the order they stand here and in the header")]
    InAnotherOrder,
    #[error("are the addresses of the GPU's it has here and in the header")]
    AddressOtherwise,
    #[error("is not the integer the enumeration is of")]
    OfAnotherInteger,
    #[error("is a word C writes, and none reads")]
    WordNotRead,
    #[error("is a word read, and C writes it never")]
    WordNotWritten,
    // A drive as a whole.
    #[error("calls panicked")]
    Panicked,
    #[error("called no method")]
    CalledNothing,
    // A recorder's own answers.
    #[error("holds a zero")]
    HoldsAZero,
    #[error("is one number, and not the first known value")]
    NotTheFirstValue,
    #[error("is not the known bytes of the number drawn")]
    NotTheKnownBytes,
    #[error("answers no call")]
    AnswersNothing,
    #[error("is answered by no call")]
    Unreached,
    #[error("is not the text of the recorder's answer")]
    AnsweredOtherwise,
    #[error("is a call not logged as its own")]
    LoggedAsNoCall,
    #[error("is of a kind the suite makes none of, and is reached")]
    ReachedOfNoKind,
    #[error("is compared by no drive, and its answer is held by none")]
    NotHeldHere,
    #[error("is compared by a drive, and held as if by none")]
    HeldThoughCompared,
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
