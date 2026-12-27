//! What one call makes on the device for the time of its own work, given back however the call ends.

use wcontainers_gpu::{Gpu, Object};

use crate::screen::whole;
use crate::states::Retired;

/// Objects one call makes, given back when the device is next used, the call done or refused half made,
/// but those that outlive it ([`Passing::leave`]).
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
