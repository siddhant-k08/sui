// Copyright (c) Mysten Labs, Inc.
// SPDX-License-Identifier: Apache-2.0

#[test_only]
module sui::zklogin_guardian_tests;

use sui::zklogin_guardian;

public struct OtherParent has key {
    id: UID,
}

#[test]
#[expected_failure(abort_code = zklogin_guardian::EInvalidParent)]
fun create_rejects_non_system_uid() {
    let mut ctx = tx_context::dummy();
    let mut parent = OtherParent { id: object::new(&mut ctx) };
    zklogin_guardian::create(&mut parent.id);
    let OtherParent { id } = parent;
    id.delete();
}
