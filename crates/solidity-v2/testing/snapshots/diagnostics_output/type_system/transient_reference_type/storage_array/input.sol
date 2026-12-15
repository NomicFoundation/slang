// SPDX-License-Identifier: MIT
pragma solidity *;

// A transient state variable of a reference type is rejected at every
// language version that parses the `transient` location.
contract C {
    uint256[] transient ts;
}
