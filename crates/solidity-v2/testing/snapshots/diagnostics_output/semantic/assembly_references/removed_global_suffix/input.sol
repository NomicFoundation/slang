// SPDX-License-Identifier: MIT
pragma solidity *;

// solc still declares `now`, `sha3` and `suicide` as globals, to point at their
// replacements, and `type` for `type(...)`. None of them is a variable.
contract C {
    function f() public pure {
        assembly {
            let a := now.slot
            let b := sha3.slot
            let c := suicide.slot
            let d := type.slot
        }
    }
}
