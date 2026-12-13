// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::path::Path;

use anyhow::Context;
use tokio::io::AsyncWriteExt;
use tokio::net::{UnixListener, UnixStream};
use wasefire_board_api::led::Api;
use wasefire_board_api::{Error, Id, Support};
use wasefire_logger as log;

use crate::{cleanup, with_state};

pub(crate) enum Impl {}

impl Support<usize> for Impl {
    const SUPPORT: usize = 1;
}

impl Api for Impl {
    fn get(id: Id<Self>) -> Result<bool, Error> {
        assert_eq!(*id, 0);
        with_state(|state| Ok(state.led))
    }

    fn set(id: Id<Self>, on: bool) -> Result<(), Error> {
        assert_eq!(*id, 0);
        with_state(|state| {
            match &state.web {
                Some(x) => x.set_led(on),
                None => println!("Led is {}", if on { "on" } else { "off" }),
            }
            state.led = on;
        });
        Ok(())
    }
}

pub(crate) fn serve_socket(path: &Path) -> anyhow::Result<()> {
    let listener = UnixListener::bind(path)
        .with_context(|| format!("Binding LED socket {}", path.display()))?;
    let path = path.to_owned();
    cleanup::push(Box::new(move || drop(std::fs::remove_file(path))));
    tokio::spawn(async move {
        loop {
            let (stream, _) = match listener.accept().await {
                Ok(x) => x,
                Err(e) => {
                    log::error!("Failed to accept an LED socket connection: {}", e);
                    break;
                }
            };
            let on = with_state(|state| state.led);
            // A client may disconnect before reading its snapshot.
            let _ = write_snapshot(stream, on).await;
        }
    });
    Ok(())
}

async fn write_snapshot(mut stream: UnixStream, on: bool) -> std::io::Result<()> {
    stream.write_all(if on { b"on\n" } else { b"off\n" }).await
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncReadExt;

    use super::*;

    #[tokio::test]
    async fn led_socket_sends_one_snapshot_and_closes() -> anyhow::Result<()> {
        for (on, expected) in [(false, "off\n"), (true, "on\n")] {
            let (server, mut client) = UnixStream::pair()?;
            write_snapshot(server, on).await?;
            let mut snapshot = String::new();
            client.read_to_string(&mut snapshot).await?;
            assert_eq!(snapshot, expected);
        }
        Ok(())
    }
}
