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
use wasefire_board_api::crypto::ecdsa::Api;
use wasefire_error::{Code, Error};

use crate::board::crypto::{Words, memshred, try_from_bytes, try_from_bytes_mut};
use crate::crypto::common::{
    BlindedKey, EccKeyMode, KeyMode, OwnedBlindedKey, OwnedUnblindedKey, UnblindedKey,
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
    type Digest: Words;
    type Key: Words;
    type Keyblob: Words;
    fn keygen() -> Result<(OwnedBlindedKey, OwnedUnblindedKey), Error>;
    fn sign(private: &BlindedKey, digest: &[u32], signature: &mut [u32]) -> Result<(), Error>;
    fn verify(public: &UnblindedKey, digest: &[u32], signature: &[u32]) -> Result<bool, Error>;
}

impl Curve<32> for P256Curve {
    const MODE: EccKeyMode = EccKeyMode::EcdsaP256;
    type Digest = [u32; 8];
    type Key = [u32; 16];
    type Keyblob = [u32; 20];

    fn keygen() -> Result<(OwnedBlindedKey, OwnedUnblindedKey), Error> {
        p256::ecdsa_keygen()
    }

    fn sign(private: &BlindedKey, digest: &[u32], signature: &mut [u32]) -> Result<(), Error> {
        p256::ecdsa_sign(private, digest, signature)
    }

    fn verify(public: &UnblindedKey, digest: &[u32], signature: &[u32]) -> Result<bool, Error> {
        p256::ecdsa_verify(public, digest, signature)
    }
}

impl Curve<48> for P384Curve {
    const MODE: EccKeyMode = EccKeyMode::EcdsaP384;
    type Digest = [u32; 12];
    type Key = [u32; 24];
    type Keyblob = [u32; 28];

    fn keygen() -> Result<(OwnedBlindedKey, OwnedUnblindedKey), Error> {
        p384::ecdsa_keygen()
    }

    fn sign(private: &BlindedKey, digest: &[u32], signature: &mut [u32]) -> Result<(), Error> {
        p384::ecdsa_sign(private, digest, signature)
    }

    fn verify(public: &UnblindedKey, digest: &[u32], signature: &[u32]) -> Result<bool, Error> {
        p384::ecdsa_verify(public, digest, signature)
    }
}

impl<C> Supported for Impl<C> {}

impl<C: Curve<N>, const N: usize> Api<N> for Impl<C> {
    const PRIVATE: Layout = Layout::new::<Private<C::Keyblob, C::Key>>();
    const PUBLIC: Layout = Layout::new::<Public<C::Key>>();
    // TODO: We should use key wrapping once we figure out which key encryption key to use.
    const WRAPPED: usize = core::mem::size_of::<Private<C::Keyblob, C::Key>>();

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

    fn sign(
        private: &[u8], digest: &[u8; N], r: &mut [u8; N], s: &mut [u8; N],
    ) -> Result<(), Error> {
        let private = try_from_bytes::<Private<C::Keyblob, C::Key>>(private)?;
        let digest = align_digest::<C::Digest>(digest);
        let mut signature = C::Key::ZERO;
        let private = unsafe { private.borrow(C::MODE) }?;
        C::sign(&private, digest.as_ref(), signature.as_mut())?;
        let signature = bytemuck::bytes_of_mut(&mut signature);
        signature.reverse();
        s.copy_from_slice(&signature[.. N]);
        r.copy_from_slice(&signature[N ..]);
        Ok(())
    }

    fn verify(public: &[u8], digest: &[u8; N], r: &[u8; N], s: &[u8; N]) -> Result<bool, Error> {
        let public = try_from_bytes::<Public<C::Key>>(public)?;
        let digest = align_digest::<C::Digest>(digest);
        let mut signature = C::Key::ZERO;
        let sig = bytemuck::bytes_of_mut(&mut signature);
        sig[.. N].copy_from_slice(s);
        sig[N ..].copy_from_slice(r);
        sig.reverse();
        let public = unsafe { public.borrow(C::MODE) }?;
        C::verify(&public, digest.as_ref(), signature.as_ref())
    }

    fn drop_private(private: &mut [u8]) -> Result<(), Error> {
        let private = try_from_bytes_mut::<Private<C::Keyblob, C::Key>>(private)?;
        memshred(private.keyblob.as_mut());
        Ok(())
    }

    fn export_private(private: &[u8], wrapped: &mut [u8]) -> Result<(), Error> {
        if private.len() != wrapped.len() {
            return Err(Error::user(Code::InvalidLength));
        }
        wrapped.copy_from_slice(private);
        Ok(())
    }

    fn import_private(wrapped: &[u8], private: &mut [u8]) -> Result<(), Error> {
        if private.len() != wrapped.len() {
            return Err(Error::user(Code::InvalidLength));
        }
        private.copy_from_slice(wrapped);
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

fn align_digest<D: Words>(input: &[u8]) -> D {
    let mut output = D::ZERO;
    bytemuck::bytes_of_mut(&mut output).copy_from_slice(input);
    output
}
