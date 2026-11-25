use std::{
    hash::{BuildHasher, RandomState},
    sync::Arc,
};

use arcadia_macros::injectable;

use super::repository::{MovieRecord, MovieRepository};

pub(super) struct MovieService {
    repository: Arc<MovieRepository>,
}

#[injectable]
impl MovieService {
    fn new(repository: Arc<MovieRepository>) -> Self {
        Self { repository }
    }
}

impl MovieService {
    pub fn list(&self, category: &str, random: bool, limit: Option<usize>) -> Vec<MovieRecord> {
        let mut movies = self
            .repository
            .list()
            .filter(|movie| category.is_empty() || movie.category == category)
            .collect::<Vec<_>>();
        if random {
            let order = RandomState::new();
            movies.sort_by_cached_key(|movie| order.hash_one(movie.id));
        }
        if let Some(limit) = limit {
            movies.truncate(limit);
        }
        movies
    }

    pub fn find(&self, key: &str, by_slug: bool) -> Option<MovieRecord> {
        self.repository
            .list()
            .find(|movie| if by_slug { movie.slug == key } else { movie.id == key })
    }
}
