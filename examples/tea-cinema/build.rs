fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut prost = tonic_prost_build::Config::new();
    prost.protoc_executable(protoc_bin_vendored::protoc_bin_path()?);
    tonic_prost_build::configure()
        .type_attribute("movie.v1.Movie", "#[derive(serde::Serialize, utoipa::ToSchema)] #[serde(rename_all = \"camelCase\")]")
        .type_attribute("movie.v1.MovieDetails", "#[derive(serde::Serialize, utoipa::ToSchema)] #[serde(rename_all = \"camelCase\")]")
        .field_attribute("release_date", "#[serde(serialize_with = \"crate::contracts::serialize_timestamp\", skip_serializing_if = \"Option::is_none\")] #[schema(value_type = Option<String>, format = DateTime)]")
        .compile_with_config(prost, &["contracts/proto/movie.proto"], &["contracts/proto"])?;
    Ok(())
}
