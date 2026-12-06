// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public pure {
        bytes32 x = sha3("");
        x;
    }
}
