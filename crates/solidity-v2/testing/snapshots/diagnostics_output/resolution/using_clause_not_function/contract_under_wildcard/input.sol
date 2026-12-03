// SPDX-License-Identifier: MIT
pragma solidity *;

contract K {}

contract C {
    // Names a contract, and attaches it to every type.
    using {K} for *;
}
