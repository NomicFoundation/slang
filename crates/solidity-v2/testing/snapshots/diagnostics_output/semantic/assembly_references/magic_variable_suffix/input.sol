// SPDX-License-Identifier: MIT
pragma solidity *;

// The Solidity globals are not variables, so they take no suffix.
contract C {
    function f() public pure {
        assembly {
            let a := msg.slot
            let b := block.offset
            let c := tx.length
            let d := abi.slot
        }
    }
}
