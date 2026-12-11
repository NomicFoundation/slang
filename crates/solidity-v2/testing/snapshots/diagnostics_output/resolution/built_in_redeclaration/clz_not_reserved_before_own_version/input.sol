// SPDX-License-Identifier: MIT
pragma solidity *;

// Every version runs at Osaka, the target that makes `clz` a built-in. Before
// 0.8.31, the version that introduces it, the name stays free: the target alone
// does not make it a built-in. From 0.8.31 it is rejected.
contract C {
    function f() public pure {
        assembly {
            let clz := 1
        }
    }
}
