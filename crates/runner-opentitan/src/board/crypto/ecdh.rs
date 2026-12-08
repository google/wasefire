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

use core::alloc::Layout;

use wasefire_board_api::Supported;
use wasefire_board_api::crypto::ecdh::Api;
use wasefire_error::Error;

use crate::board::crypto::{Words, memshred, try_from_bytes, try_from_bytes_mut};
use crate::crypto::common::{
    BlindedKey, EccKeyMode, HmacKeyMode, KeyConfig, KeyMode, OwnedBlindedKey, OwnedUnblindedKey,
    UnblindedKey,
};
use crate::crypto::{p256, p384};

pub type P256 = Impl<P256Curve>;
pub type P384 = Impl<P384Curve>;

pub struct Impl<C> {
    _never: !,
    _curve: C,
}

pub enum P256Curve {}
pub enum P384Curve {}

pub trait Curve<const N: usize>: Send {
    const MODE: EccKeyMode;
    type Key: Words;
    type Keyblob: Words;
    fn keygen() -> Result<(OwnedBlindedKey, OwnedUnblindedKey), Error>;
    fn ecdh(
        private: &BlindedKey, public: &UnblindedKey, config: KeyConfig,
    ) -> Result<OwnedBlindedKey, Error>;
}

impl Curve<32> for P256Curve {
    const MODE: EccKeyMode = EccKeyMode::EcdhP256;
    type Key = [u32; 16];
    type Keyblob = [u32; 20];

    fn keygen() -> Result<(OwnedBlindedKey, OwnedUnblindedKey), Error> {
        p256::ecdh_keygen()
    }

    fn ecdh(
        private: &BlindedKey, public: &UnblindedKey, config: KeyConfig,
    ) -> Result<OwnedBlindedKey, Error> {
        p256::ecdh(private, public, config)
    }
}

impl Curve<48> for P384Curve {
    const MODE: EccKeyMode = EccKeyMode::EcdhP384;
    type Key = [u32; 24];
    type Keyblob = [u32; 28];

    fn keygen() -> Result<(OwnedBlindedKey, OwnedUnblindedKey), Error> {
        p384::ecdh_keygen()
    }

    fn ecdh(
        private: &BlindedKey, public: &UnblindedKey, config: KeyConfig,
    ) -> Result<OwnedBlindedKey, Error> {
        p384::ecdh(private, public, config)
    }
}

impl<C> Supported for Impl<C> {}

impl<C: Curve<N>, const N: usize> Api<N> for Impl<C> {
    const PRIVATE: Layout = Layout::new::<Private<C::Keyblob, C::Key>>();
    const PUBLIC: Layout = Layout::new::<Public<C::Key>>();
    const SHARED: Layout = Layout::new::<Shared<C::Key>>();

    fn generate(private: &mut [u8]) -> Result<(), Error> {
        let private = try_from_bytes_mut::<Private<C::Keyblob, C::Key>>(private)?;
        let (privkey, pubkey) = C::keygen()?;
        private.keyblob.as_mut().copy_from_slice(privkey.0.keyblob());
        private.checksum = privkey.0.checksum;
        private.public.key.as_mut().copy_from_slice(pubkey.0.key());
        private.public.checksum = pubkey.0.checksum;
        Ok(())
    }

    fn public(private: &[u8], public: &mut [u8]) -> Result<(), Error> {
        let private = try_from_bytes::<Private<C::Keyblob, C::Key>>(private)?;
        let public = try_from_bytes_mut::<Public<C::Key>>(public)?;
        *public = private.public;
        Ok(())
    }

    fn shared(private: &[u8], public: &[u8], shared: &mut [u8]) -> Result<(), Error> {
        let private = try_from_bytes::<Private<C::Keyblob, C::Key>>(private)?;
        let public = try_from_bytes::<Public<C::Key>>(public)?;
        let shared = try_from_bytes_mut::<Shared<C::Key>>(shared)?;
        let private = unsafe { private.borrow(C::MODE) }?;
        let public = unsafe { public.borrow(C::MODE) }?;
        // We want a symmetric key of N bytes (x-coordinate only). The actual key mode doesn't
        // matter (at least for now), so we just use HMAC-SHA-256 since we already have it defined.
        let config = KeyConfig::new_with_length(KeyMode::Hmac(HmacKeyMode::Sha256), N);
        let secret = C::ecdh(&private, &public, config)?;
        shared.keyblob.as_mut().copy_from_slice(secret.0.keyblob());
        shared.checksum = secret.0.checksum;
        Ok(())
    }

    fn drop_private(private: &mut [u8]) -> Result<(), Error> {
        let private = try_from_bytes_mut::<Private<C::Keyblob, C::Key>>(private)?;
        memshred(private.keyblob.as_mut());
        Ok(())
    }

    fn drop_shared(shared: &mut [u8]) -> Result<(), Error> {
        let shared = try_from_bytes_mut::<Shared<C::Key>>(shared)?;
        memshred(shared.keyblob.as_mut());
        Ok(())
    }

    fn export_public(public: &[u8], x: &mut [u8; N], y: &mut [u8; N]) -> Result<(), Error> {
        let public = try_from_bytes::<Public<C::Key>>(public)?;
        let key = bytemuck::bytes_of(&public.key);
        x.copy_from_slice(&key[.. N]);
        y.copy_from_slice(&key[N ..]);
        x.reverse();
        y.reverse();
        Ok(())
    }

    fn import_public(x: &[u8; N], y: &[u8; N], public: &mut [u8]) -> Result<(), Error> {
        let public = try_from_bytes_mut::<Public<C::Key>>(public)?;
        let key = bytemuck::bytes_of_mut(&mut public.key);
        key[.. N].copy_from_slice(y);
        key[N ..].copy_from_slice(x);
        key.reverse();
        public.checksum = unsafe { public.borrow(C::MODE)? }.checksum();
        Ok(())
    }

    fn export_shared(shared: &[u8], x: &mut [u8; N]) -> Result<(), Error> {
        let shared = try_from_bytes::<Shared<C::Key>>(shared)?;
        let keyblob = bytemuck::bytes_of(&shared.keyblob);
        let (share0, share1) = keyblob.split_at(N);
        for (x, (s0, s1)) in x.iter_mut().zip(share0.iter().zip(share1.iter())) {
            *x = s0 ^ s1;
        }
        x.reverse();
        Ok(())
    }
}

#[cfg(feature = "test-vendor")]
pub fn syscall(
    memory: impl wasefire_board_api::applet::Memory, x: u32, y: u32, z: u32,
) -> Result<u32, wasefire_board_api::Failure> {
    fn update_checksum<C: Curve<N>, const N: usize>(
        memory: impl wasefire_board_api::applet::Memory, ptr: u32,
    ) -> Result<u32, wasefire_board_api::Failure> {
        let key =
            memory.get_mut(ptr, core::mem::size_of::<Private<C::Keyblob, C::Key>>() as u32)?;
        let key = try_from_bytes_mut::<Private<C::Keyblob, C::Key>>(key)?;
        key.checksum = unsafe { key.borrow(C::MODE)? }.checksum();
        let key = &mut key.public;
        key.checksum = unsafe { key.borrow(C::MODE)? }.checksum();
        Ok(0)
    }
    match (x, y, z) {
        // Update checksum of private key.
        (1, ptr, 32) => update_checksum::<P256Curve, _>(memory, ptr),
        (1, ptr, 48) => update_checksum::<P384Curve, _>(memory, ptr),
        _ => Err(wasefire_board_api::Failure::TRAP),
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Public<K> {
    key: K,
    checksum: u32,
}

// SAFETY: Public<K> is #[repr(C)] with K: Words (Pod, align 4) and u32.
unsafe impl<K: Words> bytemuck::Zeroable for Public<K> {}
unsafe impl<K: Words> bytemuck::Pod for Public<K> {}

#[derive(Clone, Copy)]
#[repr(C)]
struct Private<B, K> {
    keyblob: B,
    checksum: u32,
    // TODO: Remove once cryptolib provides a function to recover the public key of a private key.
    public: Public<K>,
}

// SAFETY: Private<B, K> is #[repr(C)] with B: Words (Pod, align 4), u32, and Public<K>.
unsafe impl<B: Words, K: Words> bytemuck::Zeroable for Private<B, K> {}
unsafe impl<B: Words, K: Words> bytemuck::Pod for Private<B, K> {}

#[derive(Clone, Copy)]
#[repr(C)]
struct Shared<K> {
    keyblob: K,
    checksum: u32,
}

// SAFETY: Shared<K> is #[repr(C)] with K: Words (Pod, align 4) and u32.
unsafe impl<K: Words> bytemuck::Zeroable for Shared<K> {}
unsafe impl<K: Words> bytemuck::Pod for Shared<K> {}

impl<K: Words> Public<K> {
    unsafe fn borrow(&self, mode: EccKeyMode) -> Result<UnblindedKey, Error> {
        unsafe { UnblindedKey::new(KeyMode::Ecc(mode), self.key.as_ref(), self.checksum) }
    }
}

impl<B: Words, K: Words> Private<B, K> {
    unsafe fn borrow(&self, mode: EccKeyMode) -> Result<BlindedKey, Error> {
        unsafe { BlindedKey::new(KeyMode::Ecc(mode), self.keyblob.as_ref(), self.checksum) }
    }
}
