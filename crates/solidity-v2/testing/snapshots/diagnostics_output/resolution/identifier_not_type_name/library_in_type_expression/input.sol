// SPDX-License-Identifier: MIT
pragma solidity *;

library L {}

// Only `type(...)` may name a library as a type.
contract C {
    function f() public pure returns (string memory) {
        return type(L).name;
    }
}
