// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is one of several assignment targets.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a
            a, mload := pair()
        }
    }
}
