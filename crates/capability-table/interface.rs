#![no_std]

use core::task::{Context, Poll};
use thiserror::Error;
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::Loc;

verus! {

pub trait CapabilityTable<
    Identifier,
    Capability,
    CapabilityConfig: self::CapabilityConfig<Capability>,
    CreateFailure,
    DuplicateWithinFailure,
    DuplicateFromFailure,
> {
    spec fn state(&self) -> Map<Identifier, Capability>;

    /// The fractionally owned config of each capability whose config the table has.
    spec fn configs(&self) -> Map<Identifier, CapabilityConfigFraction<CapabilityConfig>>;

    /// The fraction of the config that its owners gave up by dropping it, which the table keeps so the fractions still add up to 1.
    spec fn unowned_fraction(&self, identity: CapabilityConfigLoc) -> real;

    /// What the table needs of a config under the identifier, when it places the config and after each change of it.
    spec fn create_requirements(&self, identifier: Identifier, config: CapabilityConfig) -> bool;

    /// What the table needs of a change to a config whose ownership is shared with other tables.
    spec fn shared_change_requirements(after: CapabilityConfig, before: CapabilityConfig) -> bool;

    /// What the table needs of another table to copy a capability from it.
    spec fn duplicate_from_requirements(&self, other: &Self) -> bool;

    spec fn ensures_on_change(&self, after: &Self) -> bool;

    spec fn ensures_on_duplicate(
        capability: Capability,
        kept: Capability,
        copy: Capability,
    ) -> bool;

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

    fn create(&mut self, identifier: Identifier, config: CapabilityConfig) -> (created: Result<
        (),
        (CreateError<CreateFailure>, CapabilityConfig),
    >)
        requires
            old(self).create_requirements(identifier, config),
        ensures
            old(self).ensures_on_change(final(self)),
            created matches Err((_, returned)) ==> returned == config,
            final(self).configs().remove(identifier) == old(self).configs().remove(identifier),
            created is Err ==> final(self).configs() == old(self).configs(),
            created is Ok && final(self).configs().contains_key(identifier) ==> {
                &&& final(self).configs().index(identifier).config == config
                &&& final(self).configs().index(identifier).fraction == 1real
            },
            forall|identity: CapabilityConfigLoc| #[trigger]
                final(self).unowned_fraction(identity) == old(self).unowned_fraction(identity),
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

    /// Drops the capability under the identifier, and returns its config if the table accounts for all of it.
    fn drop(&mut self, identifier: &Identifier) -> (config: Option<CapabilityConfig>)
        ensures
            old(self).ensures_on_change(final(self)),
            final(self).state() == old(self).state().remove(*identifier),
            final(self).configs() == old(self).configs().remove(*identifier),
            forall|identity: CapabilityConfigLoc| #[trigger]
                final(self).unowned_fraction(identity) >= old(self).unowned_fraction(identity),
            ({
                let own = old(self).configs().index(*identifier);
                let unowned_before = old(self).unowned_fraction(own.identity);
                let unowned_after = final(self).unowned_fraction(own.identity);
                match config {
                    Some(config) => {
                        &&& old(self).configs().contains_key(*identifier)
                        &&& config.describes(old(self).state().index(*identifier))
                        &&& old(self).create_requirements(*identifier, config)
                        &&& own.fraction == 1real ==> config == own.config
                        &&& own.fraction < 1real ==> unowned_after >= 1real
                    },
                    None => old(self).configs().contains_key(*identifier) ==> own.fraction
                        + unowned_before < 1real && unowned_after >= unowned_before + own.fraction,
                }
            }),
        no_unwind
    ;

    /// Does the work on the config of the capability under the identifier, or returns the work while another table is changing the config.
    fn change<Work: Change<Self, CapabilityConfig>>(
        &mut self,
        identifier: &Identifier,
        work: Work,
    ) -> (changed: Result<Work::Output, (AnotherTableChangesConfig, Work)>) where Self: Sized
        requires
            old(self).configs().contains_key(*identifier),
            forall|table: &Self, config: CapabilityConfig|
                table.state() == old(self).state() && old(self).ensures_on_change(table)
                    && config.describes(old(self).state().index(*identifier)) && old(
                    self,
                ).create_requirements(*identifier, config) && (old(self).configs().index(
                    *identifier,
                ).fraction == 1real ==> config == old(self).configs().index(*identifier).config)
                    ==> #[trigger] work.requires(table, config),
            forall|
                table: &Self,
                after: CapabilityConfig,
                before: CapabilityConfig,
                output: Work::Output,
            |
                table.state() == old(self).state() && old(self).ensures_on_change(table)
                    && before.describes(old(self).state().index(*identifier)) && old(
                    self,
                ).create_requirements(*identifier, before) && (old(self).configs().index(
                    *identifier,
                ).fraction == 1real ==> before == old(self).configs().index(*identifier).config)
                    && #[trigger] work.ensures(table, after, before, output) ==> after.describes(
                    old(self).state().index(*identifier),
                ) && old(self).create_requirements(*identifier, after) && (old(
                    self,
                ).configs().index(*identifier).fraction + old(self).unowned_fraction(
                    old(self).configs().index(*identifier).identity,
                ) < 1real ==> Self::shared_change_requirements(after, before)),
        ensures
            old(self).ensures_on_change(final(self)),
            final(self).state() == old(self).state(),
            forall|identity: CapabilityConfigLoc| #[trigger]
                final(self).unowned_fraction(identity) == old(self).unowned_fraction(identity),
            // VERUS: an output read out of `changed` is not matched with the work's own output, so the `exists` names the output and says `changed` holds it.
            changed is Ok ==> exists|
                table: &Self,
                after: CapabilityConfig,
                before: CapabilityConfig,
                output: Work::Output,
            |
                {
                    &&& changed == Ok::<Work::Output, (AnotherTableChangesConfig, Work)>(output)
                    &&& table.state() == old(self).state()
                    &&& old(self).ensures_on_change(table)
                    &&& before.describes(old(self).state().index(*identifier))
                    &&& old(self).create_requirements(*identifier, before)
                    &&& old(self).configs().index(*identifier).fraction == 1real ==> before == old(
                        self,
                    ).configs().index(*identifier).config
                    &&& Self::shared_change_requirements(
                        before,
                        old(self).configs().index(*identifier).config,
                    )
                    &&& #[trigger] work.ensures(table, after, before, output)
                    &&& final(self).configs() == old(self).configs().insert(
                        *identifier,
                        CapabilityConfigFraction {
                            config: after,
                            ..old(self).configs().index(*identifier)
                        },
                    )
                },
            changed matches Err((_, returned)) ==> {
                &&& returned == work
                &&& old(self).configs().index(*identifier).fraction + old(self).unowned_fraction(
                    old(self).configs().index(*identifier).identity,
                ) < 1real
                &&& final(self).configs() == old(self).configs()
            },
        no_unwind
    ;

    /// Hints whether a change of the config under the identifier may succeed now.
    // VERUS: vstd states nothing on when a waker is woken, so no clause says the context is woken when the other table's change ends.
    fn poll_changeable(&self, identifier: &Identifier, context: &mut Context<'_>) -> (changeable:
        Poll<()>)
        requires
            self.configs().contains_key(*identifier),
        ensures
            changeable is Pending ==> self.configs().index(*identifier).fraction
                + self.unowned_fraction(self.configs().index(*identifier).identity) < 1real,
        no_unwind
    ;

    /// Shows that the table's owned fraction of the config under the identifier, with the unowned fraction, is at most 1.
    proof fn lemma_config_fraction_is_bounded(&self, identifier: Identifier)
        requires
            self.configs().contains_key(identifier),
        ensures
            0real <= self.configs().index(identifier).fraction,
            0real <= self.unowned_fraction(self.configs().index(identifier).identity),
            self.configs().index(identifier).fraction + self.unowned_fraction(
                self.configs().index(identifier).identity,
            ) <= 1real,
    ;

    /// Takes over the unowned fraction that the other table keeps of the config under the identifier.
    proof fn account_for_unowned_fraction(
        tracked &mut self,
        tracked other: &mut Self,
        identifier: Identifier,
        tracked credit: OpenInvariantCredit,
    )
        requires
            old(self).configs().contains_key(identifier),
        ensures
            old(self).ensures_on_change(final(self)),
            old(other).ensures_on_change(final(other)),
            final(self).state() == old(self).state(),
            final(other).state() == old(other).state(),
            final(self).configs() == old(self).configs(),
            final(other).configs() == old(other).configs(),
            forall|identity: CapabilityConfigLoc|
                #![trigger final(self).unowned_fraction(identity)]
                #![trigger final(other).unowned_fraction(identity)]
                if identity == old(self).configs().index(identifier).identity {
                    final(self).unowned_fraction(identity) == old(self).unowned_fraction(identity)
                        + old(other).unowned_fraction(identity) && final(other).unowned_fraction(
                        identity,
                    ) == 0real
                } else {
                    final(self).unowned_fraction(identity) == old(self).unowned_fraction(identity)
                        && final(other).unowned_fraction(identity) == old(other).unowned_fraction(
                        identity,
                    )
                },
        opens_invariants any
    ;

    fn duplicate_within(
        &mut self,
        identifier: &Identifier,
        new_identifier: Identifier,
    ) -> (duplicated: Result<(), DuplicateWithinError<DuplicateWithinFailure>>)
        ensures
            old(self).ensures_on_change(final(self)),
            duplicated is Err ==> final(self).configs() == old(self).configs(),
            duplicated is Ok && old(self).configs().contains_key(*identifier)
                && !final(self).configs().contains_key(new_identifier)
                ==> final(self).configs().index(*identifier).fraction == old(self).configs().index(
                *identifier,
            ).fraction,
            duplicated is Ok ==> final(self).configs().remove(new_identifier) == if old(
                self,
            ).configs().contains_key(*identifier) {
                old(self).configs().remove(new_identifier).insert(
                    *identifier,
                    CapabilityConfigFraction {
                        fraction: final(self).configs().index(*identifier).fraction,
                        ..old(self).configs().index(*identifier)
                    },
                )
            } else {
                old(self).configs().remove(new_identifier)
            },
            forall|identity: CapabilityConfigLoc| #[trigger]
                final(self).unowned_fraction(identity) == old(self).unowned_fraction(identity),
            final(self).configs().contains_key(new_identifier) && !old(self).configs().contains_key(
                new_identifier,
            ) ==> {
                let kept = final(self).configs().index(*identifier);
                &&& old(self).configs().contains_key(*identifier)
                &&& 0real < kept.fraction < old(self).configs().index(*identifier).fraction
                &&& final(self).configs().index(new_identifier) == CapabilityConfigFraction {
                    fraction: old(self).configs().index(*identifier).fraction - kept.fraction,
                    ..old(self).configs().index(*identifier)
                }
            },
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
            duplicated is Err ==> final(other).configs() == old(other).configs(),
            duplicated is Ok ==> final(other).configs() == if old(other).configs().contains_key(
                *identifier,
            ) {
                old(other).configs().insert(
                    *identifier,
                    CapabilityConfigFraction {
                        fraction: final(other).configs().index(*identifier).fraction,
                        ..old(other).configs().index(*identifier)
                    },
                )
            } else {
                old(other).configs()
            },
            final(self).configs().remove(new_identifier) == old(self).configs().remove(
                new_identifier,
            ),
            duplicated is Err ==> final(self).configs() == old(self).configs(),
            duplicated is Ok && old(other).configs().contains_key(*identifier)
                && !final(self).configs().contains_key(new_identifier)
                ==> final(other).configs().index(*identifier).fraction == old(
                other,
            ).configs().index(*identifier).fraction,
            forall|identity: CapabilityConfigLoc|
                #![trigger final(self).unowned_fraction(identity)]
                #![trigger final(other).unowned_fraction(identity)]
                final(self).unowned_fraction(identity) == old(self).unowned_fraction(identity)
                    && final(other).unowned_fraction(identity) == old(other).unowned_fraction(
                    identity,
                ),
            final(self).configs().contains_key(new_identifier) && !old(self).configs().contains_key(
                new_identifier,
            ) ==> {
                let given = old(other).configs().index(*identifier);
                let kept = final(other).configs().index(*identifier);
                &&& old(other).configs().contains_key(*identifier)
                &&& 0real < kept.fraction < given.fraction
                &&& final(self).configs().index(new_identifier) == CapabilityConfigFraction {
                    fraction: given.fraction - kept.fraction,
                    ..given
                }
            },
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

pub ghost struct CapabilityConfigLoc(pub Loc);

/// A capability's config as one table fractionally owns it.
pub ghost struct CapabilityConfigFraction<Config> {
    pub config: Config,
    pub identity: CapabilityConfigLoc,
    pub fraction: real,
}

// VERUS: no clause on the drop that ends a returned mutable borrow, and no `no_unwind` on a closure, so the work is a value of a trait with one method.
/// Work that a table's `change` does on a config.
#[allow(
    reviewable::independent_trait,
    reason = "it is the work that `CapabilityTable::change` is given"
)]
pub trait Change<Table, CapabilityConfig>: Sized {
    type Output;

    /// What the work needs of the table and of the config to begin.
    spec fn requires(self, table: &Table, config: CapabilityConfig) -> bool;

    /// Whether the work may make this change to the config and return the output.
    #[verifier::prophetic]
    spec fn ensures(
        self,
        table: &Table,
        after: CapabilityConfig,
        before: CapabilityConfig,
        output: Self::Output,
    ) -> bool;

    fn change(self, table: &Table, config: &mut CapabilityConfig) -> (output: Self::Output)
        requires
            self.requires(table, *old(config)),
        ensures
            self.ensures(table, *final(config), *old(config), output),
        no_unwind
    ;
}

#[derive(Debug, Error)]
#[verifier::external_derive]
#[error("another table is changing the capability's config")]
pub struct AnotherTableChangesConfig;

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
