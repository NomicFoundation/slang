// SPDX-License-Identifier: MIT
pragma solidity *;

// A literal beyond the 4096 bits of a constant is reported once, and not as a
// base slot that isn't constant too.
contract C layout at 1e5000 {}
