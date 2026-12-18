// SPDX-License-Identifier: MIT
pragma solidity *;

// A call names `extcall`, a built-in of EOF only.
contract C {
    function f() public pure {
        assembly {
            pop(extcall(0, 0, 0, 0))
        }
    }
}
