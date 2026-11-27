#![no_std]

use allocator::{BaseAllocator, ByteAllocator, PageAllocator};

/// Early memory allocator
/// Use it before formal bytes-allocator and pages-allocator can work!
/// This is a double-end memory range:
/// - Alloc bytes forward
/// - Alloc pages backward
///
/// [ bytes-used | avail-area | pages-used ]
/// |            | -->    <-- |            |
/// start       b_pos        p_pos       end
///
/// For bytes area, 'count' records number of allocations.
/// When it goes down to ZERO, free bytes-used area.
/// For pages area, it will never be freed!
///
pub struct EarlyAllocator<const SIZE: usize> {
    start: usize,
    end: usize,
    b_pos: usize,
    p_pos: usize,
    count: usize,
}

impl<const SIZE: usize> EarlyAllocator<SIZE> {
    pub const fn new() -> Self {
        Self {
            start: 0,
            end: 0,
            b_pos: 0,
            p_pos: 0,
            count: 0,
        }
    }
}

impl<const SIZE: usize> BaseAllocator for EarlyAllocator<SIZE> {
    fn init(&mut self, start: usize, size: usize) {
        self.start = start;
        self.end = start.checked_add(size).unwrap_or(start);
        self.b_pos = start;
        self.p_pos = self.end;
        self.count = 0;
    }

    fn add_memory(&mut self, start: usize, size: usize) -> allocator::AllocResult {
        // The bump allocator owns one contiguous region. Extend it only when
        // the new region is adjacent and no pages have been allocated from
        // the upper end yet.
        if size == 0
            || self.start >= self.end
            || start != self.end
            || self.p_pos != self.end
            || self.end.checked_add(size).is_none()
        {
            return Err(allocator::AllocError::InvalidParam);
        }
        self.end += size;
        self.p_pos = self.end;
        Ok(())
    }
}

impl<const SIZE: usize> ByteAllocator for EarlyAllocator<SIZE> {
    fn alloc(
        &mut self,
        layout: core::alloc::Layout,
    ) -> allocator::AllocResult<core::ptr::NonNull<u8>> {
        let align = layout.align();
        let start = self
            .b_pos
            .checked_add(align - 1)
            .ok_or(allocator::AllocError::NoMemory)?
            & !(align - 1);
        let end = start
            .checked_add(layout.size())
            .ok_or(allocator::AllocError::NoMemory)?;
        if end > self.p_pos {
            return Err(allocator::AllocError::NoMemory);
        }

        self.b_pos = end;
        self.count += 1;
        core::ptr::NonNull::new(start as *mut u8).ok_or(allocator::AllocError::InvalidParam)
    }

    fn dealloc(&mut self, _pos: core::ptr::NonNull<u8>, _layout: core::alloc::Layout) {
        if self.count > 0 {
            self.count -= 1;
        }
        if self.count == 0 {
            self.b_pos = self.start;
        }
    }

    fn total_bytes(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    fn used_bytes(&self) -> usize {
        self.b_pos.saturating_sub(self.start)
    }

    fn available_bytes(&self) -> usize {
        self.p_pos.saturating_sub(self.b_pos)
    }
}

impl<const SIZE: usize> PageAllocator for EarlyAllocator<SIZE> {
    const PAGE_SIZE: usize = SIZE;

    fn alloc_pages(
        &mut self,
        num_pages: usize,
        align_pow2: usize,
    ) -> allocator::AllocResult<usize> {
        if num_pages == 0 || !align_pow2.is_power_of_two() || !SIZE.is_power_of_two() {
            return Err(allocator::AllocError::InvalidParam);
        }

        let size = num_pages
            .checked_mul(SIZE)
            .ok_or(allocator::AllocError::NoMemory)?;
        let raw_start = self
            .p_pos
            .checked_sub(size)
            .ok_or(allocator::AllocError::NoMemory)?;
        let align = align_pow2.max(SIZE);
        let start = raw_start & !(align - 1);
        if start < self.b_pos {
            return Err(allocator::AllocError::NoMemory);
        }

        self.p_pos = start;
        Ok(start)
    }

    fn dealloc_pages(&mut self, _pos: usize, _num_pages: usize) {
        // Pages allocated from the upper end are never reclaimed.
    }

    fn total_pages(&self) -> usize {
        self.total_bytes() / SIZE
    }

    fn used_pages(&self) -> usize {
        self.end.saturating_sub(self.p_pos) / SIZE
    }

    fn available_pages(&self) -> usize {
        self.p_pos.saturating_sub(self.b_pos) / SIZE
    }
}
