// Copyright (c) Mysten Labs, Inc.
// SPDX-License-Identifier: Apache-2.0

use crate::crypto::nitro_attestation::pack_pcr_entries;
use crate::get_extension;
use crate::object_runtime::ObjectRuntime;
use move_binary_format::errors::PartialVMResult;
use move_binary_format::safe_assert;
use move_vm_runtime::natives::functions::NativeContext;
use move_vm_runtime::{
    execution::{
        Type,
        values::{Struct, Value},
    },
    natives::functions::NativeResult,
};
use smallvec::smallvec;
use std::collections::VecDeque;

/// Returns the configured operator and approved PCRs, or (None, []) if disabled.
pub fn operator_policy(
    context: &mut NativeContext,
    ty_args: Vec<Type>,
    args: VecDeque<Value>,
) -> PartialVMResult<NativeResult> {
    safe_assert!(ty_args.is_empty());
    safe_assert!(args.is_empty());

    let protocol_config = &get_extension!(context, ObjectRuntime)?.protocol_config;
    let (operator, approved_pcrs) = match protocol_config.zklogin_guardian_policy() {
        Some(policy) => (Some(policy.operator), policy.approved_pcrs.as_slice()),
        None => (None, &[][..]),
    };
    let operator = Value::struct_(Struct::pack([Value::vector_address(operator)]));
    let approved_pcrs = pack_pcr_entries(approved_pcrs.iter().cloned())?;

    Ok(NativeResult::ok(
        context.gas_used(),
        smallvec![operator, approved_pcrs],
    ))
}
