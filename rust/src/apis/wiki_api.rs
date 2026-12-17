use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_wiki_article(
    configuration: &Configuration,
    user_created_wiki_article: models::UserCreatedWikiArticle,
) -> Result<models::EditWikiArticle200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/wiki/articles")
        .json(&user_created_wiki_article);
    super::send_json(builder).await
}

pub async fn edit_wiki_article(
    configuration: &Configuration,
    edited_wiki_article: models::EditedWikiArticle,
) -> Result<models::EditWikiArticle200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/wiki/articles").json(&edited_wiki_article);
    super::send_json(builder).await
}

pub async fn get_wiki_article(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetWikiArticle200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/wiki/articles").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn link_similar_wiki_articles(
    configuration: &Configuration,
    similar_wiki_articles_link: models::SimilarWikiArticlesLink,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/wiki/articles/similar")
        .json(&similar_wiki_articles_link);
    super::send(builder).await.map(drop)
}

pub async fn unlink_similar_wiki_articles(
    configuration: &Configuration,
    similar_wiki_articles_link: models::SimilarWikiArticlesLink,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/wiki/articles/similar")
        .json(&similar_wiki_articles_link);
    super::send(builder).await.map(drop)
}
