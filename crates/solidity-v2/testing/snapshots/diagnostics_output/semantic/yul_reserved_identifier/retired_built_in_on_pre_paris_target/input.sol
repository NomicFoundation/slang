// SPDX-License-Identifier: MIT
pragma solidity *;

// On London, the last target before Paris, `difficulty` is still a built-in at
// every language version, so its declaration is a built-in redeclaration.
contract C {
    function f() public pure {
        assembly {
            let difficulty := 0
        }
    }
}
