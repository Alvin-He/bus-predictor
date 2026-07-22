use std::{collections::VecDeque, io::{SeekFrom}};

use anyhow::{Error};
use postcard;
use tokio::{fs::{File}, io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt}};

use crate::api::Vehicle;

pub struct RouteDB {
    db_file: File,
}

impl RouteDB {
    pub async fn init(path: impl AsRef<std::path::Path>) -> Result<RouteDB, Error> {
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .open(path).await?;

        Ok(RouteDB { 
            db_file: file, 
        })
    }

    pub async fn get_vehicles(&mut self, num_vehicle: u32) -> Result<Vec<Vehicle>, Error> {
        let mut res: Vec<Vehicle> = Vec::with_capacity(num_vehicle as usize);

        let mut buf: [u8; 1000] = [0; _];
        let mut unprocessed: VecDeque<u8> = VecDeque::with_capacity(2000);

        let mut end = self.db_file.metadata().await?.len();
        if end == 0 || num_vehicle == 0 {
            return Ok(Vec::new());
        }
        let mut start = if end < buf.len() as u64 { 0 } else { 
            end - buf.len() as u64
        };
        while res.len() != num_vehicle as usize {
            self.db_file.seek(SeekFrom::Start(dbg!(start))).await?;
            let n_bytes = self.db_file.read(buf.as_mut_slice()).await? as u64;

            let valid_end = if end < n_bytes { end } else { n_bytes };
            for br in (buf[..valid_end as usize].iter()).rev() {
                let b = *br;
                if b == 0x00 && unprocessed.len() != 0 {
                    println!("found 0x00");
                    res.push(postcard::from_bytes_cobs(unprocessed.make_contiguous())?);
                    unprocessed.clear();
                }
                unprocessed.push_front(b);
            }

            if start <= n_bytes {
                if end < n_bytes {
                    if unprocessed.len() != 0 {
                        res.push(postcard::from_bytes_cobs(unprocessed.make_contiguous())?);
                    }
                    break;
                }
                start = 0;
                end -= n_bytes;
            } else {
                start -= n_bytes;
                end -= n_bytes;
            }
        }

        Ok(res)
    }

    pub async fn write_new_vehicle(&mut self, vehicle: &Vehicle) -> Result<(), Error> {
        let raw_vehicle = postcard::to_allocvec_cobs(&vehicle)?;

        self.db_file.seek(SeekFrom::End(0)).await?;
        self.db_file.write_all(&raw_vehicle).await?;

        Ok(())
    }

    pub async fn flush(&mut self) -> Result<(), Error> {
        self.db_file.flush().await?;
        Ok(())
    }
}