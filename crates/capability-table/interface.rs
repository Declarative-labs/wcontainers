#![no_std]

use thiserror::Error;
use vstd::prelude::*;

verus! {

pub trait CapabilityTable<
    Identifier,
    Capability,
    CapabilityConfig: self::CapabilityConfig<Capability>,
    NewFailure,
    CreateFailure,
    DuplicateWithinFailure,
    DuplicateFromFailure,
> {
    /// The value a new table is made from.
    type Config;

    spec fn state(&self) -> Map<Identifier, Capability>;

    /// What the table needs of its identifiers and capabilities to be made.
    spec fn type_requirements() -> bool;

    /// What the table needs of a config to place a capability it describes.
    spec fn create_requirements(&self, identifier: Identifier, config: CapabilityConfig) -> bool;

    /// What the table needs of another table to copy a capability from it.
    spec fn duplicate_from_requirements(&self, other: &Self) -> bool;

    spec fn ensures_on_change(&self, after: &Self) -> bool;

    spec fn ensures_on_new(&self, config: &Self::Config) -> bool;

    spec fn ensures_on_duplicate(
        capability: Capability,
        kept: Capability,
        copy: Capability,
    ) -> bool;

    /// Whether this failure reports why a table could not be made.
    spec fn new_failure_is_applicable(failure: NewFailure) -> bool;

    /// Whether the table is in the state that this failure reports, for placing a capability the config describes under the identifier.
    spec fn create_failure_is_applicable(
        &self,
        identifier: Identifier,
        config: CapabilityConfig,
        failure: CreateFailure,
    ) -> bool;

    /// Whether the table is in the state that this failure reports, for placing the capability under the new identifier.
    spec fn duplicate_within_failure_is_applicable(
        &self,
        new_identifier: Identifier,
        capability: Capability,
        failure: DuplicateWithinFailure,
    ) -> bool;

    /// Whether the table is in the state that this failure reports, for placing a capability of the other table under the new identifier.
    spec fn duplicate_from_failure_is_applicable(
        &self,
        new_identifier: Identifier,
        capability: Capability,
        failure: DuplicateFromFailure,
    ) -> bool;

    fn new(config: &Self::Config) -> (made: Result<Self, NewFailure>) where Self: Sized
        requires
            Self::type_requirements(),
        ensures
            made matches Ok(table) ==> table.state() == Map::<Identifier, Capability>::empty()
                && table.ensures_on_new(config),
            made matches Err(failure) ==> Self::new_failure_is_applicable(failure),
        no_unwind
    ;

    fn create(&mut self, identifier: Identifier, config: CapabilityConfig) -> (created: Result<
        (),
        (CreateError<CreateFailure>, CapabilityConfig),
    >)
        requires
            old(self).create_requirements(identifier, config),
        ensures
            old(self).ensures_on_change(final(self)),
            created matches Err((_, returned)) ==> returned == config,
            match created {
                Ok(_) => final(self).state().contains_key(identifier) && final(self).state().remove(
                    identifier,
                ) == old(self).state() && config.describes(final(self).state().index(identifier)),
                Err((CreateError::IdentifierTaken, _)) => old(self).state().contains_key(identifier)
                    && final(self).state() == old(self).state(),
                Err((CreateError::Failed(failure), _)) => !old(self).state().contains_key(
                    identifier,
                ) && final(self).state() == old(self).state() && old(
                    self,
                ).create_failure_is_applicable(identifier, config, failure),
            },
        no_unwind
    ;

    fn get(&self, identifier: &Identifier) -> (capability: Option<&Capability>)
        ensures
            match capability {
                Some(capability) => self.state().contains_key(*identifier) && *capability
                    == self.state().index(*identifier),
                None => !self.state().contains_key(*identifier),
            },
        no_unwind
    ;

    fn drop(&mut self, identifier: &Identifier)
        ensures
            old(self).ensures_on_change(final(self)),
            final(self).state() == old(self).state().remove(*identifier),
        no_unwind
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
                ).state().insert(*identifier, final(self).state().index(*identifier)).insert(
                    new_identifier,
                    final(self).state().index(new_identifier),
                ) && Self::ensures_on_duplicate(
                    old(self).state().index(*identifier),
                    final(self).state().index(*identifier),
                    final(self).state().index(new_identifier),
                ),
                Err(DuplicateWithinError::NothingHeld) => !old(self).state().contains_key(
                    *identifier,
                ) && final(self).state() == old(self).state(),
                Err(DuplicateWithinError::IdentifierTaken) => old(self).state().contains_key(
                    *identifier,
                ) && old(self).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state(),
                Err(DuplicateWithinError::Failed(failure)) => old(self).state().contains_key(
                    *identifier,
                ) && !old(self).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state() && old(self).duplicate_within_failure_is_applicable(
                    new_identifier,
                    old(self).state().index(*identifier),
                    failure,
                ),
            },
        no_unwind
    ;

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &Identifier,
        new_identifier: Identifier,
    ) -> (duplicated: Result<(), DuplicateFromError<DuplicateFromFailure>>)
        requires
            old(self).duplicate_from_requirements(old(other)),
        ensures
            old(self).ensures_on_change(final(self)),
            old(other).ensures_on_change(final(other)),
            duplicated is Err ==> final(other).state() == old(other).state(),
            match duplicated {
                Ok(_) => old(other).state().contains_key(*identifier) && !old(
                    self,
                ).state().contains_key(new_identifier) && final(other).state() == old(
                    other,
                ).state().insert(*identifier, final(other).state().index(*identifier))
                    && final(self).state() == old(self).state().insert(
                    new_identifier,
                    final(self).state().index(new_identifier),
                ) && Self::ensures_on_duplicate(
                    old(other).state().index(*identifier),
                    final(other).state().index(*identifier),
                    final(self).state().index(new_identifier),
                ),
                Err(DuplicateFromError::NothingHeld) => !old(other).state().contains_key(
                    *identifier,
                ) && final(self).state() == old(self).state(),
                Err(DuplicateFromError::IdentifierTaken) => old(other).state().contains_key(
                    *identifier,
                ) && old(self).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state(),
                Err(DuplicateFromError::Failed(failure)) => old(other).state().contains_key(
                    *identifier,
                ) && !old(self).state().contains_key(new_identifier) && final(self).state() == old(
                    self,
                ).state() && old(self).duplicate_from_failure_is_applicable(
                    new_identifier,
                    old(other).state().index(*identifier),
                    failure,
                ),
            },
        no_unwind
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
