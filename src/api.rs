use reqwest;
use serde_json;
use serde::{self, Deserialize, Serialize};

use anyhow::{Error as Error, anyhow};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vehicle {
    pub id: String,
    pub vehicle_type: Option<String>,
    pub lat: f32,
    pub lon: f32,
    pub job_tag: Option<String>,
    pub trip_tag: Option<String>,
    pub scheduled_adherence_sec: Option<i32>,
    pub scheduled_headway_sec: Option<i32>,
    pub heading: i32,
    pub kph: i32,
    pub secs_since_report: i32,
    pub predictable: bool,
    pub breakpointing: bool,
    pub route: Route,
    pub dir: Option<Direction>,
    pub occupancy_status: i32,
    pub occupancy_description: Option<String>,
    pub vehicles_in_consist: i32,
    pub linked_vehicle_ids: Option<String>,
    pub detour_id: Option<String>,
    pub gps_time: i64,
    pub avl_time: i64,
    pub last_depot: Option<String>,
    pub vehicle_position: VehiclePosition,
    pub run_id: Option<String>,
    pub pred_using_navigation_tm: bool,
    pub deadheading_bus_yard: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct Route {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct Direction {
    pub id: String,
    pub dir_name: String,
    pub dir_name_short: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehiclePosition {
    #[serde(default)]
    pub path_tag: String,
    pub path_index: Option<i32>,
    pub position: i32,
    #[serde(default)]
    pub current_stop_tag: String,
    pub current_stop_order_in_trip_pattern: Option<i32>,
    pub at_current_stop: bool,
}

pub type RouteData = Vec<Vehicle>;

pub async fn get_route_data(route: i32) -> Result<RouteData, Error> {
    let res = 
        reqwest::get(format!("https://webservices.umoiq.com/api/pub/v1/agencies/sfmta-cis/routes/{route}/vehicles?key=0be8ebd0284ce712a63f29dcaf7798c4"))
            .await?
    ;

    if let s = res.status() && !s.is_success() {
        Err(anyhow!("GET Route failed with code {s}"))
    } else {
        let data: RouteData = serde_json::from_str(&res.text().await?)?;
        Ok(data)
    }
}