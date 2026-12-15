// SPDX-License-Identifier: MIT
pragma solidity *;

// A transient state variable needs the Cancun transient storage opcodes, so
// the declaration is an error on the overridden Shanghai target at every
// version whose syntax parses it.
contract C {
    uint256 transient value;
}
