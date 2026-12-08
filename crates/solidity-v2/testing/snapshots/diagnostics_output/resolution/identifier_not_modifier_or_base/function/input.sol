// SPDX-License-Identifier: MIT
pragma solidity *;

// A constructor's modifier invocation names a function.
contract C {
    function g() public {}

    constructor() g() {}
}
