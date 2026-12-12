// SPDX-License-Identifier: MIT
pragma solidity *;

// `blobhash` is a global function where it is available, so it takes no
// suffix.
contract C {
    function f() public pure {
        assembly {
            let a := blobhash.slot
        }
    }
}
