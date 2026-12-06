// SPDX-License-Identifier: MIT
pragma solidity *;

// solc still declares `now`, `sha3` and `suicide` as globals, to point at their
// replacements, and `type` for `type(...)`, so a Yul variable can't take their
// names either.
contract C {
    function f() public pure {
        assembly {
            let now := 1
            let sha3 := 2
            let suicide := 3
            let type := 4
        }
    }
}
