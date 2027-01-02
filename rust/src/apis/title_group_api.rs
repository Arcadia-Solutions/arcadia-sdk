use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_title_group(
    configuration: &Configuration,
    user_created_title_group: models::UserCreatedTitleGroup,
) -> Result<models::EditTitleGroup200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-groups")
        .json(&user_created_title_group);
    super::send_json(builder).await
}

pub async fn create_title_group_comment(
    configuration: &Configuration,
    user_created_title_group_comment: models::UserCreatedTitleGroupComment,
) -> Result<models::CreateTitleGroupComment201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-groups/comments")
        .json(&user_created_title_group_comment);
    super::send_json(builder).await
}

pub async fn create_title_group_rating(
    configuration: &Configuration,
    user_created_title_group_rating: models::UserCreatedTitleGroupRating,
) -> Result<models::CreateTitleGroupRating201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-groups/ratings")
        .json(&user_created_title_group_rating);
    super::send_json(builder).await
}

pub async fn delete_title_group(
    configuration: &Configuration,
    title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/title-groups")
        .query(&[("title_group_id", title_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn delete_title_group_comment(
    configuration: &Configuration,
    id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/title-groups/comments/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn delete_title_group_rating(
    configuration: &Configuration,
    id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/title-groups/ratings/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn edit_title_group(
    configuration: &Configuration,
    edited_title_group: models::EditedTitleGroup,
) -> Result<models::EditTitleGroup200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/title-groups").json(&edited_title_group);
    super::send_json(builder).await
}

pub async fn edit_title_group_comment(
    configuration: &Configuration,
    id: i64,
    edited_title_group_comment: models::EditedTitleGroupComment,
) -> Result<models::CreateTitleGroupComment201Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/title-groups/comments/{id}", id = id),
    )
    .json(&edited_title_group_comment);
    super::send_json(builder).await
}

pub async fn edit_title_group_rating(
    configuration: &Configuration,
    id: i64,
    edited_title_group_rating: models::EditedTitleGroupRating,
) -> Result<models::CreateTitleGroupRating201Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/title-groups/ratings/{id}", id = id),
    )
    .json(&edited_title_group_rating);
    super::send_json(builder).await
}

pub async fn get_title_group(
    configuration: &Configuration,
    id: i32,
) -> Result<models::GetTitleGroup200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/title-groups").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn get_title_group_info_lite(
    configuration: &Configuration,
    id: i32,
) -> Result<models::SearchTitleGroupInfo200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/title-groups/lite").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn link_similar_title_groups(
    configuration: &Configuration,
    similar_title_groups_link: models::SimilarTitleGroupsLink,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-groups/similar")
        .json(&similar_title_groups_link);
    super::send(builder).await.map(drop)
}

pub async fn merge_title_groups(
    configuration: &Configuration,
    source_title_group_id: i32,
    target_title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-groups/merge")
        .query(&[("source_title_group_id", source_title_group_id)])
        .query(&[("target_title_group_id", target_title_group_id)]);
    super::send(builder).await.map(drop)
}

/// Asks the providers for the ratings, and returns the title group's ratings and the failures of the providers
pub async fn refetch_title_group_public_ratings(
    configuration: &Configuration,
    refetch_title_group_public_ratings_request: models::RefetchTitleGroupPublicRatingsRequest,
) -> Result<models::RefetchTitleGroupPublicRatings200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/title-groups/public-ratings/refetch",
    )
    .json(&refetch_title_group_public_ratings_request);
    super::send_json(builder).await
}

pub async fn unlink_similar_title_groups(
    configuration: &Configuration,
    similar_title_groups_link: models::SimilarTitleGroupsLink,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/title-groups/similar")
        .json(&similar_title_groups_link);
    super::send(builder).await.map(drop)
}
