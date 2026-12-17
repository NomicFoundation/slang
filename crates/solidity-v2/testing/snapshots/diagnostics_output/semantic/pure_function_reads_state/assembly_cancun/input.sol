// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function uses the assembly built-ins of 0.8.24 that read.
contract C {
    function f() public pure {
        assembly {
            pop(blobbasefee())
            pop(blobhash(0))
            pop(tload(0))
        }
    }
}
