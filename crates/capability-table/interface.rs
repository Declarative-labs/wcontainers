#![no_std]

use thiserror::Error;
use vstd::prelude::*;

verus! {

pub trait CapabilityTable<
    Identifier,
    Capability,
    Config: CapabilityConfig<Capability>,
    NewFailure,
    CreateFailure,
    DuplicateWithinFailure,
    DuplicateFromFailure,
> {
    spec fn state(&self) -> Map<Identifier, Capability>;

    /// What the table needs of its identifiers and capabilities to be made.
    spec fn type_requirements() -> bool;

    spec fn ensures_on_change(&self, after: &Self) -> bool;

    fn new() -> (made: Result<Self, NewFailure>) where Self: Sized
        requires
            Self::type_requirements(),
        ensures
            made matches Ok(table) ==> table.state() == Map::<Identifier, Capability>::empty(),
    ;

    fn create(&mut self, identifier: Identifier, config: Config) -> (created: Result<
        (),
        CreateError<CreateFailure>,
    >)
        ensures
            old(self).ensures_on_change(final(self)),
            match created {
                Ok(_) => !old(self).state().contains_key(identifier)
                    && final(self).state().contains_key(identifier) && final(self).state().remove(
                    identifier,
                ) == old(self).state() && config.describes(final(self).state().index(identifier)),
                Err(CreateError::IdentifierTaken) => old(self).state().contains_key(identifier)
                    && final(self).state() == old(self).state(),
                Err(CreateError::Failed(_)) => !old(self).state().contains_key(identifier)
                    && final(self).state() == old(self).state(),
            },
    ;

    fn get(&self, identifier: &Identifier) -> (capability: Option<&Capability>)
        ensures
            match capability {
                Some(capability) => self.state().contains_key(*identifier) && *capability
                    == self.state().index(*identifier),
                None => !self.state().contains_key(*identifier),
            },
    ;

    fn drop(&mut self, identifier: &Identifier)
        ensures
            old(self).ensures_on_change(final(self)),
            final(self).state() == old(self).state().remove(*identifier),
    ;

    fn duplicate_within(
        &mut self,
        identifier: &Identifier,
        new_identifier: Identifier,
    ) -> (duplicated: Result<(), DuplicateWithinError<DuplicateWithinFailure>>)
        ensures
            old(self).ensures_on_change(final(self)),
            match duplicated {
                Ok(_) => old(self).state().contains_key(*identifier) && !old(
                    self,
                ).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state().insert(new_identifier, old(self).state().index(*identifier)),
                Err(DuplicateWithinError::NothingHeld) => !old(self).state().contains_key(
                    *identifier,
                ) && final(self).state() == old(self).state(),
                Err(DuplicateWithinError::IdentifierTaken) => old(self).state().contains_key(
                    *identifier,
                ) && old(self).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state(),
                Err(DuplicateWithinError::Failed(_)) => old(self).state().contains_key(*identifier)
                    && !old(self).state().contains_key(new_identifier) && final(self).state()
                    == old(self).state(),
            },
    ;

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &Identifier,
        new_identifier: Identifier,
    ) -> (duplicated: Result<(), DuplicateFromError<DuplicateFromFailure>>)
        ensures
            old(self).ensures_on_change(final(self)),
            old(other).ensures_on_change(final(other)),
            final(other).state() == old(other).state(),
            match duplicated {
                Ok(_) => old(other).state().contains_key(*identifier) && !old(
                    self,
                ).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state().insert(new_identifier, old(other).state().index(*identifier)),
                Err(DuplicateFromError::NothingHeld) => !old(other).state().contains_key(
                    *identifier,
                ) && final(self).state() == old(self).state(),
                Err(DuplicateFromError::IdentifierTaken) => old(other).state().contains_key(
                    *identifier,
                ) && old(self).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state(),
                Err(DuplicateFromError::Failed(_)) => old(other).state().contains_key(*identifier)
                    && !old(self).state().contains_key(new_identifier) && final(self).state()
                    == old(self).state(),
            },
    ;
}

pub trait CapabilityConfig<Capability> {
    /// Whether a capability is what this config asks for.
    spec fn describes(self, capability: Capability) -> bool;
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum CreateError<Error> {
    #[error("the identifier already holds a capability")]
    IdentifierTaken,
    #[error(transparent)]
    Failed(Error),
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum DuplicateWithinError<Error> {
    #[error("no capability is held under the identifier")]
    NothingHeld,
    #[error("the new identifier already holds a capability")]
    IdentifierTaken,
    #[error(transparent)]
    Failed(Error),
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum DuplicateFromError<Error> {
    #[error("no capability is held under the identifier")]
    NothingHeld,
    #[error("the new identifier already holds a capability")]
    IdentifierTaken,
    #[error(transparent)]
    Failed(Error),
}

} // verus!
