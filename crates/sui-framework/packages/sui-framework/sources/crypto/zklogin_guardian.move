// Copyright (c) Mysten Labs, Inc.
// SPDX-License-Identifier: Apache-2.0

/// Registry of enclave signing keys authorized to act as zkLogin guardians.
module sui::zklogin_guardian;

use sui::clock::Clock;
use sui::derived_object;
use sui::dynamic_field;
use sui::event;
use sui::nitro_attestation;

const ENotOperator: u64 = 0;
const EUnexpectedPcrs: u64 = 1;
const EUnexpectedPublicKey: u64 = 2;
const EKeyAlreadyRegistered: u64 = 3;
const EKeyNotRegistered: u64 = 4;
const EInvalidParent: u64 = 5;
const EGuardianNotEnabled: u64 = 6;
const EWrongInnerVersion: u64 = 7;
const ETooManyEnclaveKeys: u64 = 8;

const MAX_KEYS: u64 = 8;
const CURRENT_VERSION: u64 = 1;

/// Singleton shared registry on each network with a zkLogin guardian policy.
/// Its object ID is derived from the Sui system state's UID (0x5).
/// The version selects the dynamic field containing the active key set.
public struct ZkLoginGuardianState has key {
    id: UID,
    version: u64,
}

public struct ZkLoginGuardianStateV1 has store {
    /// Eight fixed slots indexed from 0 to 7. Removing a key leaves other indices unchanged.
    active_enclave_public_keys: vector<Option<vector<u8>>>,
}

public struct GuardianStateKey() has copy, drop, store;

/// Emitted when an enclave signing key becomes active.
public struct EnclaveKeyRegistered has copy, drop {
    key_index: u8,
    public_key: vector<u8>,
}

/// Emitted when an enclave signing key is removed from the active set.
public struct EnclaveKeyRemoved has copy, drop {
    key_index: u8,
    public_key: vector<u8>,
}

/// Creates the shared registry once on networks with a guardian policy.
/// This function is public so the system package at 0x3 can call it.
/// Only the Sui system state UID (0x5) can serve as the parent.
public fun create(system_state_id: &mut UID) {
    assert!(system_state_id.to_address() == @0x5, EInvalidParent);
    let (operator, approved_pcrs) = operator_policy();
    assert!(operator.is_some() && !approved_pcrs.is_empty(), EGuardianNotEnabled);
    let mut state = ZkLoginGuardianState {
        id: derived_object::claim(system_state_id, GuardianStateKey()),
        version: CURRENT_VERSION,
    };
    dynamic_field::add(
        &mut state.id,
        CURRENT_VERSION,
        ZkLoginGuardianStateV1 {
            active_enclave_public_keys: vector::tabulate!(MAX_KEYS, |_| option::none()),
        },
    );
    transfer::share_object(state);
}

/// Registers an attested enclave key in the lowest vacant slot and emits its index.
/// The operator authorizes the key and its attestation by signing the enclosing transaction.
entry fun register(
    state: &mut ZkLoginGuardianState,
    attestation: vector<u8>,
    clock: &Clock,
    ctx: &TxContext,
) {
    let approved_pcrs = authorize_operator(ctx);
    let document = nitro_attestation::load_verified(attestation, clock);

    assert!(matches_pcrs(document.pcrs(), &approved_pcrs), EUnexpectedPcrs);

    let attested = document.public_key();
    assert!(attested.is_some(), EUnexpectedPublicKey);
    let public_key = *attested.borrow();
    let key_index = insert_key(&mut state.load_inner_mut().active_enclave_public_keys, public_key);
    event::emit(EnclaveKeyRegistered { key_index, public_key });
}

/// Only the operator can remove a key. PCR changes and new registrations leave it active.
/// Removal frees its slot immediately and leaves all other key indices unchanged.
/// The operator can register the same key again with a valid attestation.
entry fun remove(state: &mut ZkLoginGuardianState, public_key: vector<u8>, ctx: &TxContext) {
    let _ = authorize_operator(ctx);
    let keys = &mut state.load_inner_mut().active_enclave_public_keys;
    let (found, index) = keys.index_of(&option::some(public_key));
    assert!(found, EKeyNotRegistered);
    let public_key = keys[index].extract();
    event::emit(EnclaveKeyRemoved { key_index: index as u8, public_key });
}

/// Returns the configured operator and approved PCRs, or (none, []) if disabled.
native fun operator_policy(): (Option<address>, vector<nitro_attestation::PCREntry>);

fun authorize_operator(ctx: &TxContext): vector<nitro_attestation::PCREntry> {
    let (operator, approved_pcrs) = operator_policy();
    assert!(operator == option::some(ctx.sender()), ENotOperator);
    approved_pcrs
}

fun insert_key(keys: &mut vector<Option<vector<u8>>>, public_key: vector<u8>): u8 {
    assert!(!public_key.is_empty(), EUnexpectedPublicKey);
    assert!(!keys.contains(&option::some(public_key)), EKeyAlreadyRegistered);
    let index = keys.find_index!(|slot| slot.is_none()).destroy_or!(abort ETooManyEnclaveKeys);
    keys[index].fill(public_key);
    index as u8
}

fun load_inner_mut(self: &mut ZkLoginGuardianState): &mut ZkLoginGuardianStateV1 {
    assert!(self.version == CURRENT_VERSION, EWrongInnerVersion);
    dynamic_field::borrow_mut(&mut self.id, self.version)
}

fun matches_pcrs(
    pcrs: &vector<nitro_attestation::PCREntry>,
    expected: &vector<nitro_attestation::PCREntry>,
): bool {
    !expected.is_empty() && expected.all!(|entry| {
        pcrs.any!(|pcr| pcr.index() == entry.index() && pcr.value() == entry.value())
    })
}

#[test]
fun pcr_policy_matches_measurements_by_index() {
    let pcrs = vector[
        nitro_attestation::pcr_for_testing(0, b"first"),
        nitro_attestation::pcr_for_testing(4, b"extra"),
        nitro_attestation::pcr_for_testing(8, b"last"),
    ];
    let expected = vector[
        nitro_attestation::pcr_for_testing(8, b"last"),
        nitro_attestation::pcr_for_testing(0, b"first"),
    ];
    assert!(matches_pcrs(&pcrs, &expected));
    assert!(!matches_pcrs(&vector[], &expected));
    assert!(
        !matches_pcrs(
            &pcrs,
            &vector[
                nitro_attestation::pcr_for_testing(0, b"first"),
                nitro_attestation::pcr_for_testing(8, b"wrong"),
            ],
        ),
    );
    assert!(!matches_pcrs(&pcrs, &vector[nitro_attestation::pcr_for_testing(7, b"last")]));
    assert!(!matches_pcrs(&pcrs, &vector[nitro_attestation::pcr_for_testing(0, b"last")]));
    assert!(!matches_pcrs(&pcrs, &vector[]));
}

#[test]
fun reuse_lowest_vacant_slot() {
    let mut keys = vector::tabulate!(MAX_KEYS, |i| {
        option::some(vector[i as u8])
    });
    keys[7].extract();
    keys[1].extract();
    let replacement = b"replacement";
    assert!(insert_key(&mut keys, replacement) == 1);
    assert!(keys[0].contains(&vector[0u8]));
    assert!(keys[1].contains(&replacement));
    assert!(keys[2].contains(&vector[2u8]));
    assert!(keys[7].is_none());
    assert!(insert_key(&mut keys, b"last") == 7);
}

#[test, expected_failure(abort_code = ETooManyEnclaveKeys)]
fun reject_ninth_key() {
    let mut keys = vector::tabulate!(MAX_KEYS, |_| option::none());
    MAX_KEYS.do!(|i| {
        let key = vector[i as u8];
        assert!(insert_key(&mut keys, key) == (i as u8));
    });
    insert_key(&mut keys, b"ninth");
}

#[test, expected_failure(abort_code = EUnexpectedPublicKey)]
fun reject_empty_key() {
    let mut keys = vector[option::none()];
    insert_key(&mut keys, vector[]);
}

#[test, expected_failure(abort_code = EKeyAlreadyRegistered)]
fun reject_duplicate_key() {
    let mut keys = vector::tabulate!(MAX_KEYS, |_| option::none());
    assert!(insert_key(&mut keys, b"key") == 0);
    insert_key(&mut keys, b"key");
}

#[test, expected_failure(abort_code = EKeyAlreadyRegistered)]
fun reject_duplicate_after_removal() {
    let mut keys = vector[option::some(b"first"), option::some(b"second")];
    keys[0].extract();
    insert_key(&mut keys, b"second");
}
