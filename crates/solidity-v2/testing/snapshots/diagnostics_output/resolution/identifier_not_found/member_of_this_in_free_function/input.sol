// SPDX-License-Identifier: MIT
pragma solidity *;

function f() view {
    // Outside a contract `this` names nothing, so no member is looked up.
    this.f();
}
