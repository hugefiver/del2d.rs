use super::{T024, invalid};
use std::{
    mem,
    ops::{Deref, DerefMut},
};

pub(crate) trait Allocation {
    fn capacity<T>(&self, count: usize) -> Result<Vec<T>, T024>;
    fn release(&self, bytes: usize);
}

impl Allocation for () {
    fn capacity<T>(&self, count: usize) -> Result<Vec<T>, T024> {
        let mut values = Vec::new();
        values
            .try_reserve_exact(count)
            .map_err(|error| invalid("graph", "allocation", &error.to_string()))?;
        Ok(values)
    }

    fn release(&self, _: usize) {}
}

pub(super) struct T213<'h, T, A: Allocation> {
    values: Vec<T>,
    allocation: &'h A,
}

impl<'h, T, A: Allocation> T213<'h, T, A> {
    pub(super) fn new(allocation: &'h A) -> Self {
        Self {
            values: Vec::new(),
            allocation,
        }
    }

    pub(super) fn with_capacity(allocation: &'h A, count: usize) -> Result<Self, T024> {
        Ok(Self {
            values: allocation.capacity(count)?,
            allocation,
        })
    }

    pub(super) fn f222(allocation: &'h A, count: usize, value: T) -> Result<Self, T024>
    where
        T: Copy,
    {
        let mut result = Self::with_capacity(allocation, count)?;
        result.values.resize(count, value);
        Ok(result)
    }

    fn reserve(&mut self, additional: usize) -> Result<(), T024> {
        let count = self
            .values
            .len()
            .checked_add(additional)
            .ok_or_else(|| invalid("graph", "allocation", "vector size overflow"))?;
        if count > self.values.capacity() {
            let capacity = count.max(self.values.capacity().saturating_mul(2));
            let mut replacement = Self::with_capacity(self.allocation, capacity)?;
            replacement.values.append(&mut self.values);
            mem::swap(&mut self.values, &mut replacement.values);
        }
        Ok(())
    }

    pub(super) fn push(&mut self, value: T) -> Result<(), T024> {
        self.reserve(1)?;
        self.values.push(value);
        Ok(())
    }

    pub(super) fn extend(&mut self, values: &[T]) -> Result<(), T024>
    where
        T: Copy,
    {
        self.reserve(values.len())?;
        self.values.extend_from_slice(values);
        Ok(())
    }

    pub(super) fn pop(&mut self) -> Option<T> {
        self.values.pop()
    }
}

impl<T, A: Allocation> Deref for T213<'_, T, A> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.values
    }
}

impl<T, A: Allocation> DerefMut for T213<'_, T, A> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.values
    }
}

impl<T, A: Allocation> Drop for T213<'_, T, A> {
    fn drop(&mut self) {
        let values = mem::take(&mut self.values);
        let bytes = values.capacity() * mem::size_of::<T>();
        drop(values);
        self.allocation.release(bytes);
    }
}
