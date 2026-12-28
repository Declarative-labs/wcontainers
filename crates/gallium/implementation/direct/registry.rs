// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.
//! The objects Mesa holds, by key: each map of one kind under its own lock, held only while a key is looked up,
//! inserted or taken out, never while code of either side runs (a call clones the `Arc` it needs and lets the lock
//! go). Keys are numbers the glue hands Mesa (a state's handle is its key); a key a map does not hold refuses the call.
//! Every screen being served is in `SCREENS` by its key, so the C trampolines reach it by number alone.
//!
//! No panic of the implementation leaves Rust: every call of it from serve.c's entries runs under `guarded`, and every value of the
//! implementation the glue holds is in a `Shield`, whose drop is guarded, so a value dropping while another's panic
//! unwinds cannot panic a second time (which would abort the process).

use std::any::Any;
use std::collections::HashMap;
use std::ops::Deref;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// Runs `body`, answering `failed` for a panic.
///
/// The panic's payload is dropped under a guard of its own, since its drop may panic too; so is the payload of that
/// panic, until one drops without panicking.
pub fn guarded<R>(failed: R, body: impl FnOnce() -> R) -> R {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(answer) => answer,
        Err(first) => {
            let mut payload = first;
            while let Err(again) = catch_unwind(AssertUnwindSafe(move || drop(payload))) {
                payload = again;
            }
            failed
        }
    }
}

/// A value of the implementation the glue holds: dropped under `guarded`.
pub struct Shield<T>(Option<T>);

impl<T> Shield<T> {
    /// Holds a value.
    pub fn new(value: T) -> Shield<T> {
        Shield(Some(value))
    }

    /// The value, given back by value (to the implementation, which drops it in its own code).
    pub fn into_inner(mut self) -> T {
        self.0.take().expect("a shield holds its value until it is given back by value")
    }

    /// The value, lent.
    pub fn get(&self) -> &T {
        self
    }
}

impl<T> Deref for Shield<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.0.as_ref().expect("a shield holds its value until it is given back by value")
    }
}

impl<T> Drop for Shield<T> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            guarded((), move || drop(value));
        }
    }
}

/// The objects of one kind, by key.
pub struct Map<T> {
    objects: Mutex<HashMap<usize, Arc<Shield<T>>>>,
}

impl<T> Default for Map<T> {
    fn default() -> Self {
        Map { objects: Mutex::new(HashMap::new()) }
    }
}

/// The next key handed out: never zero (zero names no object), never handed out twice.
static NEXT_KEY: AtomicUsize = AtomicUsize::new(1);

/// A new key.
pub fn new_key() -> usize {
    NEXT_KEY.fetch_add(1, Ordering::Relaxed)
}

impl<T> Map<T> {
    /// Keeps an object made by the implementation; its new key.
    pub fn insert(&self, object: T) -> usize {
        let key = new_key();
        self.objects.lock().unwrap_or_else(PoisonError::into_inner).insert(key, Arc::new(Shield::new(object)));
        key
    }

    /// The object of a key, for the length of a call; None for a key not held.
    pub fn get(&self, key: usize) -> Option<Arc<Shield<T>>> {
        self.objects.lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned()
    }

    /// Takes the object of a key out whoever else holds it at this moment; None for a key not held.
    ///
    /// A counted object's glue handle let go: the object ends with its last handle, outside the lock.
    pub fn remove(&self, key: usize) -> Option<Arc<Shield<T>>> {
        self.objects.lock().unwrap_or_else(PoisonError::into_inner).remove(&key)
    }

    /// Puts an object taken out of this map (`take`) back at its key: a query turned into its next kind keeps its key.
    pub fn put(&self, key: usize, object: T) {
        self.objects.lock().unwrap_or_else(PoisonError::into_inner).insert(key, Arc::new(Shield::new(object)));
    }

    /// Takes the object of a key out, to be given back to the implementation by value or ended.
    ///
    /// None for a key not held, and for an object another call holds at this moment (it stays, and the call is refused).
    pub fn take(&self, key: usize) -> Option<Shield<T>> {
        let taken = self.objects.lock().unwrap_or_else(PoisonError::into_inner).remove(&key)?;
        match Arc::try_unwrap(taken) {
            Ok(object) => Some(object),
            Err(shared) => {
                self.objects.lock().unwrap_or_else(PoisonError::into_inner).insert(key, shared);
                None
            }
        }
    }
}

/// Every screen being served, by key, each a `Served<G>` of its implementation's type.
static SCREENS: Mutex<Vec<(usize, Arc<dyn Any + Send + Sync>)>> = Mutex::new(Vec::new());

/// Keeps a screen being served; its key.
pub fn keep_screen<S: Any + Send + Sync>(served: Arc<S>) -> usize {
    let key = new_key();
    SCREENS.lock().unwrap_or_else(PoisonError::into_inner).push((key, served));
    key
}

/// The screen of a key, if it is one being served of this type.
pub fn screen<S: Any + Send + Sync>(key: usize) -> Option<Arc<S>> {
    let found = SCREENS.lock().unwrap_or_else(PoisonError::into_inner).iter().find(|(held, _)| *held == key).map(|(_, served)| Arc::clone(served))?;
    found.downcast::<S>().ok()
}

/// The screen of a key taken out (its end); None where it is not one being served of this type.
pub fn take_screen<S: Any + Send + Sync>(key: usize) -> Option<Arc<S>> {
    let mut screens = SCREENS.lock().unwrap_or_else(PoisonError::into_inner);
    let at = screens.iter().position(|(held, served)| *held == key && served.is::<S>())?;
    let (_, served) = screens.remove(at);
    drop(screens);
    served.downcast::<S>().ok()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{Map, Shield, keep_screen, screen, take_screen};

    /// A key no call handed out.
    const NEVER_HANDED_OUT: usize = usize::MAX;

    /// Taking a key not held out of a map answers none and leaves the map as it was; so does taking an object another
    /// call holds at this moment, which stays. A key held is taken out alone, by `take` and by `remove`.
    #[test]
    fn keys_not_held_take_nothing_out() {
        let map = Map::default();
        let first = map.insert("first");
        let second = map.insert("second");
        assert!(map.take(NEVER_HANDED_OUT).is_none(), "take: a key not held");
        assert!(map.remove(NEVER_HANDED_OUT).is_none(), "remove: a key not held");
        let in_call = map.get(first);
        assert!(map.take(first).is_none(), "take: an object another call holds");
        drop(in_call);
        assert_eq!(map.get(first).map(|held| *held.get()), Some("first"), "the first still held");
        assert_eq!(map.get(second).map(|held| *held.get()), Some("second"), "the second still held");
        assert_eq!(map.take(first).map(Shield::into_inner), Some("first"), "take: the first");
        assert!(map.get(first).is_none(), "the first taken out");
        assert_eq!(map.get(second).map(|held| *held.get()), Some("second"), "the second still held after the first");
        assert_eq!(map.remove(second).map(|held| *held.get()), Some("second"), "remove: the second");
        assert!(map.get(second).is_none(), "the second taken out");
    }

    /// Taking out a screen not served, or one served of another type, answers none and leaves it served; its own type
    /// takes it out.
    #[test]
    fn screens_not_served_take_nothing_out() {
        let key = keep_screen(Arc::new(7_u32));
        assert!(take_screen::<u32>(NEVER_HANDED_OUT).is_none(), "a key not served");
        assert!(take_screen::<u64>(key).is_none(), "a screen of another type");
        assert_eq!(screen::<u32>(key).as_deref(), Some(&7), "still served");
        assert_eq!(take_screen::<u32>(key).as_deref(), Some(&7), "its own type takes it out");
        assert!(screen::<u32>(key).is_none(), "no longer served");
    }

    /// A value of the implementation's whose drop panics.
    struct Exploding(Arc<AtomicUsize>);

    impl Drop for Exploding {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
            panic!("a drop of the implementation's value");
        }
    }

    /// A held value is dropped under a guard as its shield ends: dropped once, its panic kept in the shield.
    #[test]
    fn a_shield_drops_its_value_under_a_guard() {
        let drops = Arc::new(AtomicUsize::new(0));
        drop(Shield::new(Exploding(Arc::clone(&drops))));
        assert_eq!(drops.load(Ordering::SeqCst), 1, "dropped once, its panic kept in the shield");
    }
}
