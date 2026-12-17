use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_advent_calendar(
    configuration: &Configuration,
    user_created_advent_calendar: models::UserCreatedAdventCalendar,
) -> Result<models::CreateAdventCalendar200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/advent-calendars")
        .json(&user_created_advent_calendar);
    super::send_json(builder).await
}

pub async fn delete_advent_calendar(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/advent-calendars/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn edit_advent_calendar(
    configuration: &Configuration,
    id: i32,
    user_created_advent_calendar: models::UserCreatedAdventCalendar,
) -> Result<models::CreateAdventCalendar200Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/advent-calendars/{id}", id = id),
    )
    .json(&user_created_advent_calendar);
    super::send_json(builder).await
}

pub async fn get_advent_calendar(
    configuration: &Configuration,
    id: i32,
) -> Result<models::CreateAdventCalendar200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/advent-calendars/{id}", id = id),
    );
    super::send_json(builder).await
}

pub async fn get_advent_calendar_door_stats(
    configuration: &Configuration,
    door_id: i32,
    username: &str,
    order_by_column: models::AdventCalendarDoorOpenerOrderByColumn,
    order_by_direction: models::OrderByDirection,
    page: i32,
    page_size: i32,
) -> Result<models::GetAdventCalendarDoorStats200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!(
            "/api/advent-calendars/doors/{door_id}/stats",
            door_id = door_id
        ),
    )
    .query(&[("username", username)])
    .query(&[("order_by_column", order_by_column)])
    .query(&[("order_by_direction", order_by_direction)])
    .query(&[("page", page)])
    .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}

pub async fn get_published_advent_calendar(
    configuration: &Configuration,
) -> Result<models::GetPublishedAdventCalendar200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/advent-calendars/published",
    );
    super::send_json(builder).await
}

pub async fn list_advent_calendars(
    configuration: &Configuration,
) -> Result<models::ListAdventCalendars200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/advent-calendars");
    super::send_json(builder).await
}

pub async fn open_advent_calendar_door(
    configuration: &Configuration,
    door_id: i32,
    advent_calendar_door_opening_attempt: models::AdventCalendarDoorOpeningAttempt,
) -> Result<models::OpenAdventCalendarDoor200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!(
            "/api/advent-calendars/doors/{door_id}/open",
            door_id = door_id
        ),
    )
    .json(&advent_calendar_door_opening_attempt);
    super::send_json(builder).await
}

pub async fn reset_own_advent_calendar_progress(
    configuration: &Configuration,
    id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/advent-calendars/{id}/progress", id = id),
    );
    super::send(builder).await.map(drop)
}
