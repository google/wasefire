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

pub(crate) mod applet;
pub(crate) mod button;
pub(crate) mod clock;
mod crypto;
mod debug;
pub(crate) mod led;
pub(crate) mod platform;
mod rng;
pub(crate) mod timer;
pub(crate) mod uart;
pub(crate) mod usb;
mod vendor;

use tokio::sync::mpsc::Sender;
use wasefire_board_api::store::{HasStore, WithStore};
use wasefire_board_api::{Api, Event};
use wasefire_store::{FileStorage, Store};

use crate::{RECEIVER, with_state};

pub(crate) struct State {
    pub sender: Sender<Event<Board>>,
    pub button: bool, // whether interrupts are enabled
    pub led: bool,
    pub timers: timer::Timers,
    pub uarts: uart::Uarts,
    pub protocol: platform::protocol::State,
    pub usb: usb::State,
    pub store: Store<FileStorage>,
    pub web: Option<web_server::Client>,
}

pub(crate) enum Board {}

impl Api for Board {
    fn try_event() -> Option<Event<Board>> {
        RECEIVER.lock().unwrap().as_mut().unwrap().try_recv().ok()
    }

    fn wait_event() -> Event<Board> {
        RECEIVER.lock().unwrap().as_mut().unwrap().blocking_recv().unwrap()
    }

    type Applet = applet::Impl;
    type Button = button::Impl;
    type Clock = clock::Impl;
    type Crypto = crypto::Impl;
    type Debug = debug::Impl;
    type Led = led::Impl;
    type Platform = platform::Impl;
    type Rng = rng::Impl;
    type Store = WithStore<Self>;
    type Timer = timer::Impl;
    type Uart = uart::Impl;
    type Usb = usb::Impl;
    type Vendor = vendor::Impl;
}

impl HasStore for Board {
    type Storage = FileStorage;

    fn with_store<R>(f: impl FnOnce(&mut Store<Self::Storage>) -> R) -> R {
        with_state(|state| f(&mut state.store))
    }
}
