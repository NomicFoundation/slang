// SPDX-License-Identifier: MIT
pragma solidity *;

// On Prague, the target before Osaka, `clz` is no built-in, so its name stays free
// at every language version.
contract C {
    function f() public pure {
        assembly {
            let clz := 1
        }
    }
}
