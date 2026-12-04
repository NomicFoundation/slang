// SPDX-License-Identifier: MIT
pragma solidity *;

// `extcall`, a built-in of EOF, is not reserved.
contract C {
    function f() public pure {
        assembly {
            let extcall := 1
        }
    }
}
