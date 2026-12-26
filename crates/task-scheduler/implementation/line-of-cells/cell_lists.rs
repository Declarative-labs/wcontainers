// Lists of cells that are linked through the cells: one line, and one list under each cell; a cell is in one of them at most.
use alloc::vec::Vec;
use vstd::prelude::*;
use wcontainers_standard_library_assumptions::{
    insert_within_capacity_vector, new_vector, try_reserve_vector,
};

verus! {

/// How many cells one step adds to the lists.
// https://doc.rust-lang.org/alloc/vec/struct.Vec.html#method.push
pub(crate) const ONE_CELL: usize = 1;

/// The first and the last cell of a list, where `last` means nothing while there is no first cell.
#[derive(Clone, Copy)]
struct ListEnds {
    first: Option<usize>,
    last: usize,
}

#[derive(Clone, Copy)]
struct CellLinks {
    /// The list under the cell.
    under: ListEnds,
    /// The cell after this one, unless it is the last one of its list.
    next: usize,
}

/// The list that one cell is in, and the index of the cell there.
pub(crate) ghost struct CellPlace {
    pub(crate) under: Option<int>,
    pub(crate) index: int,
}

/// The line of cells, and the list of cells under each cell.
pub(crate) struct CellLists {
    line: ListEnds,
    /// The links of each cell.
    cells: Vec<CellLinks>,
    line_cells: Ghost<Seq<int>>,
    cells_under: Ghost<Seq<Seq<int>>>,
    places: Ghost<Map<int, CellPlace>>,
}

impl CellLists {
    pub(crate) closed spec fn cell_count(self) -> int {
        self.cells@.len() as int
    }

    /// The cells of the line, or of the list under a cell.
    pub(crate) closed spec fn list(self, under: Option<int>) -> Seq<int> {
        match under {
            None => self.line_cells@,
            Some(cell) => self.cells_under@[cell],
        }
    }

    pub(crate) open spec fn is_list(self, under: Option<int>) -> bool {
        under matches Some(cell) ==> 0 <= cell < self.cell_count()
    }

    pub(crate) closed spec fn places(self) -> Map<int, CellPlace> {
        self.places@
    }

    pub(crate) open spec fn is_listed(self, cell: int) -> bool {
        self.places().contains_key(cell)
    }

    pub(crate) open spec fn place(self, cell: int) -> CellPlace {
        self.places().index(cell)
    }

    pub(crate) open spec fn is_in_line(self, cell: int) -> bool {
        self.is_listed(cell) && self.place(cell).under is None
    }

    /// The index right after the cell of the line, or that of the first cell.
    pub(crate) open spec fn index_after(self, previous: Option<usize>) -> int {
        match previous {
            Some(earlier) => self.place(earlier as int).index + 1,
            None => 0,
        }
    }

    /// Whether each cell of a list has its place there, and each cell with a place is there.
    pub(crate) open spec fn has_consistent_places(self) -> bool {
        &&& forall|under: Option<int>, index: int|
            self.is_list(under) && 0 <= index < self.list(under).len() ==> {
                let cell = #[trigger] self.list(under)[index];
                &&& 0 <= cell < self.cell_count()
                &&& self.is_listed(cell)
                &&& self.place(cell) == (CellPlace { under, index })
            }
        &&& forall|cell: int| #[trigger]
            self.is_listed(cell) ==> {
                let place = self.place(cell);
                &&& self.is_list(place.under)
                &&& 0 <= place.index < self.list(place.under).len()
                &&& self.list(place.under)[place.index] == cell
            }
    }

    spec fn ends(self, under: Option<int>) -> ListEnds {
        match under {
            None => self.line,
            Some(cell) => self.cells@[cell].under,
        }
    }

    /// The cell that the links of the cell say comes after it.
    spec fn next(self, cell: int) -> usize {
        self.cells@[cell].next
    }

    /// Whether the list is linked from its first cell to its last one.
    spec fn is_linked(self, under: Option<int>) -> bool {
        let cells = self.list(under);
        let ends = self.ends(under);
        &&& ends.first == if cells.len() > 0 {
            Some(cells[0] as usize)
        } else {
            None::<usize>
        }
        &&& cells.len() > 0 ==> ends.last == cells[cells.len() - 1]
        &&& forall|index: int|
            0 <= index < cells.len() - 1 ==> self.next(#[trigger] cells[index]) == cells[index + 1]
    }

    pub(crate) closed spec fn has_linked_lists(self) -> bool {
        &&& self.cells_under@.len() == self.cells@.len()
        &&& forall|under: Option<int>|
            #![trigger self.is_linked(under)]
            self.is_list(under) ==> self.is_linked(under)
    }

    pub(crate) open spec fn is_well_formed(self) -> bool {
        &&& self.has_consistent_places()
        &&& self.has_linked_lists()
        &&& 0 <= self.cell_count() <= usize::MAX
    }

    /// Whether only this list, and which cells are listed, may differ.
    pub(crate) open spec fn differs_in(self, before: Self, changed: Option<int>) -> bool {
        &&& self.cell_count() == before.cell_count()
        &&& forall|under: Option<int>|
            self.is_list(under) && under != changed ==> #[trigger] self.list(under) == before.list(
                under,
            )
    }

    /// Shows that each cell has its place once one more cell is in a list.
    proof fn lemma_places_after_insert(
        self,
        before: Self,
        changed: Option<int>,
        index: int,
        cell: int,
    )
        requires
            before.has_consistent_places(),
            before.is_list(changed),
            0 <= index <= before.list(changed).len(),
            0 <= cell < before.cell_count(),
            !before.is_listed(cell),
            self.differs_in(before, changed),
            self.list(changed) == before.list(changed).insert(index, cell),
            self.places() == places_after_insert(before.places(), changed, index, cell),
        ensures
            self.has_consistent_places(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let cells = before.list(changed);
        let longer = cells.insert(index, cell);
        assert forall|under: Option<int>, at: int|
            self.is_list(under) && 0 <= at < self.list(under).len() implies {
            let there = #[trigger] self.list(under)[at];
            &&& 0 <= there < self.cell_count()
            &&& self.is_listed(there)
            &&& self.place(there) == (CellPlace { under, index: at })
        } by {
            if under != changed {
                assert(self.list(under) == before.list(under));
                assert(before.is_listed(before.list(under)[at]));
            } else if at < index {
                assert(longer[at] == cells[at]);
                assert(before.is_listed(cells[at]));
            } else if at > index {
                assert(longer[at] == cells[at - 1]);
                assert(before.is_listed(cells[at - 1]));
            }
        }
        assert forall|there: int| #[trigger] self.is_listed(there) implies {
            let place = self.place(there);
            &&& self.is_list(place.under)
            &&& 0 <= place.index < self.list(place.under).len()
            &&& self.list(place.under)[place.index] == there
        } by {
            if there != cell {
                assert(before.is_listed(there));
                let was = before.place(there);
                assert(before.list(was.under)[was.index] == there);
                if was.under != changed {
                    assert(self.list(was.under) == before.list(was.under));
                }
            }
        }
    }

    /// Whether only the list changed, by one more cell at the index, and the links are the former ones but for those around that cell.
    spec fn is_after_insert(
        self,
        before: Self,
        changed: Option<int>,
        index: int,
        cell: int,
    ) -> bool {
        let cells = before.list(changed);
        &&& self.differs_in(before, changed)
        &&& self.cells_under@.len() == before.cells_under@.len()
        &&& self.cells@.len() == before.cells@.len()
        &&& self.list(changed) == cells.insert(index, cell)
        &&& forall|other: int| #[trigger]
            before.is_listed(other) && !(index > 0 && other == cells[index - 1]) ==> self.next(
                other,
            ) == before.next(other)
        &&& index > 0 ==> self.next(cells[index - 1]) == cell
        &&& index < cells.len() ==> self.next(cell) == cells[index]
        &&& self.ends(changed).first == if index == 0 {
            Some(cell as usize)
        } else {
            before.ends(changed).first
        }
        &&& self.ends(changed).last == if index == cells.len() {
            cell as usize
        } else {
            before.ends(changed).last
        }
        &&& forall|under: Option<int>|
            self.is_list(under) && under != changed ==> #[trigger] self.ends(under) == before.ends(
                under,
            )
    }

    /// Shows that the lists are linked once one more cell is in one of them.
    proof fn lemma_links_after_insert(
        self,
        before: Self,
        changed: Option<int>,
        index: int,
        cell: int,
    )
        requires
            before.is_well_formed(),
            before.is_list(changed),
            0 <= index <= before.list(changed).len(),
            0 <= cell < before.cell_count(),
            !before.is_listed(cell),
            self.is_after_insert(before, changed, index, cell),
        ensures
            self.has_linked_lists(),
    {
        assert forall|under: Option<int>| self.is_list(under) implies #[trigger] self.is_linked(
            under,
        ) by {
            if under == changed {
                self.lemma_changed_list_after_insert(before, changed, index, cell);
            } else {
                self.lemma_other_list_after_insert(before, changed, index, cell, under);
            }
        }
    }

    /// Shows that a list with one more cell is linked.
    #[verifier::spinoff_prover]
    proof fn lemma_changed_list_after_insert(
        self,
        before: Self,
        changed: Option<int>,
        index: int,
        cell: int,
    )
        requires
            before.is_well_formed(),
            before.is_list(changed),
            0 <= index <= before.list(changed).len(),
            0 <= cell < before.cell_count(),
            self.is_after_insert(before, changed, index, cell),
        ensures
            self.is_linked(changed),
    {
        let cells = before.list(changed);
        let longer = cells.insert(index, cell);
        assert(before.is_linked(changed));
        if index > 0 {
            assert(before.place(cells[index - 1]).index == index - 1);
        }
        assert forall|at: int| 0 <= at < longer.len() - 1 implies self.next(#[trigger] longer[at])
            == longer[at + 1] by {
            if at < index - 1 {
                assert(longer[at] == cells[at] && longer[at + 1] == cells[at + 1]);
                assert(before.is_listed(cells[at]));
                assert(before.place(cells[at]).index == at);
            } else if at > index {
                assert(longer[at] == cells[at - 1] && longer[at + 1] == cells[at]);
                assert(before.is_listed(cells[at - 1]));
                assert(before.place(cells[at - 1]).index == at - 1);
            } else if at == index - 1 {
                assert(longer[at] == cells[at] && longer[at + 1] == cell);
            } else {
                assert(longer[at] == cell && longer[at + 1] == cells[at]);
            }
        }
        assert(longer[0] == if index == 0 {
            cell
        } else {
            cells[0]
        });
        assert(longer[longer.len() - 1] == if index == cells.len() {
            cell
        } else {
            cells[cells.len() - 1]
        });
    }

    /// Shows that a list stays linked when another one gets one more cell.
    #[verifier::spinoff_prover]
    proof fn lemma_other_list_after_insert(
        self,
        before: Self,
        changed: Option<int>,
        index: int,
        cell: int,
        under: Option<int>,
    )
        requires
            before.is_well_formed(),
            before.is_list(changed),
            0 <= index <= before.list(changed).len(),
            self.is_after_insert(before, changed, index, cell),
            self.is_list(under),
            under != changed,
        ensures
            self.is_linked(under),
    {
        let cells = before.list(under);
        assert(before.is_list(under));
        assert(before.is_linked(under));
        assert(self.list(under) == cells);
        assert(self.ends(under) == before.ends(under));
        if index > 0 {
            assert(before.place(before.list(changed)[index - 1]).under == changed);
        }
        assert forall|at: int| 0 <= at < cells.len() - 1 implies self.next(#[trigger] cells[at])
            == cells[at + 1] by {
            assert(before.is_listed(cells[at]));
            assert(before.place(cells[at]).under == under);
        }
    }

    /// Shows that each cell has its place once a cell left its list.
    proof fn lemma_places_after_remove(self, before: Self, changed: Option<int>, index: int)
        requires
            before.has_consistent_places(),
            before.is_list(changed),
            0 <= index < before.list(changed).len(),
            self.differs_in(before, changed),
            self.list(changed) == before.list(changed).remove(index),
            self.places() == places_after_remove(
                before.places(),
                changed,
                index,
                before.list(changed)[index],
            ),
        ensures
            self.has_consistent_places(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let cells = before.list(changed);
        let cell = cells[index];
        let shorter = cells.remove(index);
        assert(before.place(cell) == (CellPlace { under: changed, index }));
        assert forall|under: Option<int>, at: int|
            self.is_list(under) && 0 <= at < self.list(under).len() implies {
            let there = #[trigger] self.list(under)[at];
            &&& 0 <= there < self.cell_count()
            &&& self.is_listed(there)
            &&& self.place(there) == (CellPlace { under, index: at })
        } by {
            if under != changed {
                assert(self.list(under) == before.list(under));
                assert(before.place(before.list(under)[at]) == (CellPlace { under, index: at }));
            } else if at < index {
                assert(shorter[at] == cells[at]);
                assert(before.place(cells[at]) == (CellPlace { under, index: at }));
            } else {
                assert(shorter[at] == cells[at + 1]);
                assert(before.place(cells[at + 1]) == (CellPlace { under, index: at + 1 }));
            }
        }
        assert forall|there: int| #[trigger] self.is_listed(there) implies {
            let place = self.place(there);
            &&& self.is_list(place.under)
            &&& 0 <= place.index < self.list(place.under).len()
            &&& self.list(place.under)[place.index] == there
        } by {
            assert(before.is_listed(there));
            let was = before.place(there);
            assert(before.list(was.under)[was.index] == there);
            if was.under != changed {
                assert(self.list(was.under) == before.list(was.under));
            } else {
                assert(was.index != index);
            }
        }
    }

    /// Whether only the list changed, by the cell at the index, and the links are the former ones but for those around that cell.
    spec fn is_after_remove(self, before: Self, changed: Option<int>, index: int) -> bool {
        let cells = before.list(changed);
        &&& self.differs_in(before, changed)
        &&& self.cells_under@.len() == before.cells_under@.len()
        &&& self.cells@.len() == before.cells@.len()
        &&& self.list(changed) == cells.remove(index)
        &&& forall|other: int| #[trigger]
            before.is_listed(other) && !(index > 0 && other == cells[index - 1]) ==> self.next(
                other,
            ) == before.next(other)
        &&& 0 < index < cells.len() - 1 ==> self.next(cells[index - 1]) == cells[index + 1]
        &&& self.ends(changed).first == if index > 0 {
            before.ends(changed).first
        } else if index < cells.len() - 1 {
            Some(cells[index + 1] as usize)
        } else {
            None
        }
        &&& self.ends(changed).last == if index == cells.len() - 1 && index > 0 {
            cells[index - 1] as usize
        } else {
            before.ends(changed).last
        }
        &&& forall|under: Option<int>|
            self.is_list(under) && under != changed ==> #[trigger] self.ends(under) == before.ends(
                under,
            )
    }

    /// Shows that the lists are linked once a cell left one of them.
    proof fn lemma_links_after_remove(self, before: Self, changed: Option<int>, index: int)
        requires
            before.is_well_formed(),
            before.is_list(changed),
            0 <= index < before.list(changed).len(),
            self.is_after_remove(before, changed, index),
        ensures
            self.has_linked_lists(),
    {
        assert forall|under: Option<int>| self.is_list(under) implies #[trigger] self.is_linked(
            under,
        ) by {
            if under == changed {
                self.lemma_changed_list_after_remove(before, changed, index);
            } else {
                self.lemma_other_list_after_remove(before, changed, index, under);
            }
        }
    }

    /// Shows that a list which a cell left is linked.
    #[verifier::spinoff_prover]
    proof fn lemma_changed_list_after_remove(self, before: Self, changed: Option<int>, index: int)
        requires
            before.is_well_formed(),
            before.is_list(changed),
            0 <= index < before.list(changed).len(),
            self.is_after_remove(before, changed, index),
        ensures
            self.is_linked(changed),
    {
        let cells = before.list(changed);
        let shorter = cells.remove(index);
        assert(before.is_linked(changed));
        if index > 0 {
            assert(before.place(cells[index - 1]).index == index - 1);
        }
        assert forall|at: int| 0 <= at < shorter.len() - 1 implies self.next(#[trigger] shorter[at])
            == shorter[at + 1] by {
            if at < index - 1 {
                assert(shorter[at] == cells[at] && shorter[at + 1] == cells[at + 1]);
                assert(before.is_listed(cells[at]));
                assert(before.place(cells[at]).index == at);
            } else if at >= index {
                assert(shorter[at] == cells[at + 1] && shorter[at + 1] == cells[at + 2]);
                assert(before.is_listed(cells[at + 1]));
                assert(before.place(cells[at + 1]).index == at + 1);
            } else {
                assert(shorter[at] == cells[at] && shorter[at + 1] == cells[at + 2]);
            }
        }
        if shorter.len() > 0 {
            assert(shorter[0] == if index == 0 {
                cells[1]
            } else {
                cells[0]
            });
            assert(shorter[shorter.len() - 1] == if index == cells.len() - 1 {
                cells[cells.len() - 2]
            } else {
                cells[cells.len() - 1]
            });
        }
    }

    /// Shows that a list stays linked when a cell leaves another one.
    #[verifier::spinoff_prover]
    proof fn lemma_other_list_after_remove(
        self,
        before: Self,
        changed: Option<int>,
        index: int,
        under: Option<int>,
    )
        requires
            before.is_well_formed(),
            before.is_list(changed),
            0 <= index < before.list(changed).len(),
            self.is_after_remove(before, changed, index),
            self.is_list(under),
            under != changed,
        ensures
            self.is_linked(under),
    {
        let cells = before.list(under);
        assert(before.is_list(under));
        assert(before.is_linked(under));
        assert(self.list(under) == cells);
        assert(self.ends(under) == before.ends(under));
        if index > 0 {
            assert(before.place(before.list(changed)[index - 1]).under == changed);
        }
        assert forall|at: int| 0 <= at < cells.len() - 1 implies self.next(#[trigger] cells[at])
            == cells[at + 1] by {
            assert(before.is_listed(cells[at]));
            assert(before.place(cells[at]).under == under);
        }
    }

    /// Shows that each cell has its place once the cells under one are at the end of the list under another one.
    proof fn lemma_places_after_move(self, before: Self, from: int, to: int)
        requires
            before.has_consistent_places(),
            0 <= from < before.cell_count(),
            0 <= to < before.cell_count(),
            from != to,
            self.is_after_move(before, from, to),
            self.places() == places_after_move(
                before.places(),
                from,
                to,
                before.list(Some(to)).len() as int,
            ),
        ensures
            self.has_consistent_places(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let there = before.list(Some(to));
        let moved = before.list(Some(from));
        let longer = there + moved;
        assert forall|under: Option<int>, at: int|
            self.is_list(under) && 0 <= at < self.list(under).len() implies {
            let cell = #[trigger] self.list(under)[at];
            &&& 0 <= cell < self.cell_count()
            &&& self.is_listed(cell)
            &&& self.place(cell) == (CellPlace { under, index: at })
        } by {
            if under == Some(to) {
                if at < there.len() {
                    assert(longer[at] == there[at]);
                    assert(before.place(there[at]) == (CellPlace { under, index: at }));
                } else {
                    let was = at - there.len();
                    assert(longer[at] == moved[was]);
                    assert(before.place(moved[was]) == (CellPlace {
                        under: Some(from),
                        index: was,
                    }));
                }
            } else {
                assert(under != Some(from));
                assert(self.list(under) == before.list(under));
                assert(before.place(before.list(under)[at]) == (CellPlace { under, index: at }));
            }
        }
        assert forall|cell: int| #[trigger] self.is_listed(cell) implies {
            let place = self.place(cell);
            &&& self.is_list(place.under)
            &&& 0 <= place.index < self.list(place.under).len()
            &&& self.list(place.under)[place.index] == cell
        } by {
            assert(before.is_listed(cell));
            let was = before.place(cell);
            assert(before.list(was.under)[was.index] == cell);
            if was.under != Some(from) && was.under != Some(to) {
                assert(self.list(was.under) == before.list(was.under));
            }
        }
    }

    /// Whether only the cells under `from` moved, to the end of the list under `to`.
    pub(crate) open spec fn is_after_move(self, before: Self, from: int, to: int) -> bool {
        &&& self.cell_count() == before.cell_count()
        &&& self.list(Some(from)) == Seq::<int>::empty()
        &&& self.list(Some(to)) == before.list(Some(to)) + before.list(Some(from))
        &&& forall|under: Option<int>|
            self.is_list(under) && under != Some(from) && under != Some(to)
                ==> #[trigger] self.list(under) == before.list(under)
    }

    /// Shows that the lists are linked once the cells under one cell are at the end of the list under another one.
    #[verifier::spinoff_prover]
    proof fn lemma_links_after_move(self, before: Self, from: int, to: int)
        requires
            before.is_well_formed(),
            0 <= from < before.cell_count(),
            0 <= to < before.cell_count(),
            from != to,
            before.list(Some(from)).len() > 0,
            self.is_after_move(before, from, to),
            self.cells_under@.len() == before.cells_under@.len(),
            self.cells@.len() == before.cells@.len(),
            ({
                let there = before.list(Some(to));
                let moved = before.list(Some(from));
                &&& forall|other: int| #[trigger]
                    before.is_listed(other) && !(there.len() > 0 && other == there[there.len() - 1])
                        ==> self.next(other) == before.next(other)
                &&& there.len() > 0 ==> self.next(there[there.len() - 1]) == moved[0]
                &&& self.ends(Some(to)).first == if there.len() > 0 {
                    before.ends(Some(to)).first
                } else {
                    before.ends(Some(from)).first
                }
                &&& self.ends(Some(to)).last == before.ends(Some(from)).last
                &&& self.ends(Some(from)).first is None
            }),
            forall|under: Option<int>|
                self.is_list(under) && under != Some(from) && under != Some(to)
                    ==> #[trigger] self.ends(under) == before.ends(under),
        ensures
            self.has_linked_lists(),
    {
        let there = before.list(Some(to));
        let moved = before.list(Some(from));
        let longer = there + moved;
        assert(before.is_linked(Some(from)));
        assert(before.is_linked(Some(to)));
        assert forall|under: Option<int>| self.is_list(under) implies #[trigger] self.is_linked(
            under,
        ) by {
            assert(before.is_list(under));
            assert(before.is_linked(under));
            assert(self.ends(under) == self.ends(under));
            let list = self.list(under);
            if there.len() > 0 {
                assert(before.place(there[there.len() - 1]) == (CellPlace {
                    under: Some(to),
                    index: there.len() - 1,
                }));
            }
            assert forall|at: int| 0 <= at < list.len() - 1 implies self.next(#[trigger] list[at])
                == list[at + 1] by {
                if under == Some(to) {
                    if at < there.len() - 1 {
                        assert(longer[at] == there[at] && longer[at + 1] == there[at + 1]);
                        assert(before.is_listed(there[at]));
                        assert(before.place(there[at]).index == at);
                    } else if at >= there.len() {
                        let was = at - there.len();
                        assert(longer[at] == moved[was] && longer[at + 1] == moved[was + 1]);
                        assert(before.is_listed(moved[was]));
                        assert(before.place(moved[was]).under == Some(from));
                    } else {
                        assert(longer[at] == there[at] && longer[at + 1] == moved[0]);
                    }
                } else {
                    assert(before.is_listed(before.list(under)[at]));
                    assert(before.place(before.list(under)[at]).under == under);
                }
            }
            if under == Some(to) {
                assert(longer[longer.len() - 1] == moved[moved.len() - 1]);
                assert(longer[0] == if there.len() > 0 {
                    there[0]
                } else {
                    moved[0]
                });
            }
        }
    }

    /// Whether both have the same cells in the same lists.
    pub(crate) open spec fn has_same_lists(self, before: Self) -> bool {
        &&& self.cell_count() == before.cell_count()
        &&& self.places() == before.places()
        &&& forall|under: Option<int>|
            before.is_list(under) ==> #[trigger] self.list(under) == before.list(under)
    }

    /// Makes an empty line of no cells.
    pub(crate) fn new() -> (made: Self)
        ensures
            made.is_well_formed(),
            made.cell_count() == 0,
            made.list(None) == Seq::<int>::empty(),
            forall|cell: int| !#[trigger] made.is_listed(cell),
        no_unwind
    {
        let made = CellLists {
            line: ListEnds { first: None, last: usize::MIN },
            cells: new_vector(),
            line_cells: Ghost(Seq::empty()),
            cells_under: Ghost(Seq::empty()),
            places: Ghost(Map::empty()),
        };
        assert(made.has_linked_lists()) by {
            assert forall|under: Option<int>| made.is_list(under) implies #[trigger] made.is_linked(
                under,
            ) by {}
        }
        made
    }

    /// Adds a cell that is in no list and has an empty list under it, or returns false when no memory is left.
    pub(crate) fn add_cell(&mut self) -> (added: bool)
        requires
            old(self).is_well_formed(),
        ensures
            final(self).is_well_formed(),
            final(self).places() == old(self).places(),
            final(self).cell_count() == old(self).cell_count() + if added {
                1int
            } else {
                0int
            },
            forall|under: Option<int>|
                old(self).is_list(under) ==> #[trigger] final(self).list(under) == old(self).list(
                    under,
                ),
            added ==> final(self).list(Some(old(self).cell_count())) == Seq::<int>::empty(),
        no_unwind
    {
        let ghost before = *self;
        if try_reserve_vector(&mut self.cells, ONE_CELL).is_err() {
            proof {
                self.lemma_same_lists(before);
            }
            return false;
        }
        let length = self.cells.len();
        let links = CellLinks {
            under: ListEnds { first: None, last: usize::MIN },
            next: usize::MIN,
        };
        insert_within_capacity_vector(&mut self.cells, length, links);
        let longer = self.cells.len();
        self.cells_under = Ghost(before.cells_under@.push(Seq::empty()));
        proof {
            assert(self.cells@ =~= before.cells@.push(links));
            assert(self.has_consistent_places()) by {
                assert forall|under: Option<int>, index: int|
                    self.is_list(under) && 0 <= index < self.list(under).len() implies {
                    let cell = #[trigger] self.list(under)[index];
                    &&& 0 <= cell < self.cell_count()
                    &&& self.is_listed(cell)
                    &&& self.place(cell) == (CellPlace { under, index })
                } by {
                    assert(before.is_list(under));
                    assert(before.list(under) == self.list(under));
                    assert(before.is_listed(before.list(under)[index]));
                }
                assert forall|cell: int| #[trigger] self.is_listed(cell) implies {
                    let place = self.place(cell);
                    &&& self.is_list(place.under)
                    &&& 0 <= place.index < self.list(place.under).len()
                    &&& self.list(place.under)[place.index] == cell
                } by {
                    assert(before.is_listed(cell));
                }
            }
            assert forall|under: Option<int>| self.is_list(under) implies #[trigger] self.is_linked(
                under,
            ) by {
                if under != Some(length as int) {
                    assert(before.is_list(under));
                    assert(before.is_linked(under));
                    let list = before.list(under);
                    assert(self.list(under) == list);
                    assert forall|index: int| 0 <= index < list.len() - 1 implies self.next(
                        #[trigger] list[index],
                    ) == list[index + 1] by {
                        assert(before.is_listed(list[index]));
                    }
                }
            }
        }
        true
    }

    /// Shows that lists whose vectors only have more memory are the same lists.
    proof fn lemma_same_lists(self, before: Self)
        requires
            before.is_well_formed(),
            self.line == before.line,
            self.cells@ == before.cells@,
            self.line_cells == before.line_cells,
            self.cells_under == before.cells_under,
            self.places == before.places,
        ensures
            self.is_well_formed(),
            forall|under: Option<int>| #[trigger] self.list(under) == before.list(under),
    {
        assert(self.places() == before.places());
        assert forall|under: Option<int>| #[trigger] self.list(under) == before.list(under) by {}
        assert forall|under: Option<int>| self.is_list(under) implies #[trigger] self.is_linked(
            under,
        ) by {
            assert(before.is_list(under));
            assert(before.is_linked(under));
        }
        assert(self.has_consistent_places()) by {
            assert forall|under: Option<int>, index: int|
                self.is_list(under) && 0 <= index < self.list(under).len() implies {
                let cell = #[trigger] self.list(under)[index];
                &&& 0 <= cell < self.cell_count()
                &&& self.is_listed(cell)
                &&& self.place(cell) == (CellPlace { under, index })
            } by {
                assert(before.is_list(under));
                assert(before.is_listed(before.list(under)[index]));
            }
            assert forall|cell: int| #[trigger] self.is_listed(cell) implies {
                let place = self.place(cell);
                &&& self.is_list(place.under)
                &&& 0 <= place.index < self.list(place.under).len()
                &&& self.list(place.under)[place.index] == cell
            } by {
                assert(before.is_listed(cell));
            }
        }
    }

    /// Returns the first cell of the line, or of the list under a cell.
    pub(crate) fn first(&self, under: Option<usize>) -> (first: Option<usize>)
        requires
            self.is_well_formed(),
            self.is_list(as_cell(under)),
        ensures
            first == if self.list(as_cell(under)).len() > 0 {
                Some(self.list(as_cell(under))[0] as usize)
            } else {
                None::<usize>
            },
        no_unwind
    {
        assert(self.is_linked(as_cell(under)));
        match under {
            None => self.line.first,
            Some(cell) => self.cells[cell].under.first,
        }
    }

    /// Returns the cell after this one in its list.
    pub(crate) fn find_next_cell(&self, under: Option<usize>, cell: usize) -> (next: Option<usize>)
        requires
            self.is_well_formed(),
            self.is_listed(cell as int),
            self.place(cell as int).under == as_cell(under),
        ensures
            next == cell_at(self.list(as_cell(under)), self.place(cell as int).index + 1),
        no_unwind
    {
        let ghost index = self.place(cell as int).index;
        let ghost cells = self.list(as_cell(under));
        proof {
            assert(self.is_linked(as_cell(under)));
            if index != cells.len() - 1 {
                assert(self.place(cells[index]).index != self.place(cells[cells.len() - 1]).index);
                assert(self.place(cells[index + 1]).index == index + 1);
            }
        }
        let last = match under {
            None => self.line.last,
            Some(above) => self.cells[above].under.last,
        };
        if cell == last {
            None
        } else {
            Some(self.cells[cell].next)
        }
    }

    /// Adds a cell that is in no list at the end of the line, or of the list under a cell.
    pub(crate) fn push(&mut self, under: Option<usize>, cell: usize)
        requires
            old(self).is_well_formed(),
            old(self).is_list(as_cell(under)),
            cell < old(self).cell_count(),
            !old(self).is_listed(cell as int),
        ensures
            final(self).is_well_formed(),
            final(self).differs_in(*old(self), as_cell(under)),
            final(self).list(as_cell(under)) == old(self).list(as_cell(under)).push(cell as int),
            forall|other: int| #[trigger]
                final(self).is_listed(other) == (old(self).is_listed(other) || other == cell),
            forall|other: int| #[trigger]
                old(self).is_listed(other) ==> final(self).place(other) == old(self).place(other),
            final(self).place(cell as int) == (CellPlace {
                under: as_cell(under),
                index: old(self).list(as_cell(under)).len() as int,
            }),
        no_unwind
    {
        let ghost before = *self;
        let ghost changed = as_cell(under);
        let ghost cells = before.list(changed);
        proof {
            assert(before.is_linked(changed));
            if cells.len() > 0 {
                assert(before.is_listed(cells[cells.len() - 1]));
            }
        }
        let ends = match under {
            None => self.line,
            Some(above) => self.cells[above].under,
        };
        let first = match ends.first {
            None => Some(cell),
            Some(first) => {
                self.cells[ends.last].next = cell;
                Some(first)
            },
        };
        let ends = ListEnds { first, last: cell };
        match under {
            None => {
                self.line = ends;
                self.line_cells = Ghost(cells.push(cell as int));
            },
            Some(above) => {
                self.cells[above].under = ends;
                self.cells_under = Ghost(
                    before.cells_under@.update(above as int, cells.push(cell as int)),
                );
            },
        }
        self.places = Ghost(
            places_after_insert(before.places@, changed, cells.len() as int, cell as int),
        );
        proof {
            broadcast use vstd::set::group_set_lemmas;

            assert(cells.push(cell as int) =~= cells.insert(cells.len() as int, cell as int));
            self.lemma_places_after_insert(before, changed, cells.len() as int, cell as int);
            self.lemma_links_after_insert(before, changed, cells.len() as int, cell as int);
            assert forall|other: int| #[trigger] before.is_listed(other) implies self.place(other)
                == before.place(other) by {
                let was = before.place(other);
                assert(was.index < before.list(was.under).len());
            }
        }
    }

    /// Adds a cell that is in no list to the line, right after the previous cell.
    pub(crate) fn insert_in_line(&mut self, previous: Option<usize>, cell: usize)
        requires
            old(self).is_well_formed(),
            cell < old(self).cell_count(),
            !old(self).is_listed(cell as int),
            previous matches Some(earlier) ==> old(self).is_in_line(earlier as int),
        ensures
            final(self).is_well_formed(),
            final(self).differs_in(*old(self), None),
            final(self).list(None) == old(self).list(None).insert(
                old(self).index_after(previous),
                cell as int,
            ),
            forall|other: int| #[trigger]
                final(self).is_listed(other) == (old(self).is_listed(other) || other == cell),
            forall|other: int| #[trigger]
                old(self).is_listed(other) ==> final(self).place(other).under == old(self).place(
                    other,
                ).under,
            final(self).place(cell as int) == (CellPlace {
                under: None,
                index: old(self).index_after(previous),
            }),
        no_unwind
    {
        let ghost index = self.index_after(previous);
        let ghost before = *self;
        let ghost cells = before.list(None);
        proof {
            assert(before.is_linked(None));
            if index > 0 {
                assert(before.is_listed(cells[index - 1]));
                assert(before.place(cells[index - 1]).index == index - 1);
                assert(before.place(cells[cells.len() - 1]).index == cells.len() - 1);
            }
            if index < cells.len() {
                assert(before.is_listed(cells[index]));
            }
        }
        match previous {
            None => {
                match self.line.first {
                    None => {
                        self.line = ListEnds { first: Some(cell), last: cell };
                    },
                    Some(first) => {
                        self.cells[cell].next = first;
                        self.line.first = Some(cell);
                    },
                }
            },
            Some(earlier) => {
                if earlier == self.line.last {
                    self.line.last = cell;
                } else {
                    let later = self.cells[earlier].next;
                    self.cells[cell].next = later;
                }
                self.cells[earlier].next = cell;
            },
        }
        self.line_cells = Ghost(cells.insert(index, cell as int));
        self.places = Ghost(places_after_insert(before.places@, None, index, cell as int));
        proof {
            broadcast use vstd::set::group_set_lemmas;

            self.lemma_places_after_insert(before, None, index, cell as int);
            self.lemma_links_after_insert(before, None, index, cell as int);
        }
    }

    /// Removes the cell from the line, or from the list under a cell.
    pub(crate) fn remove(&mut self, under: Option<usize>, previous: Option<usize>, cell: usize)
        requires
            old(self).is_well_formed(),
            old(self).is_listed(cell as int),
            old(self).place(cell as int).under == as_cell(under),
            previous == cell_before(
                old(self).list(as_cell(under)),
                old(self).place(cell as int).index,
            ),
        ensures
            final(self).is_well_formed(),
            final(self).differs_in(*old(self), as_cell(under)),
            final(self).list(as_cell(under)) == old(self).list(as_cell(under)).remove(
                old(self).place(cell as int).index,
            ),
            forall|other: int| #[trigger]
                final(self).is_listed(other) == (old(self).is_listed(other) && other != cell),
            forall|other: int| #[trigger]
                final(self).is_listed(other) ==> final(self).place(other).under == old(self).place(
                    other,
                ).under,
        no_unwind
    {
        let ghost before = *self;
        let ghost changed = as_cell(under);
        let ghost cells = before.list(changed);
        let ghost index = before.place(cell as int).index;
        proof {
            assert(before.is_linked(changed));
            assert(before.is_listed(cells[index]));
            assert(before.is_listed(cells[cells.len() - 1]));
            assert(before.place(cells[cells.len() - 1]).index == cells.len() - 1);
            if index > 0 {
                assert(before.is_listed(cells[index - 1]));
            }
            if index + 1 < cells.len() {
                assert(before.is_listed(cells[index + 1]));
            }
        }
        let mut ends = match under {
            None => self.line,
            Some(above) => self.cells[above].under,
        };
        match previous {
            None => {
                ends.first = if cell == ends.last {
                    None
                } else {
                    Some(self.cells[cell].next)
                };
            },
            Some(earlier) => {
                if cell == ends.last {
                    ends.last = earlier;
                } else {
                    let later = self.cells[cell].next;
                    self.cells[earlier].next = later;
                }
            },
        }
        let ghost shorter = cells.remove(index);
        match under {
            None => {
                self.line = ends;
                self.line_cells = Ghost(shorter);
            },
            Some(above) => {
                self.cells[above].under = ends;
                self.cells_under = Ghost(before.cells_under@.update(above as int, shorter));
            },
        }
        self.places = Ghost(places_after_remove(before.places@, changed, index, cell as int));
        proof {
            broadcast use vstd::set::group_set_lemmas;

            self.lemma_places_after_remove(before, changed, index);
            self.lemma_links_after_remove(before, changed, index);
        }
    }

    /// Appends the cells under `from` to the list under `to`, and leaves no cell under `from`.
    pub(crate) fn move_list(&mut self, from: usize, to: usize)
        requires
            old(self).is_well_formed(),
            from < old(self).cell_count(),
            to < old(self).cell_count(),
            from != to,
        ensures
            final(self).is_well_formed(),
            final(self).is_after_move(*old(self), from as int, to as int),
            forall|other: int| #[trigger]
                final(self).is_listed(other) == old(self).is_listed(other),
            forall|other: int| #[trigger]
                old(self).is_listed(other) ==> final(self).place(other).under == if old(self).place(
                    other,
                ).under == Some(from as int) {
                    Some(to as int)
                } else {
                    old(self).place(other).under
                },
        no_unwind
    {
        let ghost before = *self;
        let ghost moved = before.list(Some(from as int));
        let ghost there = before.list(Some(to as int));
        proof {
            assert(before.is_linked(Some(from as int)));
            assert(before.is_linked(Some(to as int)));
            if there.len() > 0 {
                assert(before.is_listed(there[there.len() - 1]));
            }
            if moved.len() > 0 {
                assert(before.is_listed(moved[0]));
                assert(before.is_listed(moved[moved.len() - 1]));
            }
        }
        let ends = self.cells[from].under;
        let first_moved = match ends.first {
            None => {
                assert(there + moved =~= there);
                assert(moved =~= Seq::empty());
                return;
            },
            Some(first) => first,
        };
        let ends_there = self.cells[to].under;
        let first = match ends_there.first {
            None => first_moved,
            Some(first) => {
                self.cells[ends_there.last].next = first_moved;
                first
            },
        };
        self.cells[to].under = ListEnds { first: Some(first), last: ends.last };
        self.cells[from].under = ListEnds { first: None, last: usize::MIN };
        let ghost longer = there + moved;
        self.cells_under = Ghost(
            before.cells_under@.update(to as int, longer).update(from as int, Seq::empty()),
        );
        self.places = Ghost(
            places_after_move(before.places@, from as int, to as int, there.len() as int),
        );
        proof {
            broadcast use vstd::set::group_set_lemmas;

            self.lemma_places_after_move(before, from as int, to as int);
            self.lemma_links_after_move(before, from as int, to as int);
        }
    }
}

/// The places once one more cell is in a list.
spec fn places_after_insert(
    places: Map<int, CellPlace>,
    changed: Option<int>,
    index: int,
    cell: int,
) -> Map<int, CellPlace> {
    Map::new(
        places.dom().insert(cell),
        |other: int|
            if other == cell {
                CellPlace { under: changed, index }
            } else {
                let place = places.index(other);
                if place.under == changed && place.index >= index {
                    CellPlace { index: place.index + 1, ..place }
                } else {
                    place
                }
            },
    )
}

/// The places once a cell left its list.
spec fn places_after_remove(
    places: Map<int, CellPlace>,
    changed: Option<int>,
    index: int,
    cell: int,
) -> Map<int, CellPlace> {
    Map::new(
        places.dom().remove(cell),
        |other: int|
            {
                let place = places.index(other);
                if place.under == changed && place.index > index {
                    CellPlace { index: place.index - 1, ..place }
                } else {
                    place
                }
            },
    )
}

/// The places once the cells under one cell are at the end of the list under another one.
spec fn places_after_move(places: Map<int, CellPlace>, from: int, to: int, length: int) -> Map<
    int,
    CellPlace,
> {
    Map::new(
        places.dom(),
        |other: int|
            {
                let place = places.index(other);
                if place.under == Some(from) {
                    CellPlace { under: Some(to), index: place.index + length }
                } else {
                    place
                }
            },
    )
}

pub(crate) open spec fn as_cell(cell: Option<usize>) -> Option<int> {
    match cell {
        Some(cell) => Some(cell as int),
        None => None,
    }
}

/// The cell at the index of the list, if there is one.
pub(crate) open spec fn cell_at(cells: Seq<int>, index: int) -> Option<usize> {
    if index < cells.len() {
        Some(cells[index] as usize)
    } else {
        None::<usize>
    }
}

/// The cell before the index in the list, if there is one.
pub(crate) open spec fn cell_before(cells: Seq<int>, index: int) -> Option<usize> {
    if index == 0 {
        None::<usize>
    } else {
        Some(cells[index - 1] as usize)
    }
}

} // verus!
