// SPDX-License-Identifier: MIT
pragma solidity *;

// Before Cancun, `blobhash` is not a global at all: solc reports it as
// undeclared, and slang as needing a later version or target.
contract C {
    function f() public pure {
        assembly {
            let a := blobhash.slot
        }
    }
}
