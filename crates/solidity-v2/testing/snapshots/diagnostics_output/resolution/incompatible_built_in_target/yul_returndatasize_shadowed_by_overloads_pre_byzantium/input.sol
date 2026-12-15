// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function returndatasize() internal pure {}

    function returndatasize(uint256) internal pure {}

    function f() public pure {
        assembly {
            // An overloaded Solidity function doesn't capture the call either,
            // so this still calls the built-in, and `returndatasize` was
            // introduced in Byzantium.
            returndatasize()
        }
    }
}
