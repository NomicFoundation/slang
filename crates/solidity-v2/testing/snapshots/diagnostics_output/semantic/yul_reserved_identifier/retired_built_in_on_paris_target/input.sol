// SPDX-License-Identifier: MIT
pragma solidity *;

// On Paris, which retires `difficulty`, the name stays reserved at every language
// version.
contract C {
    function f() public pure {
        assembly {
            let difficulty := 0
        }
    }
}
