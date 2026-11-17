use thiserror::Error;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pagination {
    limit: u32,
    offset: u32,
}

#[derive(Debug, Error)]
#[error("limit deve estar entre 1 e 100")]
pub(crate) struct PaginationError;

impl Pagination {
    pub(crate) const DEFAULT_LIMIT: u32 = 50;
    pub(crate) const MAX_LIMIT: u32 = 100;

    pub(crate) fn new(limit: u32, offset: u32) -> Result<Self, PaginationError> {
        if !(1..=Self::MAX_LIMIT).contains(&limit) {
            return Err(PaginationError);
        }
        Ok(Self { limit, offset })
    }

    pub(crate) fn limit(self) -> u32 {
        self.limit
    }
    pub(crate) fn offset(self) -> u32 {
        self.offset
    }
    pub(crate) fn fetch_limit(self) -> u32 {
        self.limit + 1
    }
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            limit: Self::DEFAULT_LIMIT,
            offset: 0,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Page<T> {
    pub(crate) items: Vec<T>,
    pub(crate) pagination: Pagination,
    pub(crate) has_more: bool,
}

impl<T> Page<T> {
    pub(crate) fn from_fetched(mut items: Vec<T>, pagination: Pagination) -> Self {
        let has_more = items.len() > pagination.limit() as usize;
        items.truncate(pagination.limit() as usize);
        Self {
            items,
            pagination,
            has_more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_limit_and_preserves_offset() {
        for limit in [0, 101, u32::MAX] {
            assert!(Pagination::new(limit, 0).is_err());
        }
        for limit in [1, 50, 100] {
            let pagination =
                Pagination::new(limit, u32::MAX).expect("a paginação deveria ser válida");
            assert_eq!(pagination.limit(), limit);
            assert_eq!(pagination.fetch_limit(), limit + 1);
            assert_eq!(pagination.offset(), u32::MAX);
        }
    }

    #[test]
    fn extra_record_is_used_only_to_detect_next_page() {
        let pagination = Pagination::new(2, 3).expect("a paginação deveria ser válida");
        let page = Page::from_fetched(vec![10, 20, 30], pagination);
        assert_eq!(page.items, [10, 20]);
        assert!(page.has_more);
        assert_eq!(page.pagination.offset(), 3);
        for items in [vec![], vec![10], vec![10, 20]] {
            let page = Page::from_fetched(items.clone(), pagination);
            assert_eq!(page.items, items);
            assert!(!page.has_more);
        }
    }
}
