use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_donation(
    configuration: &Configuration,
    user_created_donation: models::UserCreatedDonation,
) -> Result<models::EditDonation200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/donations").json(&user_created_donation);
    super::send_json(builder).await
}

pub async fn delete_donation(
    configuration: &Configuration,
    deleted_donation: models::DeletedDonation,
) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::DELETE, "/api/donations").json(&deleted_donation);
    super::send(builder).await.map(drop)
}

pub async fn edit_donation(
    configuration: &Configuration,
    edited_donation: models::EditedDonation,
) -> Result<models::EditDonation200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/donations").json(&edited_donation);
    super::send_json(builder).await
}

pub async fn search_donations(
    configuration: &Configuration,
    page: i32,
    page_size: i32,
    donated_by_id: Option<i32>,
    created_by_id: Option<i32>,
    min_amount: Option<f64>,
    max_amount: Option<f64>,
    donated_at_start: Option<&str>,
    donated_at_end: Option<&str>,
    order_by_column: Option<models::DonationOrderBy>,
    order_by_direction: Option<models::OrderByDirection>,
) -> Result<models::SearchDonations200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/donations")
        .query(&[("donated_by_id", donated_by_id)])
        .query(&[("created_by_id", created_by_id)])
        .query(&[("min_amount", min_amount)])
        .query(&[("max_amount", max_amount)])
        .query(&[("donated_at_start", donated_at_start)])
        .query(&[("donated_at_end", donated_at_end)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}
