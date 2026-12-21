// SPDX-License-Identifier: MIT
pragma solidity *;

// A call names `datasize`, a built-in of Yul objects only.
contract C {
    function f() public pure {
        assembly {
            pop(datasize("x"))
        }
    }
}
