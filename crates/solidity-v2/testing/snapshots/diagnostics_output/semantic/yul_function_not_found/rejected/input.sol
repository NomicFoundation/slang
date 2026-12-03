// SPDX-License-Identifier: MIT
pragma solidity *;

// A call names no Yul function or built-in.
contract C {
    function f() public pure {
        assembly {
            helper()
        }
    }
}
