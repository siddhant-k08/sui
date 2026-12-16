---
title: Module `sui::zklogin_guardian`
---

Registry of enclave signing keys authorized to act as zkLogin guardians.


-  [Struct `ZkLoginGuardianState`](#sui_zklogin_guardian_ZkLoginGuardianState)
-  [Struct `ZkLoginGuardianStateV1`](#sui_zklogin_guardian_ZkLoginGuardianStateV1)
-  [Struct `GuardianStateKey`](#sui_zklogin_guardian_GuardianStateKey)
-  [Struct `EnclaveKeyRegistered`](#sui_zklogin_guardian_EnclaveKeyRegistered)
-  [Struct `EnclaveKeyRemoved`](#sui_zklogin_guardian_EnclaveKeyRemoved)
-  [Constants](#@Constants_0)
-  [Function `create`](#sui_zklogin_guardian_create)
-  [Function `register`](#sui_zklogin_guardian_register)
-  [Function `remove`](#sui_zklogin_guardian_remove)
-  [Function `operator_policy`](#sui_zklogin_guardian_operator_policy)
-  [Function `authorize_operator`](#sui_zklogin_guardian_authorize_operator)
-  [Function `insert_key`](#sui_zklogin_guardian_insert_key)
-  [Function `load_inner_mut`](#sui_zklogin_guardian_load_inner_mut)
-  [Function `matches_pcrs`](#sui_zklogin_guardian_matches_pcrs)


<pre><code><b>use</b> <a href="../std/address.md#std_address">std::address</a>;
<b>use</b> <a href="../std/ascii.md#std_ascii">std::ascii</a>;
<b>use</b> <a href="../std/bcs.md#std_bcs">std::bcs</a>;
<b>use</b> <a href="../std/option.md#std_option">std::option</a>;
<b>use</b> <a href="../std/string.md#std_string">std::string</a>;
<b>use</b> <a href="../std/type_name.md#std_type_name">std::type_name</a>;
<b>use</b> <a href="../std/vector.md#std_vector">std::vector</a>;
<b>use</b> <a href="../sui/accumulator.md#sui_accumulator">sui::accumulator</a>;
<b>use</b> <a href="../sui/accumulator_settlement.md#sui_accumulator_settlement">sui::accumulator_settlement</a>;
<b>use</b> <a href="../sui/address.md#sui_address">sui::address</a>;
<b>use</b> <a href="../sui/bcs.md#sui_bcs">sui::bcs</a>;
<b>use</b> <a href="../sui/clock.md#sui_clock">sui::clock</a>;
<b>use</b> <a href="../sui/derived_object.md#sui_derived_object">sui::derived_object</a>;
<b>use</b> <a href="../sui/dynamic_field.md#sui_dynamic_field">sui::dynamic_field</a>;
<b>use</b> <a href="../sui/event.md#sui_event">sui::event</a>;
<b>use</b> <a href="../sui/hash.md#sui_hash">sui::hash</a>;
<b>use</b> <a href="../sui/hex.md#sui_hex">sui::hex</a>;
<b>use</b> <a href="../sui/nitro_attestation.md#sui_nitro_attestation">sui::nitro_attestation</a>;
<b>use</b> <a href="../sui/object.md#sui_object">sui::object</a>;
<b>use</b> <a href="../sui/party.md#sui_party">sui::party</a>;
<b>use</b> <a href="../sui/transfer.md#sui_transfer">sui::transfer</a>;
<b>use</b> <a href="../sui/tx_context.md#sui_tx_context">sui::tx_context</a>;
<b>use</b> <a href="../sui/vec_map.md#sui_vec_map">sui::vec_map</a>;
</code></pre>



<a name="sui_zklogin_guardian_ZkLoginGuardianState"></a>

## Struct `ZkLoginGuardianState`

Singleton shared registry on each network with a zkLogin guardian policy.
Its object ID is derived from the Sui system state's UID (0x5).
The version selects the dynamic field containing the active key set.


<pre><code><b>public</b> <b>struct</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">ZkLoginGuardianState</a> <b>has</b> key
</code></pre>



<details>
<summary>Fields</summary>


<dl>
<dt>
<code>id: <a href="../sui/object.md#sui_object_UID">sui::object::UID</a></code>
</dt>
<dd>
</dd>
<dt>
<code>version: u64</code>
</dt>
<dd>
</dd>
</dl>


</details>

<a name="sui_zklogin_guardian_ZkLoginGuardianStateV1"></a>

## Struct `ZkLoginGuardianStateV1`



<pre><code><b>public</b> <b>struct</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianStateV1">ZkLoginGuardianStateV1</a> <b>has</b> store
</code></pre>



<details>
<summary>Fields</summary>


<dl>
<dt>
<code>active_enclave_public_keys: vector&lt;<a href="../std/option.md#std_option_Option">std::option::Option</a>&lt;vector&lt;u8&gt;&gt;&gt;</code>
</dt>
<dd>
 Eight fixed slots indexed from 0 to 7. Removing a key leaves other indices unchanged.
</dd>
</dl>


</details>

<a name="sui_zklogin_guardian_GuardianStateKey"></a>

## Struct `GuardianStateKey`



<pre><code><b>public</b> <b>struct</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_GuardianStateKey">GuardianStateKey</a> <b>has</b> <b>copy</b>, drop, store
</code></pre>



<details>
<summary>Fields</summary>


<dl>
</dl>


</details>

<a name="sui_zklogin_guardian_EnclaveKeyRegistered"></a>

## Struct `EnclaveKeyRegistered`

Emitted when an enclave signing key becomes active.


<pre><code><b>public</b> <b>struct</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EnclaveKeyRegistered">EnclaveKeyRegistered</a> <b>has</b> <b>copy</b>, drop
</code></pre>



<details>
<summary>Fields</summary>


<dl>
<dt>
<code>key_index: u8</code>
</dt>
<dd>
</dd>
<dt>
<code>public_key: vector&lt;u8&gt;</code>
</dt>
<dd>
</dd>
</dl>


</details>

<a name="sui_zklogin_guardian_EnclaveKeyRemoved"></a>

## Struct `EnclaveKeyRemoved`

Emitted when an enclave signing key is removed from the active set.


<pre><code><b>public</b> <b>struct</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EnclaveKeyRemoved">EnclaveKeyRemoved</a> <b>has</b> <b>copy</b>, drop
</code></pre>



<details>
<summary>Fields</summary>


<dl>
<dt>
<code>key_index: u8</code>
</dt>
<dd>
</dd>
<dt>
<code>public_key: vector&lt;u8&gt;</code>
</dt>
<dd>
</dd>
</dl>


</details>

<a name="@Constants_0"></a>

## Constants


<a name="sui_zklogin_guardian_ENotOperator"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ENotOperator">ENotOperator</a>: u64 = 0;
</code></pre>



<a name="sui_zklogin_guardian_EUnexpectedPcrs"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EUnexpectedPcrs">EUnexpectedPcrs</a>: u64 = 1;
</code></pre>



<a name="sui_zklogin_guardian_EUnexpectedPublicKey"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EUnexpectedPublicKey">EUnexpectedPublicKey</a>: u64 = 2;
</code></pre>



<a name="sui_zklogin_guardian_EKeyAlreadyRegistered"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EKeyAlreadyRegistered">EKeyAlreadyRegistered</a>: u64 = 3;
</code></pre>



<a name="sui_zklogin_guardian_EKeyNotRegistered"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EKeyNotRegistered">EKeyNotRegistered</a>: u64 = 4;
</code></pre>



<a name="sui_zklogin_guardian_EInvalidParent"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EInvalidParent">EInvalidParent</a>: u64 = 5;
</code></pre>



<a name="sui_zklogin_guardian_EGuardianNotEnabled"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EGuardianNotEnabled">EGuardianNotEnabled</a>: u64 = 6;
</code></pre>



<a name="sui_zklogin_guardian_EWrongInnerVersion"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EWrongInnerVersion">EWrongInnerVersion</a>: u64 = 7;
</code></pre>



<a name="sui_zklogin_guardian_ETooManyEnclaveKeys"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ETooManyEnclaveKeys">ETooManyEnclaveKeys</a>: u64 = 8;
</code></pre>



<a name="sui_zklogin_guardian_MAX_KEYS"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_MAX_KEYS">MAX_KEYS</a>: u64 = 8;
</code></pre>



<a name="sui_zklogin_guardian_CURRENT_VERSION"></a>



<pre><code><b>const</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_CURRENT_VERSION">CURRENT_VERSION</a>: u64 = 1;
</code></pre>



<a name="sui_zklogin_guardian_create"></a>

## Function `create`

Creates the shared registry once on networks with a guardian policy.
This function is public so the system package at 0x3 can call it.
Only the Sui system state UID (0x5) can serve as the parent.


<pre><code><b>public</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_create">create</a>(system_state_id: &<b>mut</b> <a href="../sui/object.md#sui_object_UID">sui::object::UID</a>)
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>public</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_create">create</a>(system_state_id: &<b>mut</b> UID) {
    <b>assert</b>!(system_state_id.to_address() == @0x5, <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EInvalidParent">EInvalidParent</a>);
    <b>let</b> (operator, approved_pcrs) = <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_operator_policy">operator_policy</a>();
    <b>assert</b>!(operator.is_some() && !approved_pcrs.is_empty(), <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EGuardianNotEnabled">EGuardianNotEnabled</a>);
    <b>let</b> <b>mut</b> state = <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">ZkLoginGuardianState</a> {
        id: <a href="../sui/derived_object.md#sui_derived_object_claim">derived_object::claim</a>(system_state_id, <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_GuardianStateKey">GuardianStateKey</a>()),
        version: <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_CURRENT_VERSION">CURRENT_VERSION</a>,
    };
    <a href="../sui/dynamic_field.md#sui_dynamic_field_add">dynamic_field::add</a>(
        &<b>mut</b> state.id,
        <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_CURRENT_VERSION">CURRENT_VERSION</a>,
        <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianStateV1">ZkLoginGuardianStateV1</a> {
            active_enclave_public_keys: vector::tabulate!(<a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_MAX_KEYS">MAX_KEYS</a>, |_| option::none()),
        },
    );
    <a href="../sui/transfer.md#sui_transfer_share_object">transfer::share_object</a>(state);
}
</code></pre>



</details>

<a name="sui_zklogin_guardian_register"></a>

## Function `register`

Registers an attested enclave key in the lowest vacant slot and emits its index.
The operator authorizes the key and its attestation by signing the enclosing transaction.


<pre><code><b>entry</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_register">register</a>(state: &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">sui::zklogin_guardian::ZkLoginGuardianState</a>, attestation: vector&lt;u8&gt;, <a href="../sui/clock.md#sui_clock">clock</a>: &<a href="../sui/clock.md#sui_clock_Clock">sui::clock::Clock</a>, ctx: &<a href="../sui/tx_context.md#sui_tx_context_TxContext">sui::tx_context::TxContext</a>)
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>entry</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_register">register</a>(
    state: &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">ZkLoginGuardianState</a>,
    attestation: vector&lt;u8&gt;,
    <a href="../sui/clock.md#sui_clock">clock</a>: &Clock,
    ctx: &TxContext,
) {
    <b>let</b> approved_pcrs = <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_authorize_operator">authorize_operator</a>(ctx);
    <b>let</b> document = <a href="../sui/nitro_attestation.md#sui_nitro_attestation_load_verified">nitro_attestation::load_verified</a>(attestation, <a href="../sui/clock.md#sui_clock">clock</a>);
    <b>assert</b>!(<a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_matches_pcrs">matches_pcrs</a>(document.pcrs(), &approved_pcrs), <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EUnexpectedPcrs">EUnexpectedPcrs</a>);
    <b>let</b> attested = document.public_key();
    <b>assert</b>!(attested.is_some(), <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EUnexpectedPublicKey">EUnexpectedPublicKey</a>);
    <b>let</b> public_key = *attested.<a href="../sui/borrow.md#sui_borrow">borrow</a>();
    <b>let</b> key_index = <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_insert_key">insert_key</a>(&<b>mut</b> state.<a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_load_inner_mut">load_inner_mut</a>().active_enclave_public_keys, public_key);
    <a href="../sui/event.md#sui_event_emit">event::emit</a>(<a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EnclaveKeyRegistered">EnclaveKeyRegistered</a> { key_index, public_key });
}
</code></pre>



</details>

<a name="sui_zklogin_guardian_remove"></a>

## Function `remove`

Only the operator can remove a key. PCR changes and new registrations leave it active.
Removal frees its slot immediately and leaves all other key indices unchanged.
The operator can register the same key again with a valid attestation.


<pre><code><b>entry</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_remove">remove</a>(state: &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">sui::zklogin_guardian::ZkLoginGuardianState</a>, public_key: vector&lt;u8&gt;, ctx: &<a href="../sui/tx_context.md#sui_tx_context_TxContext">sui::tx_context::TxContext</a>)
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>entry</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_remove">remove</a>(state: &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">ZkLoginGuardianState</a>, public_key: vector&lt;u8&gt;, ctx: &TxContext) {
    <b>let</b> _ = <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_authorize_operator">authorize_operator</a>(ctx);
    <b>let</b> keys = &<b>mut</b> state.<a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_load_inner_mut">load_inner_mut</a>().active_enclave_public_keys;
    <b>let</b> (found, index) = keys.index_of(&option::some(public_key));
    <b>assert</b>!(found, <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EKeyNotRegistered">EKeyNotRegistered</a>);
    <b>let</b> public_key = keys[index].extract();
    <a href="../sui/event.md#sui_event_emit">event::emit</a>(<a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EnclaveKeyRemoved">EnclaveKeyRemoved</a> { key_index: index <b>as</b> u8, public_key });
}
</code></pre>



</details>

<a name="sui_zklogin_guardian_operator_policy"></a>

## Function `operator_policy`

Returns the configured operator and approved PCRs, or (none, []) if disabled.


<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_operator_policy">operator_policy</a>(): (<a href="../std/option.md#std_option_Option">std::option::Option</a>&lt;<b>address</b>&gt;, vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">sui::nitro_attestation::PCREntry</a>&gt;)
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>native</b> <b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_operator_policy">operator_policy</a>(): (Option&lt;<b>address</b>&gt;, vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">nitro_attestation::PCREntry</a>&gt;);
</code></pre>



</details>

<a name="sui_zklogin_guardian_authorize_operator"></a>

## Function `authorize_operator`



<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_authorize_operator">authorize_operator</a>(ctx: &<a href="../sui/tx_context.md#sui_tx_context_TxContext">sui::tx_context::TxContext</a>): vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">sui::nitro_attestation::PCREntry</a>&gt;
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_authorize_operator">authorize_operator</a>(ctx: &TxContext): vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">nitro_attestation::PCREntry</a>&gt; {
    <b>let</b> (operator, approved_pcrs) = <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_operator_policy">operator_policy</a>();
    <b>assert</b>!(operator == option::some(ctx.sender()), <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ENotOperator">ENotOperator</a>);
    approved_pcrs
}
</code></pre>



</details>

<a name="sui_zklogin_guardian_insert_key"></a>

## Function `insert_key`



<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_insert_key">insert_key</a>(keys: &<b>mut</b> vector&lt;<a href="../std/option.md#std_option_Option">std::option::Option</a>&lt;vector&lt;u8&gt;&gt;&gt;, public_key: vector&lt;u8&gt;): u8
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_insert_key">insert_key</a>(keys: &<b>mut</b> vector&lt;Option&lt;vector&lt;u8&gt;&gt;&gt;, public_key: vector&lt;u8&gt;): u8 {
    <b>assert</b>!(!public_key.is_empty(), <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EUnexpectedPublicKey">EUnexpectedPublicKey</a>);
    <b>assert</b>!(!keys.contains(&option::some(public_key)), <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EKeyAlreadyRegistered">EKeyAlreadyRegistered</a>);
    <b>let</b> index = keys.find_index!(|slot| slot.is_none()).destroy_or!(<b>abort</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ETooManyEnclaveKeys">ETooManyEnclaveKeys</a>);
    keys[index].fill(public_key);
    index <b>as</b> u8
}
</code></pre>



</details>

<a name="sui_zklogin_guardian_load_inner_mut"></a>

## Function `load_inner_mut`



<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_load_inner_mut">load_inner_mut</a>(self: &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">sui::zklogin_guardian::ZkLoginGuardianState</a>): &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianStateV1">sui::zklogin_guardian::ZkLoginGuardianStateV1</a>
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_load_inner_mut">load_inner_mut</a>(self: &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianState">ZkLoginGuardianState</a>): &<b>mut</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_ZkLoginGuardianStateV1">ZkLoginGuardianStateV1</a> {
    <b>assert</b>!(self.version == <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_CURRENT_VERSION">CURRENT_VERSION</a>, <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_EWrongInnerVersion">EWrongInnerVersion</a>);
    <a href="../sui/dynamic_field.md#sui_dynamic_field_borrow_mut">dynamic_field::borrow_mut</a>(&<b>mut</b> self.id, self.version)
}
</code></pre>



</details>

<a name="sui_zklogin_guardian_matches_pcrs"></a>

## Function `matches_pcrs`



<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_matches_pcrs">matches_pcrs</a>(pcrs: &vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">sui::nitro_attestation::PCREntry</a>&gt;, expected: &vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">sui::nitro_attestation::PCREntry</a>&gt;): bool
</code></pre>



<details>
<summary>Implementation</summary>


<pre><code><b>fun</b> <a href="../sui/zklogin_guardian.md#sui_zklogin_guardian_matches_pcrs">matches_pcrs</a>(
    pcrs: &vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">nitro_attestation::PCREntry</a>&gt;,
    expected: &vector&lt;<a href="../sui/nitro_attestation.md#sui_nitro_attestation_PCREntry">nitro_attestation::PCREntry</a>&gt;,
): bool {
    !expected.is_empty() && expected.all!(|<b>entry</b>| {
        pcrs.any!(|pcr| pcr.index() == <b>entry</b>.index() && pcr.value() == <b>entry</b>.value())
    })
}
</code></pre>



</details>
