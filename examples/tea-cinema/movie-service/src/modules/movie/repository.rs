use arcadia_macros::injectable;

#[derive(Clone, Copy)]
pub(super) struct MovieRecord {
    pub id: &'static str,
    pub slug: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub rating_age: i32,
}

const CATALOG: [MovieRecord; 2] = [
    MovieRecord {
        id: "1",
        slug: "a-quiet-orbit",
        title: "A Quiet Orbit",
        category: "science-fiction",
        rating_age: 12,
    },
    MovieRecord {
        id: "2",
        slug: "the-last-platform",
        title: "The Last Platform",
        category: "drama",
        rating_age: 16,
    },
];

pub(super) struct MovieRepository;

#[injectable]
impl MovieRepository {
    fn new() -> Self {
        Self
    }
}

impl MovieRepository {
    pub fn list(&self) -> impl Iterator<Item = MovieRecord> {
        CATALOG.into_iter()
    }
}
