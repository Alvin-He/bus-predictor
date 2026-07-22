use std::time::{Duration, SystemTime};

use log::{error, info, warn};
use time::OffsetDateTime;
use tokio::{task::JoinSet, time::sleep};

use crate::{api::get_route_data, database::RouteDB};

mod api;
mod database;

async fn record_route(route: i32) {
    let mut db = match RouteDB::init(format!("./muni{route}.bdb")).await {
        Ok(v) => v,
        Err(e) => { 
            error!("R{route} -- Failed to init RouteDB: {e}");
            return;
        },
    };

    loop {
        let current_time: OffsetDateTime = SystemTime::now().into();

        if current_time.hour() < 13 {
            info!("R{route} -- Sleeping {} hours until start!", 13 - current_time.hour());
            sleep(Duration::from_hours(13 - current_time.hour() as u64)).await;
        } else if current_time.hour() > 24 {
            info!("R{route} -- End reached, stopping!");
            _ = db.flush().await;
            sleep(Duration::from_mins(1)).await;
            return;
        }

        let d = match get_route_data(route).await {
            Ok(v) => v,
            Err(e) => {
                error!("R{route} -- Failed to get route data: {e}");
                return;
            }
        };
        for i in &d {
            match db.write_new_vehicle(i).await {
                Ok(v) => v,
                Err(e) => error!("R{route} -- Failed to write vehicle data: {e}")
            };
        }

        if let Err(e) = db.flush().await {
            error!("R{route} -- Failed to flush data: {e}");
        }

        sleep(Duration::from_secs(10)).await;
    }
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let mut handles = JoinSet::new();
        
    handles.spawn(record_route(1));
    handles.spawn(record_route(30));
    handles.spawn(record_route(29));
    handles.spawn(record_route(8));
    handles.spawn(record_route(9));


    while let Some(res) = handles.join_next().await {
        match res {
            Ok(_) => info!("Task finished!"),
            Err(err) => error!("Unable to Join Task: {err}"),
        }
    }
}
