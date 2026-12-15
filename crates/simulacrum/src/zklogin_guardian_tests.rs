// Copyright (c) Mysten Labs, Inc.
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use fastcrypto::encoding::{Encoding, Hex};
use fastcrypto::traits::KeyPair;
use move_core_types::identifier::Identifier;
use rand::{SeedableRng, rngs::StdRng};
use sui_protocol_config::{Chain, ZkLoginGuardianPolicy};
use sui_types::crypto::{deterministic_random_account_key, get_key_pair_from_rng};
use sui_types::execution_status::ExecutionErrorKind;
use sui_types::nitro_attestation::parse_nitro_attestation;
use sui_types::transaction::{CallArg, ObjectArg, SharedObjectMutability};
use sui_types::{SUI_FRAMEWORK_PACKAGE_ID, SUI_SYSTEM_PACKAGE_ID};

use super::*;

type PcrMeasurements = Vec<(u8, Vec<u8>)>;

const NITRO_ATTESTATION_NO_PUBLIC_KEY: &str =
    include_str!("../../sui-types/src/unit_tests/nitro_attestation_no_public_key.hex");
const NITRO_ATTESTATION_PCR16: &str =
    include_str!("../../sui-types/src/unit_tests/nitro_attestation_pcr16.hex");
// This signed document comes from the framework's Nitro attestation test.
const WEATHER_ENCLAVE_ATTESTATION: &str = include_str!("weather_enclave_attestation.hex");
const WEATHER_ENCLAVE_CLOCK_MS: u64 = 1_747_071_568_899;
const PCR16_CLOCK_MS: u64 = 1_762_795_380_000;

#[test]
fn zklogin_guardian_creation_requires_a_network_policy() {
    let (sender, key) = deterministic_random_account_key();
    let mut sim = setup_sim(&[sender], PCR16_CLOCK_MS);
    for chain in [Chain::Unknown, Chain::Mainnet, Chain::Testnet] {
        let config = ProtocolConfig::get_for_version(ProtocolVersion::new(147), chain);
        sim.epoch_state.set_protocol_config_for_testing(config);
        let effects = create_registry(&mut sim, &key);
        assert_guardian_abort(&effects, "create", 6);
        assert!(effects.created().is_empty());
    }

    set_policy(&mut sim, sender, vec![]);
    let empty_pcrs = create_registry(&mut sim, &key);
    assert_guardian_abort(&empty_pcrs, "create", 6);
    assert!(empty_pcrs.created().is_empty());
}

#[test]
fn zklogin_guardian_register_and_remove() {
    let (operator, key) = deterministic_random_account_key();
    let (attestation, pcrs, public_key) = load_attestation(NITRO_ATTESTATION_PCR16, [0, 1, 16]);
    let public_key = public_key.unwrap();
    let (mut sim, registry) = setup_registry(&key, &[operator], PCR16_CLOCK_MS);
    set_policy(&mut sim, operator, pcrs);
    let remove_args = removal_args(registry, &public_key);
    let missing = call_guardian(&mut sim, &key, "remove", remove_args.clone());
    assert_guardian_abort(&missing, "remove", 4);

    let args = registration_args(registry, &attestation);
    let registered = call_guardian(&mut sim, &key, "register", args.clone());
    assert_guardian_event(&sim, &registered, "EnclaveKeyRegistered", 0, &public_key);
    let duplicate = call_guardian(&mut sim, &key, "register", args.clone());
    assert_guardian_abort(&duplicate, "insert_key", 3);

    let removed = call_guardian(&mut sim, &key, "remove", remove_args.clone());
    assert_guardian_event(&sim, &removed, "EnclaveKeyRemoved", 0, &public_key);
    let removed = call_guardian(&mut sim, &key, "remove", remove_args);
    assert_guardian_abort(&removed, "remove", 4);
    call_guardian(&mut sim, &key, "register", args)
        .status()
        .unwrap();
    assert_eq!(
        active_enclave_keys(&sim, registry),
        expected_keys(&[(0, &public_key)])
    );
}

#[test]
fn zklogin_guardian_disabled_policy_rejects_register_and_remove() {
    let (operator, key) = deterministic_random_account_key();
    let (attestation, pcrs, public_key) = load_attestation(NITRO_ATTESTATION_PCR16, [0, 1, 16]);
    let public_key = public_key.unwrap();
    let (mut sim, registry) = setup_registry(&key, &[operator], PCR16_CLOCK_MS);
    let register_args = registration_args(registry, &attestation);
    let remove_args = removal_args(registry, &public_key);
    set_policy(&mut sim, operator, pcrs);
    call_guardian(&mut sim, &key, "register", register_args.clone())
        .status()
        .unwrap();

    clear_policy(&mut sim);
    let register_disabled = call_guardian(&mut sim, &key, "register", register_args);
    assert_guardian_abort(&register_disabled, "authorize_operator", 0);
    let remove_disabled = call_guardian(&mut sim, &key, "remove", remove_args);
    assert_guardian_abort(&remove_disabled, "authorize_operator", 0);
    assert_eq!(
        active_enclave_keys(&sim, registry),
        expected_keys(&[(0, &public_key)])
    );
}

#[test]
fn zklogin_guardian_rejects_invalid_and_expired_attestations() {
    let (operator, key) = deterministic_random_account_key();
    let (attestation, pcrs, _) = load_attestation(NITRO_ATTESTATION_PCR16, [0, 1, 16]);
    let (mut sim, registry) = setup_registry(&key, &[operator], WEATHER_ENCLAVE_CLOCK_MS);
    set_policy(&mut sim, operator, pcrs);

    let malformed = call_guardian(
        &mut sim,
        &key,
        "register",
        registration_args(registry, b"not-cose-sign1"),
    );
    assert_move_abort(
        &malformed,
        "nitro_attestation",
        "load_nitro_attestation_internal",
        1,
    );

    let wrong_clock = call_guardian(
        &mut sim,
        &key,
        "register",
        registration_args(registry, &attestation),
    );
    assert_move_abort(
        &wrong_clock,
        "nitro_attestation",
        "load_nitro_attestation_internal",
        2,
    );
    assert_eq!(active_enclave_keys(&sim, registry), expected_keys(&[]));
}

#[test]
fn zklogin_guardian_operator_rotation() {
    let (old_operator, old_key) = deterministic_random_account_key();
    let (new_operator, new_key) = get_key_pair_from_rng(&mut StdRng::seed_from_u64(1));
    let (attestation, pcrs, public_key) = load_attestation(NITRO_ATTESTATION_PCR16, [0, 1, 16]);
    let public_key = public_key.unwrap();
    let (mut sim, registry) =
        setup_registry(&old_key, &[old_operator, new_operator], PCR16_CLOCK_MS);
    let register_args = registration_args(registry, &attestation);
    let remove_args = removal_args(registry, &public_key);
    set_policy(&mut sim, old_operator, pcrs.clone());
    call_guardian(&mut sim, &old_key, "register", register_args.clone())
        .status()
        .unwrap();

    set_policy(&mut sim, new_operator, pcrs);
    let old_register = call_guardian(&mut sim, &old_key, "register", register_args.clone());
    assert_guardian_abort(&old_register, "authorize_operator", 0);
    let old_remove = call_guardian(&mut sim, &old_key, "remove", remove_args.clone());
    assert_guardian_abort(&old_remove, "authorize_operator", 0);

    let removed = call_guardian(&mut sim, &new_key, "remove", remove_args);
    assert_guardian_event(&sim, &removed, "EnclaveKeyRemoved", 0, &public_key);
    let registered = call_guardian(&mut sim, &new_key, "register", register_args);
    assert_guardian_event(&sim, &registered, "EnclaveKeyRegistered", 0, &public_key);
}

#[test]
fn zklogin_guardian_requires_attested_public_key() {
    let (operator, key) = deterministic_random_account_key();
    let (attestation, pcrs, public_key) =
        load_attestation(NITRO_ATTESTATION_NO_PUBLIC_KEY, [0, 1, 2]);
    assert!(public_key.is_none());
    let (mut sim, registry) = setup_registry(&key, &[operator], 1_731_627_987_382);
    set_policy(&mut sim, operator, pcrs);
    let rejected = call_guardian(
        &mut sim,
        &key,
        "register",
        registration_args(registry, &attestation),
    );
    assert_guardian_abort(&rejected, "register", 2);

    assert_eq!(active_enclave_keys(&sim, registry), expected_keys(&[]));
}

#[test]
fn zklogin_guardian_pcr_rotation_preserves_registered_keys_until_removed() {
    let (operator, key) = deterministic_random_account_key();
    let (old_attestation, mut old_pcrs, old_key) =
        load_attestation(WEATHER_ENCLAVE_ATTESTATION, [0, 1, 2]);
    let (new_attestation, new_pcrs, new_key) =
        load_attestation(NITRO_ATTESTATION_PCR16, [0, 1, 16]);
    let old_key = old_key.unwrap();
    let new_key = new_key.unwrap();
    assert_ne!(old_key, new_key);

    let (mut sim, registry) = setup_registry(&key, &[operator], WEATHER_ENCLAVE_CLOCK_MS);
    let old_register_args = registration_args(registry, &old_attestation);
    set_policy(&mut sim, operator, old_pcrs.clone());
    call_guardian(&mut sim, &key, "register", old_register_args.clone())
        .status()
        .unwrap();

    // A mismatch in one measurement must reject registration even when the other two match.
    old_pcrs.last_mut().unwrap().1[0] ^= 1;
    set_policy(&mut sim, operator, old_pcrs);
    let partial_match = call_guardian(&mut sim, &key, "register", old_register_args.clone());
    assert_guardian_abort(&partial_match, "register", 1);

    set_policy(&mut sim, operator, new_pcrs);
    let stale = call_guardian(&mut sim, &key, "register", old_register_args);
    assert_guardian_abort(&stale, "register", 1);

    // The replacement document's signing certificate is valid at a later time.
    sim.advance_clock(Duration::from_millis(
        PCR16_CLOCK_MS - WEATHER_ENCLAVE_CLOCK_MS,
    ))
    .status()
    .unwrap();
    let new_register_args = registration_args(registry, &new_attestation);
    let registered = call_guardian(&mut sim, &key, "register", new_register_args.clone());
    assert_guardian_event(&sim, &registered, "EnclaveKeyRegistered", 1, &new_key);
    assert_eq!(
        active_enclave_keys(&sim, registry),
        expected_keys(&[(0, &old_key), (1, &new_key)]),
    );

    // Removing slot 1 must leave the original key in slot 0.
    let removed = call_guardian(&mut sim, &key, "remove", removal_args(registry, &new_key));
    assert_guardian_event(&sim, &removed, "EnclaveKeyRemoved", 1, &new_key);
    assert_eq!(
        active_enclave_keys(&sim, registry),
        expected_keys(&[(0, &old_key)])
    );

    let restored = call_guardian(&mut sim, &key, "register", new_register_args.clone());
    assert_guardian_event(&sim, &restored, "EnclaveKeyRegistered", 1, &new_key);
    call_guardian(&mut sim, &key, "remove", removal_args(registry, &old_key))
        .status()
        .unwrap();

    // A vacant slot 0 must not hide the duplicate in slot 1.
    let duplicate = call_guardian(&mut sim, &key, "register", new_register_args);
    assert_guardian_abort(&duplicate, "insert_key", 3);
    assert_eq!(
        active_enclave_keys(&sim, registry),
        expected_keys(&[(1, &new_key)])
    );
}

fn load_attestation(
    fixture: &str,
    indices: [u8; 3],
) -> (Vec<u8>, PcrMeasurements, Option<Vec<u8>>) {
    let attestation = Hex::decode(fixture.trim()).unwrap();
    let (_, _, attested) = parse_nitro_attestation(&attestation, true, true, true, true).unwrap();
    let pcrs = indices
        .into_iter()
        .map(|index| (index, attested.pcr_map.get(&index).unwrap().clone()))
        .collect();
    (attestation, pcrs, attested.public_key)
}

fn setup_registry(
    key: &AccountKeyPair,
    accounts: &[SuiAddress],
    timestamp_ms: u64,
) -> (Simulacrum<StdRng>, ObjectArg) {
    let mut sim = setup_sim(accounts, timestamp_ms);
    let created = create_registry(&mut sim, key);
    created.status().unwrap();
    let (id, initial_shared_version) = created
        .created()
        .into_iter()
        .find_map(|((id, _, _), owner)| match owner {
            Owner::Shared {
                initial_shared_version,
            } => Some((id, initial_shared_version)),
            _ => None,
        })
        .expect("the guardian registry is shared");
    let registry = ObjectArg::SharedObject {
        id,
        initial_shared_version,
        mutability: SharedObjectMutability::Mutable,
    };
    (sim, registry)
}

fn setup_sim(accounts: &[SuiAddress], timestamp_ms: u64) -> Simulacrum<StdRng> {
    Simulacrum::new_with_protocol_version_and_accounts(
        StdRng::seed_from_u64(0),
        timestamp_ms,
        ProtocolVersion::MAX,
        accounts
            .iter()
            .map(|&address| AccountConfig {
                address: Some(address),
                gas_amounts: vec![100_000_000_000],
            })
            .collect(),
    )
}

fn create_registry(sim: &mut Simulacrum<StdRng>, key: &AccountKeyPair) -> TransactionEffects {
    call(
        sim,
        key,
        SUI_SYSTEM_PACKAGE_ID,
        "sui_system",
        "create_zklogin_guardian_state",
        vec![CallArg::SUI_SYSTEM_MUT],
    )
}

fn registration_args(registry: ObjectArg, attestation: &[u8]) -> Vec<CallArg> {
    vec![
        CallArg::Object(registry),
        CallArg::Pure(bcs::to_bytes(attestation).unwrap()),
        CallArg::CLOCK_IMM,
    ]
}

fn removal_args(registry: ObjectArg, public_key: &[u8]) -> Vec<CallArg> {
    vec![
        CallArg::Object(registry),
        CallArg::Pure(bcs::to_bytes(public_key).unwrap()),
    ]
}

fn expected_keys(occupied: &[(usize, &[u8])]) -> Vec<Option<Vec<u8>>> {
    let mut slots = vec![None; 8];
    for &(index, key) in occupied {
        slots[index] = Some(key.to_vec());
    }
    slots
}

fn active_enclave_keys(sim: &Simulacrum<StdRng>, registry: ObjectArg) -> Vec<Option<Vec<u8>>> {
    use sui_types::zklogin_guardian::{GuardianSnapshot, guardian_object_id};
    assert_eq!(registry.id(), guardian_object_id());
    let snapshot = GuardianSnapshot::load(sim.store()).unwrap();
    assert_eq!(
        snapshot.version,
        SimulatorStore::get_object(sim.store(), &registry.id())
            .unwrap()
            .version()
    );
    snapshot.active_enclave_public_keys
}

fn set_policy(sim: &mut Simulacrum<StdRng>, operator: SuiAddress, approved_pcrs: PcrMeasurements) {
    let mut config = sim.protocol_config().clone();
    config.set_zklogin_guardian_policy_for_testing(ZkLoginGuardianPolicy {
        operator: operator.into(),
        approved_pcrs,
    });
    sim.epoch_state.set_protocol_config_for_testing(config);
}

fn clear_policy(sim: &mut Simulacrum<StdRng>) {
    let mut config = sim.protocol_config().clone();
    config.clear_zklogin_guardian_policy_for_testing();
    sim.epoch_state.set_protocol_config_for_testing(config);
}

fn assert_guardian_event(
    sim: &Simulacrum<StdRng>,
    effects: &TransactionEffects,
    event_name: &str,
    key_index: u8,
    public_key: &[u8],
) {
    effects.status().unwrap();
    let events = sim
        .store()
        .get_transaction_events(effects.transaction_digest())
        .unwrap();
    let [event] = events.data.as_slice() else {
        panic!("expected one guardian event");
    };
    assert_eq!(event.package_id, SUI_FRAMEWORK_PACKAGE_ID);
    assert_eq!(event.type_.module.as_str(), "zklogin_guardian");
    assert_eq!(event.type_.name.as_str(), event_name);
    assert_eq!(
        event.contents,
        bcs::to_bytes(&(key_index, public_key)).unwrap()
    );
}

fn call_guardian(
    sim: &mut Simulacrum<StdRng>,
    key: &AccountKeyPair,
    function: &str,
    args: Vec<CallArg>,
) -> TransactionEffects {
    call(
        sim,
        key,
        SUI_FRAMEWORK_PACKAGE_ID,
        "zklogin_guardian",
        function,
        args,
    )
}

fn call(
    sim: &mut Simulacrum<StdRng>,
    key: &AccountKeyPair,
    package: ObjectID,
    module: &str,
    function: &str,
    args: Vec<CallArg>,
) -> TransactionEffects {
    let sender = SuiAddress::from(key.public());
    let mut builder = ProgrammableTransactionBuilder::new();
    builder
        .move_call(
            package,
            Identifier::new(module).unwrap(),
            Identifier::new(function).unwrap(),
            vec![],
            args,
        )
        .unwrap();
    let gas = sim
        .store()
        .owned_objects(sender)
        .next()
        .unwrap()
        .compute_object_reference();
    let data = TransactionData::new_programmable(
        sender,
        vec![gas],
        builder.finish(),
        5_000_000_000,
        sim.reference_gas_price(),
    );
    sim.execute_transaction(Transaction::from_data_and_signer(data, vec![key]))
        .unwrap()
        .0
}

fn assert_guardian_abort(effects: &TransactionEffects, function: &str, code: u64) {
    assert_move_abort(effects, "zklogin_guardian", function, code);
}

fn assert_move_abort(effects: &TransactionEffects, module: &str, function: &str, code: u64) {
    let (error, _) = effects.status().clone().unwrap_err();
    let ExecutionErrorKind::MoveAbort(location, actual_code) = error else {
        panic!("expected {module} Move abort, got {error:?}");
    };
    assert_eq!(location.module.name().as_str(), module);
    assert_eq!(location.function_name.as_deref(), Some(function));
    assert_eq!(actual_code, code);
}
