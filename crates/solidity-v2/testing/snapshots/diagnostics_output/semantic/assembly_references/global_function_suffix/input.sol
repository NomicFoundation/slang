// SPDX-License-Identifier: MIT
pragma solidity *;

// solc declares the global functions as globals too, and none of them is a
// variable. A suffix skips the Yul scopes, so the Yul built-ins named
// `keccak256`, `addmod` and `selfdestruct` are not considered.
contract C {
    function f() public pure {
        assembly {
            let a := keccak256.slot
            let b := addmod.offset
            let c := gasleft.length
            let d := ecrecover.slot
            let e := selfdestruct.slot

            function g() -> r {
                r := mulmod.slot
            }
        }
    }
}
