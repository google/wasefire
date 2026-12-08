// Copyright 2025 Google LLC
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

use wasefire_logger as log;

use crate::error::unwrap_status;

pub mod aes;
pub mod common;
pub mod drbg;
#[cfg(feature = "ed25519")]
pub mod ed25519;
pub mod hash;
pub mod hmac;
pub mod p256;
pub mod p384;

pub fn init() {
    let security_level = common::SecurityLevel::Low;
    let state = &raw mut common::STATE;
    let _ = unwrap_status(unsafe { otcrypto_init(security_level.to_c(), state) })
        .inspect_err(|e| log::error!("otcrypto_init({}) failed {}", security_level, e));
}

unsafe extern "C" {
    fn otcrypto_init(security_level: i32, state: *mut common::State) -> i32;
}

// This constant is used by cryptolib through security_config_check().
#[unsafe(no_mangle)]
static kDeviceType: i32 = 5; // kDeviceSilicon
