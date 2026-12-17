use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn add_forum_sub_category_allowed_poster(
    configuration: &Configuration,
    forum_sub_category_allowed_poster: models::ForumSubCategoryAllowedPoster,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/forum/sub-category/allowed-poster",
    )
    .json(&forum_sub_category_allowed_poster);
    super::send(builder).await.map(drop)
}

pub async fn create_forum_category(
    configuration: &Configuration,
    user_created_forum_category: models::UserCreatedForumCategory,
) -> Result<models::EditForumCategory200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/category")
        .json(&user_created_forum_category);
    super::send_json(builder).await
}

pub async fn create_forum_poll(
    configuration: &Configuration,
    user_created_forum_poll: models::UserCreatedForumPoll,
) -> Result<models::CreateForumPoll201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/poll")
        .json(&user_created_forum_poll);
    super::send_json(builder).await
}

pub async fn create_forum_poll_vote(
    configuration: &Configuration,
    user_created_forum_poll_vote: models::UserCreatedForumPollVote,
) -> Result<models::CreateForumPollVote201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/poll/vote")
        .json(&user_created_forum_poll_vote);
    super::send_json(builder).await
}

pub async fn create_forum_post(
    configuration: &Configuration,
    user_created_forum_post: models::UserCreatedForumPost,
) -> Result<models::EditForumPost200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/post")
        .json(&user_created_forum_post);
    super::send_json(builder).await
}

pub async fn create_forum_post_reaction(
    configuration: &Configuration,
    user_created_forum_post_reaction: models::UserCreatedForumPostReaction,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/post/reaction")
        .json(&user_created_forum_post_reaction);
    super::send(builder).await.map(drop)
}

pub async fn create_forum_sub_category(
    configuration: &Configuration,
    user_created_forum_sub_category: models::UserCreatedForumSubCategory,
) -> Result<models::EditForumSubCategory200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/sub-category")
        .json(&user_created_forum_sub_category);
    super::send_json(builder).await
}

pub async fn create_forum_thread(
    configuration: &Configuration,
    user_created_forum_thread: models::UserCreatedForumThread,
) -> Result<models::CreateForumThread200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/forum/thread")
        .json(&user_created_forum_thread);
    super::send_json(builder).await
}

pub async fn delete_forum_category(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::DELETE, "/api/forum/category").query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn delete_forum_post(configuration: &Configuration, id: i64) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::DELETE, "/api/forum/post").query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn delete_forum_post_reaction(
    configuration: &Configuration,
    forum_post_id: i64,
    emoji_id: i32,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/forum/post/reaction")
        .query(&[("forum_post_id", forum_post_id)])
        .query(&[("emoji_id", emoji_id)]);
    super::send(builder).await.map(drop)
}

pub async fn delete_forum_sub_category(
    configuration: &Configuration,
    id: i32,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/forum/sub-category")
        .query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn delete_forum_thread(configuration: &Configuration, id: i64) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::DELETE, "/api/forum/thread").query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn edit_forum_category(
    configuration: &Configuration,
    edited_forum_category: models::EditedForumCategory,
) -> Result<models::EditForumCategory200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/forum/category")
        .json(&edited_forum_category);
    super::send_json(builder).await
}

pub async fn edit_forum_post(
    configuration: &Configuration,
    edited_forum_post: models::EditedForumPost,
) -> Result<models::EditForumPost200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/forum/post").json(&edited_forum_post);
    super::send_json(builder).await
}

pub async fn edit_forum_sub_category(
    configuration: &Configuration,
    edited_forum_sub_category: models::EditedForumSubCategory,
) -> Result<models::EditForumSubCategory200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/forum/sub-category")
        .json(&edited_forum_sub_category);
    super::send_json(builder).await
}

pub async fn edit_forum_thread(
    configuration: &Configuration,
    edited_forum_thread: models::EditedForumThread,
) -> Result<models::EditForumThread200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/forum/thread").json(&edited_forum_thread);
    super::send_json(builder).await
}

pub async fn get_forum(
    configuration: &Configuration,
) -> Result<models::GetForum200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/forum");
    super::send_json(builder).await
}

pub async fn get_forum_category(
    configuration: &Configuration,
    id: i32,
) -> Result<models::GetForumCategory200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/forum/category").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn get_forum_post_reaction_users(
    configuration: &Configuration,
    forum_post_id: i64,
) -> Result<models::GetForumPostReactionUsers200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/forum/post/reaction/users")
        .query(&[("forum_post_id", forum_post_id)]);
    super::send_json(builder).await
}

pub async fn get_forum_sub_category_allowed_posters(
    configuration: &Configuration,
    forum_sub_category_id: i32,
) -> Result<models::GetForumSubCategoryAllowedPosters200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/forum/sub-category/allowed-poster",
    )
    .query(&[("forum_sub_category_id", forum_sub_category_id)]);
    super::send_json(builder).await
}

pub async fn get_forum_sub_category_threads(
    configuration: &Configuration,
    id: i32,
    page: i32,
    page_size: i32,
    order_by_column: Option<&str>,
    order_by_direction: Option<models::OrderByDirection>,
) -> Result<models::GetForumSubCategoryThreads200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/forum/sub-category")
        .query(&[("id", id)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}

pub async fn get_forum_thread(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetForumThread200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/forum/thread").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn get_forum_thread_posts(
    configuration: &Configuration,
    thread_id: i64,
    page_size: i32,
    page: Option<i32>,
    post_id: Option<i64>,
) -> Result<models::GetForumThreadPosts200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/forum/thread/posts")
        .query(&[("thread_id", thread_id)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("post_id", post_id)]);
    super::send_json(builder).await
}

pub async fn pin_forum_thread(
    configuration: &Configuration,
    pin_forum_thread: models::PinForumThread,
) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/forum/thread/pin").json(&pin_forum_thread);
    super::send(builder).await.map(drop)
}

pub async fn remove_forum_sub_category_allowed_poster(
    configuration: &Configuration,
    forum_sub_category_allowed_poster: models::ForumSubCategoryAllowedPoster,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/forum/sub-category/allowed-poster",
    )
    .json(&forum_sub_category_allowed_poster);
    super::send(builder).await.map(drop)
}

pub async fn reorder_forum_categories(
    configuration: &Configuration,
    reorder_forum_categories: models::ReorderForumCategories,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::PUT, "/api/forum/category/reorder")
        .json(&reorder_forum_categories);
    super::send(builder).await.map(drop)
}

pub async fn reorder_forum_sub_categories(
    configuration: &Configuration,
    reorder_forum_sub_categories: models::ReorderForumSubCategories,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        "/api/forum/sub-category/reorder",
    )
    .json(&reorder_forum_sub_categories);
    super::send(builder).await.map(drop)
}
