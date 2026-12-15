// SPDX-License-Identifier: MIT
pragma solidity *;

// On a target without transient storage a transient reference-type variable
// draws both errors: the unsupported target and the reference type.
contract C {
    uint256[] transient ts;
}
