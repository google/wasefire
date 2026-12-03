# Changelog

## 0.11.0-git

### Major

- Add `platform::Api::wipe_storage()` to wipe all persistent storage
- Replace `api-storage` feature with `api-store{,-fragment}`
- Replace `Api::Storage` and `Storage<B>` with `Api::Store` and `Store<B>`
- Remove `Singleton`
- Remove type parameter from `crypto::SoftwareP{256,384}Ecdsa`
- Bump `crypto-common` from 0.1.7 to 0.2.2 which affects `crypto` APIs

### Patch

- Use `defmt::Format` instead of `log::Debug2Format()` when possible
- Remove now stable `never_type` attribute
- Update dependencies

## 0.10.0

### Major

- Add `platform::Api::{running,opposite}_info()` to return platform side information
- Remove `platform::Api::{running,opposite}_version()` in favor of `{running,opposite}_info()`
- Add `fingerprint::Api::{enable,disable}()` for finger detection

### Patch

- Update dependencies

## 0.9.0

### Major

- Remove the `api-radio-ble` feature and associated items
- Add `Event::Vendor` for vendor events
- Move `Api::syscall()` to `vendor::Api::syscall()` and add `applet::{Memory,Handlers}` parameters
- Remove `platform::update::Api` and change `platform::Api::Update` in favor of `transfer::Api`
- Remove `applet::Api::{start,write,finish}()` in favor of `applet::Api::Install`
- Change `usb::ctap::Ctap::tick()` to take whether the class may have data available
- Add `gpio::Api::{enable,disable}` and `Event::Gpio` for GPIO event support
- Change `crypto::Hash` bound from `FixedOutputReset` to `FixedOutput`
- Rename `platform::Api::version()` to `platform::Api::running_version()`
- Remove `platform::update::Api::metadata()` which is a vendor-specific functionality

### Minor

- Add `vendor::Api` for vendor syscalls and events
- Add `Trap` and `Failure` to complete `Error` for applet failures
- Add `applet::{Memory{,Ext},Handlers}` to abstract over the applet memory and handlers
- Add `applet::Api::Install` for applet install and uninstall
- Add `transfer::Api` as a common API for `applet::Api::Install` and `platform::Api::Update`
- Add `Api::Fingerprint` for fingerprint matchers and sensors
- Add `crypto::Ed25519` for Ed25519
- Add `crypto::CryptoRng` as a helper to implement `rand_core::CryptoRngCore` using `rng::Api` for
  `software-crypto-p{256,384}-ecdsa`
- Add `crypto::GlobalError` as a helper to implement `crypto::WithError`
- Add `crypto::P{256,384}{Ecdsa,Ecdh}` for ECDSA and ECDH for P-256 and P-384
- Add `gpio::Event` for GPIO event support
- Add `platform::usb_device()` to create a Wasefire USB device from a USB bus
- Add `platform::Api::running_side()` and `platform::Api::opposite_version()`
- Add `Api::Clock` for monotonic wall-time
- Add `crypto::Api::Aes256Cbc` for AES-256-CBC
- Add `usb::Api::Ctap` for CTAP HID
- Use Rust edition 2024

### Patch

- Add tests for software-crypto
- Remove useless feature dependencies
- Fix lints
- Enable `api-crypto-sha{256,384}` when `api-crypto-hmac-sha{256,384}` is enabled
- Update dependencies

## 0.8.0

### Major

- Remove `platform::protocol::Api::disable()` in favor of locking
- Add `Api::Applet` as a required API for simple applet management
- Remove `debug::Api::exit()`
- Remove `api-platform{,-protocol,-update}` features making those APIs required
- (Only when `api-platform-protocol` is used) Change `platform::protocol::Api::{enable,disable}()`
  to also control whether requests are accepted
- (Only when `api-storage` is used) The reexported `wasefire-store::Storage` now uses
  `wasefire-error` for errors

### Minor

- Add `usb::serial::Serial::{read,write,flush,enable,disable}()` to bypass `HasSerial`
- Implement `defmt::Format` for `Event` when `defmt` is enabled

### Patch

- Fix documentation of `crypto::aead::Api`
- Use `derive-where` instead of `derivative`
- Update dependencies
- Remove workaround lint false positive

## 0.7.0

### Major

- Add `platform::protocol::Api::vendor()` for vendor platform RPCs
- Change `platform::version()` to return `Cow` and add `platform::serial()`
- Change `Id::new` to return `Result` instead of `Option`
- Change `crypto::{Hash,Hmac}` to depend on `crypto::WithError`

### Minor

- Add `platform::Api::Protocol` for the platform protocol and its `api-platform-protocol` feature
- Add `crypto::{HashApi,HmacApi}` helpers for `crypto::{Hash,Hmac}`
- Add `crypto::NoError` helper for `crypto::WithError`
- Add `crypto::WithError` to add error support to RustCrypto (fix #176)

### Patch

- Publish LICENSE file
- Use common Wasefire lints and make most dependencies optional
- Change `Id::new()` to return `OutOfBounds` error instead of `InvalidArgument`
- Update dependencies
- Document all public API

## 0.6.0

### Major

- Add `gpio::Api::last_write()` for stateful output GPIOs
- Add `uart::Api` functions to start, stop, and set the baudrate
- Remove `Unsupported` and `UnsupportedCrypto` implementations
- Change `syscall` return type to `Option<Result<u31, Error>>`
- Add API features (disabled by default)
- Add `Event::Impossible` to always mention the type parameter `B`
- Update `platform::update::Api` to return `Error` instead of `usize`
- Replace `Error` type with `wasefire-error`
- Add `Api::Gpio` for low-level GPIOs
- Add `platform::Api::version()`
- Add `Api::Radio` for radio APIs
- Add `radio::Api::Ble` for Bluetooth Low Energy
- Add `platform::Api::Update` (fix #47)
- Add `Api::Platform` with `platform::Api::reboot()` function
- Require the APIs to be `Send` and the top-level API to be `'static` too

### Minor

- Add `platform::version_helper()` to help implement `platform::Api::version()`
- Add `crypto::Software*` and `debug::Impl` implementations
- Remove unstable `software-crypto` feature

### Patch

- Clarify conditions when serial events trigger
- Fix lints
- Update dependencies
- Use `logger` alias instead of `log` for `wasefire-logger` crate

## 0.5.0

### Major

- Add `Api::Uart` for UARTs

### Minor

- Add `debug::println()` with default implementation
- Add optional `Api::syscall()` method

### Patch

- Move `Support` bound inside the APIs in `crypto`
- Fix software crypto support to be transitive
- Update dependencies

## 0.4.0

### Major

- Add `debug::time()` and `debug::MAX_TIME` for simple performance measurement
- Make the tag length configurable for `crypto::aead::Api`
- Change crypto API to mention `Keysize`, `BlockSize`, and `OutputSize`

### Minor

- Add `UnsupportedCrypto` for partially implemented crypto

### Patch

- Fix clippy lints
- Update dependencies
- Fix `WithSerial` helper to flush all data

## 0.3.0

### Major

- Change API to assume a global state
- Add ECDH and ECDSA support for P256 and P384
- Add the `Types` trait for `Api` associated types
- Add SHA-256, SHA-384, and HMAC support in crypto
- Rename AES-128-CCM and AES-256-GCM types
- Support in-place AES-256-GCM

### Minor

- Add `software-crypto*` features

## 0.2.0

### Major

- Add `Unimplemented` and `Unsupported` interface implementations
- Use composition intead of trait inheritance
- Add `is_supported` to crypto APIs
- Add AES-256-GCM support
- Add `debug::exit()`

### Patch

- Add missing `defmt` dependency for trace and debug levels
- Update dependencies

## 0.1.2

### Patch

- Update wasefire-logger version

## 0.1.1

### Patch

- Build `docs.rs` with `std` feature

## 0.1.0

<!-- Increment to skip CHANGELOG.md test: 14 -->
