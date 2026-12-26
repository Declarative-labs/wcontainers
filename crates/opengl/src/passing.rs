//! What one call makes on the device for the time of its own work, given back however the call ends.

use wcontainers_gpu::{Gpu, Object};

use crate::screen::whole;
use crate::states::Retired;

/// Objects one call makes: given back at once where it says its work is recorded
/// ([`Passing::give_back`]), kept where they outlive it ([`Passing::leave`]), and otherwise, as where
/// the call is refused half made, when the device is next used.
pub struct Passing<B: Gpu> {
    retired: Retired<B>,
    objects: Vec<Object<B>>,
}

impl<B: Gpu> Passing<B> {
    pub fn new(retired: &Retired<B>) -> Self {
        Passing {
            retired: retired.clone(),
            objects: Vec::new(),
        }
    }

    /// Notes `made`, an `object` of this call's, and hands it on.
    pub fn keep<T: Clone>(&mut self, made: T, object: fn(T) -> Object<B>) -> T {
        self.objects.push(object(made.clone()));
        made
    }

    /// Notes an object made elsewhere for this call.
    pub fn hold(&mut self, object: Object<B>) {
        self.objects.push(object);
    }

    /// Gives everything back, the work that used it recorded.
    pub fn give_back(mut self, backend: &mut B) {
        for object in std::mem::take(&mut self.objects) {
            backend.destroy(object);
        }
    }

    /// Leaves everything to what was made of it.
    pub fn leave(mut self) {
        self.objects.clear();
    }
}

impl<B: Gpu> Drop for Passing<B> {
    fn drop(&mut self) {
        whole(&self.retired).append(&mut self.objects);
    }
}
