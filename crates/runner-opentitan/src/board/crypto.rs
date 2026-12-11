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

use wasefire_board_api::crypto;
use wasefire_board_api::rng::Api as _;
use wasefire_error::{Code, Error};

use crate::board::with_state;
use crate::crypto::common::{AesKeyMode, BlindedKey, KeyMode, OwnedBlindedKey, memshred};

mod aes;
pub mod ecdh;
mod ecdsa;
#[cfg(feature = "ed25519")]
mod ed25519;
mod hmac;

pub enum Impl {}

impl crypto::Api for Impl {
    type Aes256Cbc = aes::Impl;
    #[cfg(feature = "ed25519")]
    type Ed25519 = ed25519::Impl;
    #[cfg(feature = "software-ed25519")]
    type Ed25519 = crypto::SoftwareEd25519<crypto::CryptoRng<super::Board>>;
    type HmacSha256 = hmac::HmacSha256;
    type P256Ecdh = ecdh::P256;
    type P256Ecdsa = ecdsa::P256;
    type P384Ecdh = ecdh::P384;
    type P384Ecdsa = ecdsa::P384;
    type Sha256 = hmac::Sha256;
    type Sha384 = hmac::Sha384;
}

/// Marker trait for `[u32; N]` arrays.
///
/// # Safety
///
/// Implementors must have alignment 4.
pub unsafe trait Words: bytemuck::Pod + AsRef<[u32]> + AsMut<[u32]> {
    const ZERO: Self;
}

// SAFETY: `[u32; N]` has alignment 4.
unsafe impl<const N: usize> Words for [u32; N]
where [u32; N]: bytemuck::Pod
{
    const ZERO: Self = [0; N];
}

fn try_from_bytes<T: bytemuck::Pod>(bytes: &[u8]) -> Result<&T, Error> {
    bytemuck::try_from_bytes(bytes).map_err(|_| Error::user(Code::InvalidArgument))
}

fn try_from_bytes_mut<T: bytemuck::Pod>(bytes: &mut [u8]) -> Result<&mut T, Error> {
    bytemuck::try_from_bytes_mut(bytes).map_err(|_| Error::user(Code::InvalidArgument))
}

const KEK_SALT_KEY: usize = 1;

fn kek(create: bool) -> Result<OwnedBlindedKey, Error> {
    let salt = match with_state(|state| state.storage.store.find(KEK_SALT_KEY))? {
        Some(value) => {
            let bytes: [u8; 32] =
                value.try_into().map_err(|_| Error::internal(Code::InvalidState))?;
            bytemuck::cast(bytes)
        }
        None if create => {
            let mut salt = [0u32; 8];
            crate::board::rng::Impl::fill_bytes(bytemuck::bytes_of_mut(&mut salt))?;
            with_state(|state| {
                state.storage.store.insert(KEK_SALT_KEY, bytemuck::bytes_of(&salt))
            })?;
            salt
        }
        None => return Err(Error::user(Code::InvalidArgument)),
    };
    OwnedBlindedKey::hw_backed(KeyMode::Aes(AesKeyMode::Kwp), 0, &salt)
}

const fn wrapped_size<B: Words>() -> usize {
    // key_config (6 words) + checksum (1) + keyblob_len (1) + keyblob + AES-KWP prefix (2),
    // rounded up to a multiple of 64 bits (2 words).
    let words = 10 + core::mem::size_of::<B>() / 4;
    4 * (words + words % 2)
}

fn wrap_key<B: Words>(key: &BlindedKey, wrapped: &mut [u8]) -> Result<(), Error> {
    let len = wrapped_size::<B>();
    if wrapped.len() != len {
        return Err(Error::user(Code::InvalidLength));
    }
    let kek = kek(true)?;
    let mut buf = alloc::vec![0u32; len / 4];
    key.wrap(&kek.0, &mut buf)?;
    wrapped.copy_from_slice(bytemuck::cast_slice(&buf));
    Ok(())
}

fn unwrap_key<B: Words>(mode: KeyMode, wrapped: &[u8], keyblob: &mut B) -> Result<u32, Error> {
    let len = wrapped_size::<B>();
    if wrapped.len() != len {
        return Err(Error::user(Code::InvalidLength));
    }
    let kek = kek(false)?;
    let mut buf = alloc::vec![0u32; len / 4];
    bytemuck::cast_slice_mut(&mut buf).copy_from_slice(wrapped);
    BlindedKey::unwrap(mode, &buf, &kek.0, keyblob.as_mut())
}
