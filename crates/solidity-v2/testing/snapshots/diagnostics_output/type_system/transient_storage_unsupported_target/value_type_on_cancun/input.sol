// SPDX-License-Identifier: MIT
pragma solidity *;

// Cancun is the first target with transient storage, so the declaration is
// accepted at the exact boundary the sibling case rejects one below.
contract C {
    uint256 transient t;
}
