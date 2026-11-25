pub mod config;

pub mod contracts {
    pub mod movie {
        tonic::include_proto!("movie.v1");
    }

    pub fn serialize_timestamp<S: serde::Serializer>(
        timestamp: &Option<prost_types::Timestamp>, serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match timestamp {
            Some(timestamp) => serializer.collect_str(timestamp),
            None => serializer.serialize_none(),
        }
    }
}
