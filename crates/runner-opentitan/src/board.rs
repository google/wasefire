// Copyright 2024 Google LLC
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

use core::cell::RefCell;

use critical_section::Mutex;
use wasefire_board_api::{self as board, Event};
use wasefire_scheduler as scheduler;

mod applet;
pub mod button;
mod clock;
mod crypto;
mod debug;
mod led;
mod platform;
mod rng;
mod storage;
pub mod timer;
pub mod usb;
#[cfg(feature = "test-vendor")]
mod vendor;

struct State {
    events: Events,
    applet: applet::State,
    button: button::State,
    platform: platform::State,
    storage: storage::State,
    timer: timer::State,
    usb: usb::State,
}

static STATE: Mutex<RefCell<Option<State>>> = Mutex::new(RefCell::new(None));

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    critical_section::with(|cs| f(STATE.borrow_ref_mut(cs).as_mut().unwrap()))
}

pub fn init() {
    let mut storage = storage::init();
    let state = State {
        events: Events::default(),
        applet: applet::init(),
        button: button::init(&mut storage.store),
        platform: platform::init(),
        storage,
        timer: timer::init(),
        usb: usb::init(),
    };
    led::init();
    rng::init();
    critical_section::with(|cs| STATE.replace(cs, Some(state)));
}

pub enum Board {}

impl board::Api for Board {
    fn try_event() -> Option<Event<Self>> {
        with_state(|state| state.events.pop())
    }

    fn wait_event() -> Event<Self> {
        loop {
            match Self::try_event() {
                None => Events::wait(),
                Some(event) => break event,
            }
        }
    }

    type Applet = applet::Impl;
    type Button = button::Impl;
    type Clock = clock::Impl;
    type Crypto = crypto::Impl;
    type Debug = debug::Impl;
    type Led = led::Impl;
    type Platform = platform::Impl;
    type Rng = rng::Impl;
    type Store = board::store::WithStore<Self>;
    type Timer = timer::Impl;
    #[cfg(feature = "_usb")]
    type Usb = usb::Impl;
    #[cfg(feature = "test-vendor")]
    type Vendor = vendor::Impl;
}

impl board::store::HasStore for Board {
    type Storage = storage::Impl;

    // key 0: button
    // key 1: crypto
    // keys 2-7: reserved
    const FIRST_KEY: usize = 8;

    fn with_store<R>(f: impl FnOnce(&mut wasefire_store::Store<Self::Storage>) -> R) -> R {
        with_state(|state| f(&mut state.storage.store))
    }
}

#[derive(Default)]
pub struct Events(scheduler::Events<Board>);

impl Events {
    pub fn push(&mut self, event: Event<Board>) {
        self.0.push(event);
    }

    fn pop(&mut self) -> Option<Event<Board>> {
        self.0.pop()
    }

    // May return even if there are no events.
    fn wait() {
        with_state(|state| {
            if state.events.0.is_empty() {
                // Interrupts don't need to be enabled for WFI to wake the CPU. This permits being
                // sure that we don't sleep if an interrupt triggered after the test but before WFI,
                // because WFI will see the pending interrupt.
                riscv::asm::wfi();
            }
        });
    }
}
