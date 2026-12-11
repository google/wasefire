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

// sw/device/lib/crypto/include/datatypes.h

use alloc::alloc::{alloc, dealloc};
use core::alloc::Layout;

use wasefire_error::{Code, Error};

use crate::error::unwrap_status;
use crate::hardened_bool;

// otcrypto_hash_mode_t
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HashMode {
    Sha256 = 0x69b,
    Sha384 = 0x7ae,
}

impl HashMode {
    pub fn to_c(self) -> i32 {
        self as i32
    }
}

// otcrypto_const_byte_buf_t
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ConstByteBuf {
    pub data: *const u8,
    pub len: usize,
    ptr_checksum: u32,
}

impl From<&[u8]> for ConstByteBuf {
    fn from(value: &[u8]) -> Self {
        unsafe { otcrypto_make_const_byte_buf(value.as_ptr(), value.len()) }
    }
}

// otcrypto_byte_buf_t
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ByteBuf {
    pub data: *mut u8,
    pub len: usize,
    ptr_checksum: u32,
}

impl From<&mut [u8]> for ByteBuf {
    fn from(value: &mut [u8]) -> Self {
        unsafe { otcrypto_make_byte_buf(value.as_mut_ptr(), value.len()) }
    }
}

// otcrypto_const_word32_buf_t
#[repr(C)]
pub struct ConstWord32Buf {
    pub data: *const u32,
    pub len: usize,
    ptr_checksum: u32,
}

impl From<&[u32]> for ConstWord32Buf {
    fn from(value: &[u32]) -> Self {
        unsafe { otcrypto_make_const_word32_buf(value.as_ptr(), value.len()) }
    }
}

// otcrypto_word32_buf_t
#[repr(C)]
pub struct Word32Buf {
    pub data: *mut u32,
    pub len: usize,
    ptr_checksum: u32,
}

impl From<&mut [u32]> for Word32Buf {
    fn from(value: &mut [u32]) -> Self {
        unsafe { otcrypto_make_word32_buf(value.as_mut_ptr(), value.len()) }
    }
}

// otcrypto_hash_digest_t
#[repr(C)]
pub struct HashDigest {
    pub mode: i32,
    pub data: *mut u32, // borrowed
    pub len: usize,     // in 32-bit words
}

// otcrypto_state_t
#[repr(C)]
pub struct State {
    data: [u32; 4],
}
pub static mut STATE: State = State { data: [0; 4] };

// otcrypto_key_mode_t
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyMode {
    Aes(AesKeyMode),
    Ecc(EccKeyMode),
    Hmac(HmacKeyMode),
}

impl KeyMode {
    const fn to_c(self) -> i32 {
        let low = match self {
            KeyMode::Aes(x) => x.to_c(),
            KeyMode::Ecc(x) => x.to_c(),
            KeyMode::Hmac(x) => x.to_c(),
        };
        let high = self.key_type().to_c();
        high << 16 | low
    }

    const fn key_type(self) -> KeyType {
        match self {
            KeyMode::Aes(_) => KeyType::Aes,
            KeyMode::Ecc(_) => KeyType::Ecc,
            KeyMode::Hmac(_) => KeyType::Hmac,
        }
    }

    fn key_length(self, public: bool) -> usize {
        match self {
            KeyMode::Aes(x) => x.key_length(),
            KeyMode::Ecc(x) => x.key_length(public),
            KeyMode::Hmac(x) => x.key_length(),
        }
    }
}

// otcrypto_key_type_t
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyType {
    Aes = 0x8e9,
    Hmac = 0xe3f,
    Ecc = 0x15b,
}

impl KeyType {
    const fn to_c(self) -> i32 {
        self as i32
    }
}

// otcrypto_aes_key_mode_t
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AesKeyMode {
    Cbc = 0xf3a,
    Kwp = 0x7d5,
}

impl AesKeyMode {
    const fn to_c(self) -> i32 {
        self as i32
    }

    fn key_length(self) -> usize {
        match self {
            AesKeyMode::Cbc | AesKeyMode::Kwp => 32,
        }
    }
}

// otcrypto_hmac_key_mode_t
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HmacKeyMode {
    Sha256 = 0x7fd,
}

impl HmacKeyMode {
    const fn to_c(self) -> i32 {
        self as i32
    }

    fn key_length(self) -> usize {
        match self {
            HmacKeyMode::Sha256 => 64,
        }
    }
}

// otcrypto_ecc_key_mode_t
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EccKeyMode {
    EcdhP256 = 0x5fc,
    EcdhP384 = 0x1c7,
    EcdsaP256 = 0x31e,
    EcdsaP384 = 0x695,
    #[cfg(feature = "ed25519")]
    Ed25519 = 0x663,
}

impl EccKeyMode {
    const fn to_c(self) -> i32 {
        self as i32
    }

    fn key_length(self, public: bool) -> usize {
        match self {
            EccKeyMode::EcdhP256 | EccKeyMode::EcdsaP256 => 32 * (1 + public as usize),
            EccKeyMode::EcdhP384 | EccKeyMode::EcdsaP384 => 48 * (1 + public as usize),
            #[cfg(feature = "ed25519")]
            EccKeyMode::Ed25519 => 32,
        }
    }
}

// otcrypto_key_config_t
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct KeyConfig {
    pub version: i32,
    pub key_mode: i32,
    pub key_length: usize,
    pub hw_backed: i32,
    pub exportable: i32,
    pub security_level: i32,
}

const _: () = assert!(core::mem::size_of::<KeyConfig>() == 24);

impl KeyConfig {
    pub fn new(key_mode: KeyMode) -> Self {
        Self::new_with_length(key_mode, key_mode.key_length(false))
    }

    pub fn new_with_length(key_mode: KeyMode, key_length: usize) -> Self {
        KeyConfig {
            version: 0x7f4, // Version 1
            key_mode: key_mode.to_c(),
            key_length,
            hw_backed: hardened_bool::FALSE,
            exportable: hardened_bool::TRUE,
            security_level: SecurityLevel::Low.to_c(),
        }
    }

    pub fn new_hw_backed(key_mode: KeyMode) -> Self {
        KeyConfig {
            version: 0x7f4, // Version 1
            key_mode: key_mode.to_c(),
            key_length: key_mode.key_length(false),
            hw_backed: hardened_bool::TRUE,
            exportable: hardened_bool::FALSE,
            security_level: SecurityLevel::Low.to_c(),
        }
    }

    fn keyblob_length(&self) -> Result<usize, Error> {
        if self.hw_backed == hardened_bool::TRUE {
            return Ok(36);
        }
        Error::user(Code::InvalidLength)
            .check(self.key_length > 0 && self.key_length.is_multiple_of(4))?;
        let mut key_length = self.key_length;
        if self.key_mode >> 16 == KeyType::Ecc.to_c() {
            key_length = key_length.checked_add(8).ok_or(Error::user(Code::InvalidLength))?;
        }
        key_length.checked_mul(2).ok_or(Error::user(Code::InvalidLength))
    }
}

// otcrypto_key_security_level_t
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "debug", derive(defmt::Format))]
pub enum SecurityLevel {
    Low = 0x1e9,
    #[allow(dead_code)]
    Medium = 0xeab,
    #[allow(dead_code)]
    High = 0xa7e,
}

impl SecurityLevel {
    pub const fn to_c(self) -> i32 {
        self as i32
    }
}

// otcrypto_unblinded_key_t
#[repr(C)]
pub struct UnblindedKey {
    pub key_mode: i32,
    pub key_length: usize, // in bytes
    pub key: *mut u32,     // borrowed
    pub checksum: u32,
}

unsafe impl Send for UnblindedKey {}

impl UnblindedKey {
    // Safety: The input must outlive the output. The output must not be mutated.
    pub unsafe fn new(key_mode: KeyMode, key: &[u32], checksum: u32) -> Result<Self, Error> {
        let key_length = key_mode.key_length(true);
        Error::user(Code::InvalidLength).check(4 * key.len() == key_length)?;
        Ok(UnblindedKey {
            key_mode: key_mode.to_c(),
            key_length,
            key: key.as_ptr() as *mut u32,
            checksum,
        })
    }

    pub fn key(&self) -> &[u32] {
        unsafe { core::slice::from_raw_parts(self.key, self.key_length / 4) }
    }

    pub fn checksum(&self) -> u32 {
        unsafe { otcrypto_integrity_unblinded_checksum(self) }
    }

    fn layout(key_length: usize) -> Result<Layout, Error> {
        Layout::from_size_align(key_length, 4).map_err(|_| Error::user(Code::InvalidArgument))
    }
}

#[repr(C)]
pub struct OwnedUnblindedKey(pub UnblindedKey);

impl Drop for OwnedUnblindedKey {
    fn drop(&mut self) {
        let ptr = self.0.key as *mut u8;
        let layout = UnblindedKey::layout(self.0.key_length).unwrap();
        unsafe { dealloc(ptr, layout) };
    }
}

impl OwnedUnblindedKey {
    pub fn new(key_mode: KeyMode) -> Result<Self, Error> {
        let key_length = key_mode.key_length(true);
        let key = unsafe { alloc(UnblindedKey::layout(key_length)?) as *mut u32 };
        Error::world(Code::NotEnough).check(!key.is_null())?;
        Ok(OwnedUnblindedKey(UnblindedKey {
            key_mode: key_mode.to_c(),
            key_length,
            key,
            checksum: 0,
        }))
    }
}

// otcrypto_blinded_key_t
#[repr(C)]
pub struct BlindedKey {
    pub config: KeyConfig,
    pub keyblob_length: usize, // in bytes
    pub keyblob: *mut u32,     // borrowed
    pub checksum: u32,
}

unsafe impl Send for BlindedKey {}

impl BlindedKey {
    // Safety: The input must outlive the output. The output must not be mutated.
    pub unsafe fn new(key_mode: KeyMode, keyblob: &[u32], checksum: u32) -> Result<Self, Error> {
        let config = KeyConfig::new(key_mode);
        let keyblob_length = config.keyblob_length()?;
        Error::user(Code::InvalidLength).check(4 * keyblob.len() == keyblob_length)?;
        Ok(BlindedKey { config, keyblob_length, keyblob: keyblob.as_ptr() as *mut u32, checksum })
    }

    pub fn keyblob(&self) -> &[u32] {
        unsafe { core::slice::from_raw_parts(self.keyblob, self.keyblob_length / 4) }
    }

    #[cfg(feature = "test-vendor")]
    pub fn checksum(&self) -> u32 {
        unsafe { otcrypto_integrity_blinded_checksum(self) }
    }

    pub fn wrap(&self, kek: &BlindedKey, wrapped: &mut [u32]) -> Result<(), Error> {
        unwrap_status(unsafe { otcrypto_key_wrap(self, kek, &mut wrapped.into()) })?;
        Ok(())
    }

    pub fn unwrap(
        key_mode: KeyMode, wrapped: &[u32], kek: &BlindedKey, keyblob: &mut [u32],
    ) -> Result<u32, Error> {
        let config = KeyConfig::new(key_mode);
        let keyblob_length = config.keyblob_length()?;
        Error::user(Code::InvalidLength).check(4 * keyblob.len() == keyblob_length)?;
        let mut unwrapped =
            BlindedKey { config, keyblob_length, keyblob: keyblob.as_mut_ptr(), checksum: 0 };
        let mut success = hardened_bool::FALSE;
        let status =
            unsafe { otcrypto_key_unwrap(&wrapped.into(), kek, &mut success, &mut unwrapped) };
        let result: Result<u32, Error> = try {
            unwrap_status(status)?;
            Error::user(Code::InvalidArgument).check(success == hardened_bool::TRUE)?;
            Error::user(Code::InvalidArgument).check(unwrapped.config == config)?;
            Error::user(Code::InvalidArgument).check(unwrapped.keyblob_length == keyblob_length)?;
            unwrapped.checksum
        };
        if result.is_err() {
            memshred(keyblob);
        }
        result
    }

    fn layout(keyblob_length: usize) -> Result<Layout, Error> {
        Error::user(Code::InvalidLength)
            .check(keyblob_length > 0 && keyblob_length.is_multiple_of(4))?;
        Layout::from_size_align(keyblob_length, 4).map_err(|_| Error::user(Code::InvalidArgument))
    }
}

#[repr(C)]
pub struct OwnedBlindedKey(pub BlindedKey);

impl Drop for OwnedBlindedKey {
    fn drop(&mut self) {
        unsafe { hardened_memshred(self.0.keyblob, self.0.keyblob_length / 4) };
        let ptr = self.0.keyblob as *mut u8;
        let layout = BlindedKey::layout(self.0.keyblob_length).unwrap();
        unsafe { dealloc(ptr, layout) };
    }
}

impl OwnedBlindedKey {
    pub fn new(key_mode: KeyMode) -> Result<Self, Error> {
        Self::new_config(KeyConfig::new(key_mode))
    }

    pub fn new_config(config: KeyConfig) -> Result<Self, Error> {
        let keyblob_length = config.keyblob_length()?;
        let keyblob = unsafe { alloc(BlindedKey::layout(keyblob_length)?) as *mut u32 };
        Error::world(Code::NotEnough).check(!keyblob.is_null())?;
        Ok(OwnedBlindedKey(BlindedKey { config, keyblob_length, keyblob, checksum: 0 }))
    }

    pub fn hw_backed(key_mode: KeyMode, version: u32, salt: &[u32; 8]) -> Result<Self, Error> {
        let mut key = Self::new_config(KeyConfig::new_hw_backed(key_mode))?;
        unwrap_status(unsafe { otcrypto_hw_backed_key(version, salt.as_ptr(), &mut key.0) })?;
        Ok(key)
    }

    pub fn import(
        config: KeyConfig, share0: ConstWord32Buf, share1: ConstWord32Buf,
    ) -> Result<Self, Error> {
        let keyblob_length = 4 * (share0.len + share1.len);
        let keyblob = unsafe { alloc(BlindedKey::layout(keyblob_length)?) as *mut u32 };
        Error::world(Code::NotEnough).check(!keyblob.is_null())?;
        let mut key = OwnedBlindedKey(BlindedKey { config, keyblob_length, keyblob, checksum: 0 });
        let status = unsafe { otcrypto_import_blinded_key(&share0, &share1, &mut key.0) };
        unwrap_status(status)?;
        Ok(key)
    }
}

pub fn memshred(buffer: &mut [u32]) {
    unsafe { hardened_memshred(buffer.as_mut_ptr(), buffer.len()) }
}

unsafe extern "C" {
    fn hardened_memshred(dest: *mut u32, word_len: usize);
    fn otcrypto_hw_backed_key(version: u32, salt: *const u32, key: *mut BlindedKey) -> i32;
    fn otcrypto_key_wrap(
        key_to_wrap: *const BlindedKey, key_kek: *const BlindedKey, wrapped_key: *mut Word32Buf,
    ) -> i32;
    fn otcrypto_key_unwrap(
        wrapped_key: *const ConstWord32Buf, key_kek: *const BlindedKey, success: *mut i32,
        unwrapped_key: *mut BlindedKey,
    ) -> i32;
    fn otcrypto_import_blinded_key(
        share0: *const ConstWord32Buf, share1: *const ConstWord32Buf, key: *mut BlindedKey,
    ) -> i32;
    fn otcrypto_integrity_unblinded_checksum(key: *const UnblindedKey) -> u32;
    #[cfg(feature = "test-vendor")]
    fn otcrypto_integrity_blinded_checksum(key: *const BlindedKey) -> u32;
    fn otcrypto_make_byte_buf(data: *mut u8, len: usize) -> ByteBuf;
    fn otcrypto_make_const_byte_buf(data: *const u8, len: usize) -> ConstByteBuf;
    fn otcrypto_make_word32_buf(data: *mut u32, len: usize) -> Word32Buf;
    fn otcrypto_make_const_word32_buf(data: *const u32, len: usize) -> ConstWord32Buf;
}
