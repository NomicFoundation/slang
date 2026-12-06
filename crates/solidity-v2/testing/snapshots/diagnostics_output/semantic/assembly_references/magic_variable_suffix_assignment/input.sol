// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public pure {
        assembly {
            msg.slot := 1
            keccak256.slot := 1
        }
    }
}
