// SPDX-License-Identifier: MIT
pragma solidity *;

// A call names `pc`, an instruction that inline assembly does not allow.
contract C {
    function f() public pure {
        assembly {
            pop(pc())
        }
    }
}
