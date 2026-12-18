// SPDX-License-Identifier: MIT
pragma solidity *;

// `slot`, the name of a suffix, is not reserved.
contract C {
    function f() public pure {
        assembly {
            let slot := 1
        }
    }
}
